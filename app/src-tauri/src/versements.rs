//! Simulation « Si j'achète X € » et plan de versements (0.6, lot 4). Rien n'est enregistré dans le
//! portefeuille ; aucune vente n'est proposée ; aucun conseil sur le moment d'acheter.

use escarcell_core::criteres::{evaluer_portefeuille, LignePortefeuille, Operateur};
use escarcell_core::plafonds_pea::{verifier_versement, Plan};
use escarcell_core::repartition::Frais;
use escarcell_core::versements::{
    echeance_plafond, poids, proportions_exactes, repartir_avec_frais, simuler_achat as simuler, versements_pour_cible,
    LigneCible,
};
use escarcell_core::{Date, Money, Price};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::aujourd_hui;
use crate::enveloppe::Enveloppe;
use crate::store::{PlanVersement, Store};
use crate::suivi::lignes_avec_isin;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn plan_de(e: Enveloppe) -> Plan {
    match e {
        Enveloppe::Pea => Plan::Pea,
        Enveloppe::PeaPme => Plan::PeaPme,
    }
}

/// Capacité restante sous le plafond de l'enveloppe (versements bruts).
fn capacite(db: &Store, env: Enveloppe, jour: Date) -> Resultat<i64> {
    let etat = crate::enveloppe::plafonds(db, jour)?;
    Ok(match env {
        Enveloppe::Pea => etat.reste_pea.cents(),
        Enveloppe::PeaPme => etat.reste_pme.cents(),
    })
}

/// Cours en euros d'une valeur : celui de la ligne détenue, sinon le dernier cours enregistré (la fiche le
/// récupère).
fn cours(db: &Store, isin: &str) -> Resultat<Option<Price>> {
    let f = crate::fiche::construire(db, isin, None)?;
    Ok(f.cours.filter(|c| c.devise == "EUR" && c.cours_micro > 0).map(|c| Price::from_micro(c.cours_micro)))
}

// ---------- Simulation d'un achat ----------

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct PoidsDto {
    pub nom: String,
    pub avant_micro: i64,
    pub apres_micro: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CapaciteDto {
    pub avant_cents: i64,
    pub apres_cents: i64,
    /// Le versement dépasserait le plafond.
    pub depasse: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CritereAvantApresDto {
    pub nom: String,
    pub avant: &'static str,
    pub apres: &'static str,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct SimulationDto {
    pub nom: String,
    pub cours_micro: i64,
    pub actions: i64,
    pub cout_cents: i64,
    pub reste_cents: i64,
    pub poids: Vec<PoidsDto>,
    pub nombre_lignes_avant: usize,
    pub nombre_lignes_apres: usize,
    pub poids_max_avant_micro: i64,
    pub poids_max_apres_micro: i64,
    /// Seulement pour un achat financé par un nouveau versement.
    pub capacite: Option<CapaciteDto>,
    pub criteres: Vec<CritereAvantApresDto>,
}

fn simuler_dans(
    db: &Store,
    isin: &str,
    env: Enveloppe,
    montant_cents: i64,
    versement: bool,
    jour: Date,
) -> Resultat<SimulationDto> {
    if montant_cents <= 0 {
        return Err("Indiquez un montant.".into());
    }
    let f = crate::fiche::construire(db, isin, None)?;
    let c = cours(db, isin)?.ok_or("Cours inconnu : ouvrez la fiche de la valeur pour le récupérer.")?;
    let secteur = db.profil_societe(isin).map_err(err)?.and_then(|p| p.secteur);
    let achat = LignePortefeuille {
        nom: format!("{}{}", f.nom, if env == Enveloppe::PeaPme { " (PEA-PME)" } else { "" }),
        valeur_cents: 0,
        secteur,
        pays: Some(isin[..2].to_string()),
    };
    // Simulation sur l'enveloppe, puis sur PEA + PEA-PME pour les critères qui portent sur les deux.
    let simuler_sur =
        |portee: &str| -> Resultat<(Vec<LignePortefeuille>, escarcell_core::versements::SimulationAchat)> {
            let lignes = lignes_avec_isin(db, portee, jour)?;
            let existante = lignes.iter().position(|(i, e, _)| i.as_deref() == Some(isin) && *e == env);
            let avant: Vec<LignePortefeuille> = lignes.into_iter().map(|(_, _, l)| l).collect();
            let s = simuler(&avant, existante, &achat, c, montant_cents);
            Ok((avant, s))
        };
    let (avant, s) = simuler_sur(env.code())?;
    let p_avant = poids(&avant);
    let p_apres = poids(&s.lignes_apres);
    let actives = |l: &[LignePortefeuille]| l.iter().filter(|x| x.valeur_cents > 0).count();
    let mut poids_dto: Vec<PoidsDto> = s
        .lignes_apres
        .iter()
        .enumerate()
        .map(|(i, l)| PoidsDto {
            nom: l.nom.clone(),
            avant_micro: p_avant.get(i).copied().unwrap_or(0),
            apres_micro: p_apres[i],
        })
        .collect();
    poids_dto.sort_by_key(|p| std::cmp::Reverse(p.apres_micro));

    let capacite_dto = if versement {
        let reste = capacite(db, env, jour)?;
        let etat = crate::enveloppe::plafonds(db, jour)?;
        Some(CapaciteDto {
            avant_cents: reste,
            apres_cents: (reste - montant_cents).max(0),
            depasse: verifier_versement(plan_de(env), Money::from_cents(montant_cents), &etat).is_err(),
        })
    } else {
        None
    };

    let mut criteres = Vec::new();
    let tous = simuler_sur("TOUS")?;
    for cr in db.criteres().map_err(err)?.into_iter().filter(|c| c.actif && c.portee == "portefeuille") {
        let (av, ap) = match cr.enveloppe.as_str() {
            "TOUS" => (&tous.0, &tous.1.lignes_apres),
            e if e == env.code() => (&avant, &s.lignes_apres),
            // Critère sur l'autre enveloppe : l'achat ne le change pas.
            _ => continue,
        };
        let Some(op) = Operateur::depuis_code(&cr.operateur) else { continue };
        criteres.push(CritereAvantApresDto {
            avant: evaluer_portefeuille(&cr.mesure, op, &cr.seuil, av).ensemble.code(),
            apres: evaluer_portefeuille(&cr.mesure, op, &cr.seuil, ap).ensemble.code(),
            nom: cr.nom,
        });
    }

    Ok(SimulationDto {
        nom: f.nom,
        cours_micro: c.micro(),
        actions: s.actions,
        cout_cents: s.cout_cents,
        reste_cents: s.reste_cents,
        nombre_lignes_avant: actives(&avant),
        nombre_lignes_apres: actives(&s.lignes_apres),
        poids_max_avant_micro: p_avant.iter().copied().max().unwrap_or(0),
        poids_max_apres_micro: p_apres.iter().copied().max().unwrap_or(0),
        poids: poids_dto,
        capacite: capacite_dto,
        criteres,
    })
}

/// Simule l'achat de `montant_cents` de la valeur dans l'enveloppe, financé par un nouveau versement
/// (`financement` = « versement ») ou par les liquidités de l'enveloppe. Rien n'est enregistré.
#[tauri::command]
pub fn simuler_achat(
    etat: State<'_, Etat>,
    isin: String,
    enveloppe: String,
    montant_cents: i64,
    financement: String,
) -> Resultat<SimulationDto> {
    let env = Enveloppe::lire(Some(&enveloppe))?;
    simuler_dans(&etat.db(), &isin, env, montant_cents, financement == "versement", aujourd_hui())
}

// ---------- Plan de versements ----------

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CibleDto {
    pub isin: String,
    pub nom: String,
    pub poids_micro: i64,
    pub valeur_cents: i64,
    pub cours_micro: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct OrdreDto {
    pub isin: String,
    pub nom: String,
    pub actions: i64,
    pub montant_cents: i64,
    pub poids_avant_micro: i64,
    pub poids_apres_micro: i64,
    pub cible_micro: i64,
    pub frais_cents: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EcheanceDto {
    pub versements: i64,
    pub date: String,
    pub dernier_plafonne_cents: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct PlanDto {
    pub reglages: Option<PlanVersement>,
    pub cibles: Vec<CibleDto>,
    pub somme_cibles_micro: i64,
    /// Lignes détenues dans l'enveloppe sans cible : elles ne reçoivent rien et ne comptent pas dans le calcul.
    pub hors_cible: Vec<String>,
    pub ordres: Vec<OrdreDto>,
    pub reportees: Vec<String>,
    pub non_investi_cents: i64,
    pub ecart_max_micro: Option<i64>,
    /// Montant réellement réparti (plafonné à la capacité restante).
    pub montant_cents: Option<i64>,
    pub versement_plafonne: bool,
    pub capacite_cents: i64,
    pub versements_pour_cible: Option<u32>,
    pub plafond: Option<EcheanceDto>,
    /// Raison pour laquelle le plan n'est pas calculé.
    pub erreur: Option<String>,
    /// Formule de courtage du plan (0.8, section « Mon courtier » de la Répartition).
    pub formule: String,
    pub frais_cents: i64,
    /// Montant minimal d'un ordre retenu : le plus grand de celui du plan et de celui du courtier.
    pub ordre_minimum_cents: i64,
    /// Ordre dont les frais seraient offerts s'il est le premier du mois (déjà comptés dans les frais).
    pub ordre_gratuit: Option<OrdreGratuitDto>,
    /// Le versement passe par le plan d'investissement programmé du courtier (frais offerts si la formule le prévoit).
    pub plan_programme: bool,
    /// La formule offre les frais en plan programmé.
    pub plan_programme_possible: bool,
    /// Proportions actuelles des lignes détenues (total exactement 100 %), proposées quand aucune n'est enregistrée.
    pub proportions_actuelles: Vec<CibleDto>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct OrdreGratuitDto {
    pub nom: String,
    pub economie_cents: i64,
}

const FREQUENCES: [&str; 3] = ["mensuel", "trimestriel", "unique"];

fn cle_plan_programme(env: Enveloppe) -> String {
    format!("versements.{}.plan_programme", env.prefixe())
}

fn calculer_plan(db: &Store, env: Enveloppe, jour: Date) -> Resultat<PlanDto> {
    let reglages = db.plan_versement(env.code()).map_err(err)?;
    let cibles_brutes = db.cibles_versement(env.code()).map_err(err)?;
    let plan_programme = db.parametre(&cle_plan_programme(env)).map_err(err)?.as_deref() == Some("1");
    calculer_plan_avec(db, env, jour, reglages, &cibles_brutes, plan_programme)
}

/// Plan calculé sur des réglages donnés (enregistrés, ou en cours de saisie) : rien n'est écrit.
fn calculer_plan_avec(
    db: &Store,
    env: Enveloppe,
    jour: Date,
    reglages: Option<PlanVersement>,
    cibles_brutes: &[(String, i64)],
    plan_programme: bool,
) -> Resultat<PlanDto> {
    let lignes = crate::portefeuille::calculer(db, env, jour)?.lignes;
    let (frais_courtier, formule) = crate::courtage::frais(db, env)?;
    let plan_programme_possible = frais_courtier.bareme.gratuit_plan_programme;
    let ordre_min_courtier = frais_courtier.bareme.ordre_minimum.cents();
    let frais = if plan_programme && plan_programme_possible { Frais::default() } else { frais_courtier.clone() };
    let detenues: Vec<&crate::portefeuille::LigneDto> =
        lignes.iter().filter(|l| l.quantite_micro > 0 && l.isin.is_some() && l.valeur_cents > 0).collect();
    let actuelles = proportions_exactes(&detenues.iter().map(|l| l.valeur_cents).collect::<Vec<_>>());
    let proportions_actuelles: Vec<CibleDto> = detenues
        .iter()
        .zip(&actuelles)
        .map(|(l, p)| CibleDto {
            isin: l.isin.clone().unwrap_or_default(),
            nom: l.nom.clone(),
            poids_micro: *p,
            valeur_cents: l.valeur_cents,
            cours_micro: l.cours_micro,
        })
        .collect();
    let mut cibles = Vec::new();
    for (isin, poids) in cibles_brutes {
        let detenue = lignes.iter().find(|l| l.isin.as_deref() == Some(isin.as_str()));
        let nom = match detenue {
            Some(l) => l.nom.clone(),
            None => crate::fiche::construire(db, isin, None).map(|f| f.nom).unwrap_or_else(|_| isin.clone()),
        };
        cibles.push(CibleDto {
            isin: isin.clone(),
            nom,
            poids_micro: *poids,
            valeur_cents: detenue.map_or(0, |l| l.valeur_cents),
            cours_micro: match detenue.and_then(|l| l.cours_micro) {
                Some(c) => Some(c),
                None => cours(db, isin).ok().flatten().map(|p| p.micro()),
            },
        });
    }
    let hors_cible: Vec<String> = lignes
        .iter()
        .filter(|l| l.quantite_micro > 0 && !cibles_brutes.iter().any(|(i, _)| l.isin.as_deref() == Some(i.as_str())))
        .map(|l| l.nom.clone())
        .collect();
    let capacite_cents = capacite(db, env, jour)?;
    let mut dto = PlanDto {
        somme_cibles_micro: cibles.iter().map(|c| c.poids_micro).sum(),
        reglages: reglages.clone(),
        cibles,
        hors_cible,
        ordres: Vec::new(),
        reportees: Vec::new(),
        non_investi_cents: 0,
        ecart_max_micro: None,
        montant_cents: None,
        versement_plafonne: false,
        capacite_cents,
        versements_pour_cible: None,
        plafond: None,
        erreur: None,
        formule,
        frais_cents: 0,
        ordre_minimum_cents: 0,
        ordre_gratuit: None,
        plan_programme: plan_programme && plan_programme_possible,
        plan_programme_possible,
        proportions_actuelles,
    };
    let Some(r) = reglages else {
        dto.erreur = Some("Indiquez le montant et le rythme des versements.".into());
        return Ok(dto);
    };
    let regulier = r.frequence != "unique";
    let periode = if r.frequence == "trimestriel" { 3 } else { 1 };
    if regulier {
        dto.plafond = echeance_plafond(capacite_cents, r.montant_cents, periode, jour).map(|e| EcheanceDto {
            versements: e.versements,
            date: e.date.to_string(),
            dernier_plafonne_cents: e.dernier_plafonne_cents,
        });
    }
    let ordre_min = r.ordre_min_cents.max(ordre_min_courtier);
    dto.ordre_minimum_cents = ordre_min;
    // Un versement au-delà du plafond est plafonné.
    let m = r.montant_cents.min(capacite_cents);
    dto.versement_plafonne = m < r.montant_cents;
    if m <= 0 {
        dto.erreur = Some("Plafond de versements atteint : aucun versement possible sur cette enveloppe.".into());
        return Ok(dto);
    }
    dto.montant_cents = Some(m);
    let lignes_cible: Vec<LigneCible> = dto
        .cibles
        .iter()
        .map(|c| LigneCible {
            cle: c.isin.clone(),
            nom: c.nom.clone(),
            valeur_cents: c.valeur_cents,
            cible_micro: c.poids_micro,
            cours: Price::from_micro(c.cours_micro.unwrap_or(0)),
        })
        .collect();
    match repartir_avec_frais(&lignes_cible, m, ordre_min, &frais) {
        Ok(rep) => {
            dto.reportees = rep
                .reportees
                .iter()
                .map(|cle| lignes_cible.iter().find(|l| &l.cle == cle).map_or(cle.clone(), |l| l.nom.clone()))
                .collect();
            dto.non_investi_cents = rep.non_investi_cents;
            dto.ecart_max_micro = Some(rep.ecart_max_micro);
            dto.frais_cents = rep.frais_cents;
            dto.ordre_gratuit = rep
                .ordre_gratuit
                .map(|i| OrdreGratuitDto { nom: rep.ordres[i].nom.clone(), economie_cents: rep.ordres[i].frais_cents });
            dto.ordres = rep
                .ordres
                .into_iter()
                .map(|o| OrdreDto {
                    isin: o.cle,
                    nom: o.nom,
                    actions: o.actions,
                    montant_cents: o.montant_cents,
                    poids_avant_micro: o.poids_avant,
                    poids_apres_micro: o.poids_apres,
                    cible_micro: o.cible_micro,
                    frais_cents: o.frais_cents,
                })
                .collect();
            if regulier {
                dto.versements_pour_cible =
                    versements_pour_cible(&lignes_cible, m, ordre_min, r.tolerance_micro, &frais);
            }
        }
        Err(e) => dto.erreur = Some(e),
    }
    Ok(dto)
}

/// Plan de versements de l'enveloppe : répartition du prochain versement, projection, échéance du plafond.
#[tauri::command]
pub fn plan_versements(etat: State<'_, Etat>, enveloppe: String) -> Resultat<PlanDto> {
    calculer_plan(&etat.db(), Enveloppe::lire(Some(&enveloppe))?, aujourd_hui())
}

#[derive(Deserialize, Debug, Clone)]
pub struct CibleSaisie {
    pub isin: String,
    pub poids_micro: i64,
}

fn enregistrer_cibles_dans(db: &mut Store, env: Enveloppe, cibles: &[CibleSaisie]) -> Resultat<()> {
    let mut vues: Vec<(String, i64)> = Vec::new();
    for c in cibles {
        if !escarcell_core::identifiants::isin_valide(&c.isin) {
            return Err(format!("ISIN invalide : {}.", c.isin));
        }
        if c.poids_micro <= 0 || c.poids_micro > 1_000_000 {
            return Err("Chaque cible doit être comprise entre 0 et 100 %.".into());
        }
        if vues.iter().any(|(i, _)| *i == c.isin) {
            return Err("Une valeur figure deux fois dans la cible.".into());
        }
        vues.push((c.isin.clone(), c.poids_micro));
    }
    db.remplacer_cibles_versement(env.code(), &vues).map_err(err)
}

fn valider_plan(p: &PlanVersement) -> Resultat<()> {
    if p.montant_cents <= 0 {
        return Err("Montant du versement : nombre positif attendu.".into());
    }
    if !FREQUENCES.contains(&p.frequence.as_str()) {
        return Err("Rythme : chaque mois, chaque trimestre ou une seule fois.".into());
    }
    if p.ordre_min_cents < 0 {
        return Err("Minimum par ordre : nombre positif ou nul attendu.".into());
    }
    if p.tolerance_micro <= 0 || p.tolerance_micro > 1_000_000 {
        return Err("Tolérance : entre 0 et 100 points.".into());
    }
    Ok(())
}

/// Contrôle des proportions saisies d'un plan complet : total exactement 100 %.
fn verifier_total(cibles: &[CibleSaisie]) -> Resultat<()> {
    let somme: i64 = cibles.iter().map(|c| c.poids_micro).sum();
    if cibles.is_empty() {
        return Err("Indiquez au moins une valeur à acheter.".into());
    }
    if somme != 1_000_000 {
        let pct = format!("{:.2}", somme as f64 / 10_000.0).replace('.', ",");
        return Err(format!("Les proportions font {pct} % : elles doivent faire 100 %."));
    }
    Ok(())
}

fn cibles_brutes(cibles: &[CibleSaisie]) -> Vec<(String, i64)> {
    cibles.iter().map(|c| (c.isin.clone(), c.poids_micro)).collect()
}

/// Plan calculé sur les réglages en cours de saisie (0.8) : la réponse se recalcule à chaque changement, sans rien
/// enregistrer.
pub fn apercu(
    etat: &Etat,
    enveloppe: Option<String>,
    plan: PlanVersement,
    cibles: Vec<CibleSaisie>,
    plan_programme: bool,
) -> Resultat<PlanDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    valider_plan(&plan)?;
    let db = etat.db();
    calculer_plan_avec(&db, env, aujourd_hui(), Some(plan), &cibles_brutes(&cibles), plan_programme)
}

#[tauri::command]
pub fn apercu_plan_versements(
    etat: State<'_, Etat>,
    enveloppe: Option<String>,
    plan: PlanVersement,
    cibles: Vec<CibleSaisie>,
    plan_programme: bool,
) -> Resultat<PlanDto> {
    apercu(&etat, enveloppe, plan, cibles, plan_programme)
}

fn enregistrer_tout(
    db: &mut Store,
    env: Enveloppe,
    plan: &PlanVersement,
    cibles: &[CibleSaisie],
    plan_programme: bool,
    jour: Date,
) -> Resultat<()> {
    valider_plan(plan)?;
    verifier_total(cibles)?;
    enregistrer_cibles_dans(db, env, cibles)?;
    db.enregistrer_plan_versement(env.code(), plan, &jour.to_string()).map_err(err)?;
    db.definir_parametre(&cle_plan_programme(env), if plan_programme { "1" } else { "0" }).map_err(err)
}

/// « Enregistrer mon plan » (0.8) : montant, rythme, proportions et plan programmé en une fois.
#[tauri::command]
pub fn enregistrer_mon_plan(
    etat: State<'_, Etat>,
    enveloppe: Option<String>,
    plan: PlanVersement,
    cibles: Vec<CibleSaisie>,
    plan_programme: bool,
) -> Resultat<PlanDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    let jour = aujourd_hui();
    let mut db = etat.db();
    enregistrer_tout(&mut db, env, &plan, &cibles, plan_programme, jour)?;
    calculer_plan(&db, env, jour)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Position;

    fn jour() -> Date {
        "2026-12-01".parse().unwrap()
    }

    fn base() -> Store {
        let mut db = Store::en_memoire().unwrap();
        let ligne = |isin: &str, nom: &str, mnemo: &str| crate::store::LigneReferentiel {
            isin: isin.into(),
            mic: "XPAR".into(),
            mnemonique: mnemo.into(),
            symbole_yahoo: Some(format!("{mnemo}.PA")),
            nom: nom.into(),
            marche: "Euronext Paris".into(),
            devise: "EUR".into(),
            statut_pea: "probable".into(),
            statut_pme: "inconnu".into(),
            forcage_pea: None,
            forcage_pme: None,
            disparue_le: None,
        };
        db.remplacer_referentiel(
            &[ligne("FR0000120271", "TOTALENERGIES", "TTE"), ligne("FR0004050250", "NEURONES", "NRO")],
            "2026-12-01",
        )
        .unwrap();
        // 60 actions TotalEnergies à 10 € (cours 10 €) = 600 € dans le PEA.
        db.ajouter_position(&Position {
            id: 0,
            enveloppe: "PEA".into(),
            isin: Some("FR0000120271".into()),
            symbole: "TTE.PA".into(),
            nom: "TotalEnergies".into(),
            quantite_micro: 60_000_000,
            pru_micro: 10_000_000,
            pays: Some("FR".into()),
            journal: false,
        })
        .unwrap();
        db.enregistrer_cotation("TTE.PA", 10_000_000, 1_764_600_000, "test").unwrap();
        db.enregistrer_cotation("NRO.PA", 40_000_000, 1_764_600_000, "test").unwrap();
        db
    }

    #[test]
    fn simulation_versement_ou_liquidites_sans_ecriture() {
        let db = base();
        db.ajouter_critere(
            &crate::store::Critere {
                id: 0,
                nom: "Poids max".into(),
                portee: "portefeuille".into(),
                mesure: "ligne.poids".into(),
                operateur: "le".into(),
                seuil: "800000".into(),
                enveloppe: "PEA".into(),
                actif: true,
            },
            "2026-12-01",
        )
        .unwrap();
        let s = simuler_dans(&db, "FR0004050250", Enveloppe::Pea, 10_000, true, jour()).unwrap();
        // 100 € à 40 € : 2 actions, 20 € non dépensés.
        assert_eq!((s.actions, s.cout_cents, s.reste_cents), (2, 8_000, 2_000));
        assert_eq!((s.nombre_lignes_avant, s.nombre_lignes_apres), (1, 2));
        assert_eq!((s.poids_max_avant_micro, s.poids_max_apres_micro), (1_000_000, 882_353));
        let c = s.capacite.unwrap();
        assert_eq!(c.avant_cents - c.apres_cents, 10_000); // un versement réduit la capacité
        assert!(!c.depasse);
        // Critère « poids ≤ 80 % » : non respecté avant comme après (88 %).
        assert_eq!(s.criteres[0].avant, "non_respecte");
        assert_eq!(s.criteres[0].apres, "non_respecte");
        // Sur les liquidités : pas de capacité affichée (inchangée).
        let s = simuler_dans(&db, "FR0004050250", Enveloppe::Pea, 10_000, false, jour()).unwrap();
        assert!(s.capacite.is_none());
        // Aucune écriture : le portefeuille est inchangé.
        assert_eq!(db.toutes_positions().unwrap().len(), 1);
        assert!(simuler_dans(&db, "FR0004050250", Enveloppe::Pea, 0, true, jour()).is_err());
    }

    #[test]
    fn plan_de_versements() {
        let mut db = base();
        let p = calculer_plan(&db, Enveloppe::Pea, jour()).unwrap();
        assert!(p.erreur.unwrap().contains("montant"));
        assert_eq!(p.hors_cible, vec!["TotalEnergies".to_string()]);
        db.enregistrer_plan_versement(
            "PEA",
            &PlanVersement {
                montant_cents: 30_000,
                frequence: "mensuel".into(),
                ordre_min_cents: 0,
                tolerance_micro: 10_000,
            },
            "2026-12-01",
        )
        .unwrap();
        // Cibles à 90 % : refusées au calcul.
        enregistrer_cibles_dans(
            &mut db,
            Enveloppe::Pea,
            &[CibleSaisie { isin: "FR0000120271".into(), poids_micro: 900_000 }],
        )
        .unwrap();
        assert!(calculer_plan(&db, Enveloppe::Pea, jour()).unwrap().erreur.unwrap().contains("100 %"));
        // 50/50 avec NEURONES, non détenue : T = 900 €, manque NEURONES 450 € → les 300 € y vont.
        enregistrer_cibles_dans(
            &mut db,
            Enveloppe::Pea,
            &[
                CibleSaisie { isin: "FR0000120271".into(), poids_micro: 500_000 },
                CibleSaisie { isin: "FR0004050250".into(), poids_micro: 500_000 },
            ],
        )
        .unwrap();
        let p = calculer_plan(&db, Enveloppe::Pea, jour()).unwrap();
        assert!(p.erreur.is_none(), "{:?}", p.erreur);
        let nro = p.ordres.iter().find(|o| o.isin == "FR0004050250").unwrap();
        assert_eq!((nro.actions, nro.montant_cents), (7, 28_000));
        assert_eq!(p.non_investi_cents, 2_000);
        assert!(p.hors_cible.is_empty());
        assert!(p.versements_pour_cible.is_some());
        // Plafond du PEA : 150 000 € de capacité (aucun versement connu) à 300 € par mois.
        assert_eq!(p.plafond.as_ref().unwrap().versements, 500);
        // Contrôles des saisies.
        assert!(enregistrer_cibles_dans(&mut db, Enveloppe::Pea, &[CibleSaisie { isin: "XX".into(), poids_micro: 1 }])
            .is_err());
        let doublon = CibleSaisie { isin: "FR0000120271".into(), poids_micro: 1 };
        assert!(enregistrer_cibles_dans(&mut db, Enveloppe::Pea, &[doublon.clone(), doublon]).is_err());
        assert!(valider_plan(&PlanVersement {
            montant_cents: 0,
            frequence: "mensuel".into(),
            ordre_min_cents: 0,
            tolerance_micro: 1
        })
        .is_err());
        assert!(valider_plan(&PlanVersement {
            montant_cents: 1,
            frequence: "annuel".into(),
            ordre_min_cents: 0,
            tolerance_micro: 1
        })
        .is_err());
    }

    fn reglage(montant_cents: i64, frequence: &str) -> PlanVersement {
        PlanVersement { montant_cents, frequence: frequence.into(), ordre_min_cents: 0, tolerance_micro: 10_000 }
    }

    /// 0.8 : proportions actuelles proposées, frais du courtier compris, versement unique, enregistrement en une fois.
    #[test]
    fn mon_versement_frais_compris() {
        let mut db = base();
        // Aucune proportion enregistrée : celles du portefeuille sont proposées (une seule ligne : 100 %).
        let p = calculer_plan(&db, Enveloppe::Pea, jour()).unwrap();
        assert_eq!(p.proportions_actuelles.len(), 1);
        assert_eq!(p.proportions_actuelles[0].poids_micro, 1_000_000);
        assert_eq!(p.formule, "Personnalisée");
        // Fortuneo Starter, 300 € une seule fois, moitié NEURONES (40 €), moitié TotalEnergies (10 €).
        crate::courtage::definir(&db, Enveloppe::Pea, "fortuneo_starter", &[], 0).unwrap();
        let cibles = vec![
            CibleSaisie { isin: "FR0000120271".into(), poids_micro: 500_000 },
            CibleSaisie { isin: "FR0004050250".into(), poids_micro: 500_000 },
        ];
        let p = calculer_plan_avec(
            &db,
            Enveloppe::Pea,
            jour(),
            Some(reglage(30_000, "unique")),
            &cibles_brutes(&cibles),
            false,
        )
        .unwrap();
        assert!(p.erreur.is_none(), "{:?}", p.erreur);
        assert_eq!(p.formule, "Fortuneo — Starter");
        let investi: i64 = p.ordres.iter().map(|o| o.montant_cents).sum();
        assert_eq!(investi + p.frais_cents + p.non_investi_cents, 30_000);
        assert!(p.frais_cents > 0);
        assert!(p.ordre_gratuit.is_some(), "ordre de moins de 500 €");
        assert!(p.plafond.is_none() && p.versements_pour_cible.is_none(), "versement unique : pas de projection");
        assert!(!p.plan_programme_possible);
        // Trade Republic en plan programmé : aucun frais.
        crate::courtage::definir(&db, Enveloppe::Pea, "trade_republic", &[], 0).unwrap();
        let p = calculer_plan_avec(
            &db,
            Enveloppe::Pea,
            jour(),
            Some(reglage(30_000, "mensuel")),
            &cibles_brutes(&cibles),
            true,
        )
        .unwrap();
        assert!(p.plan_programme && p.plan_programme_possible);
        assert_eq!(p.frais_cents, 0);
        assert!(p.versements_pour_cible.is_some());
        // Enregistrement en une fois ; proportions à 90 % refusées, rien n'est écrit.
        let faux = vec![CibleSaisie { isin: "FR0000120271".into(), poids_micro: 900_000 }];
        assert!(enregistrer_tout(&mut db, Enveloppe::Pea, &reglage(30_000, "mensuel"), &faux, true, jour())
            .unwrap_err()
            .contains("90,00 %"));
        assert!(db.plan_versement("PEA").unwrap().is_none());
        enregistrer_tout(&mut db, Enveloppe::Pea, &reglage(30_000, "trimestriel"), &cibles, true, jour()).unwrap();
        let p = calculer_plan(&db, Enveloppe::Pea, jour()).unwrap();
        assert_eq!(p.reglages.unwrap().frequence, "trimestriel");
        assert_eq!(p.cibles.len(), 2);
        assert!(p.plan_programme);
    }
}
