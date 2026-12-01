//! Critères personnels et liste de surveillance (0.6, lot 4). Aucun critère n'est créé par l'application :
//! l'utilisateur crée les siens, €scarcell les évalue (respecté, non respecté, non évaluable). Vocabulaire
//! neutre, aucun jugement sur une valeur ou sur le portefeuille.

use escarcell_core::criteres::{
    evaluer, evaluer_portefeuille, lire_seuil, mesure, Etat, LignePortefeuille, Operateur, Portee, ValeurMesure,
    CATALOGUE,
};
use escarcell_core::Date;
use serde::Serialize;
use tauri::State;

use crate::commands::aujourd_hui;
use crate::enveloppe::Enveloppe;
use crate::fiche::{construire, FicheDto, RatioDto};
use crate::store::{Critere, Store};
use crate::Etat as EtatApp;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct MesureDto {
    pub cle: &'static str,
    pub libelle: &'static str,
    pub portee: &'static str,
    pub nature: &'static str,
}

/// Catalogue des mesures proposées à la création d'un critère.
#[tauri::command]
pub fn catalogue_mesures() -> Vec<MesureDto> {
    CATALOGUE
        .iter()
        .map(|m| MesureDto { cle: m.cle, libelle: m.libelle, portee: m.portee.code(), nature: m.nature.code() })
        .collect()
}

#[tauri::command]
pub fn criteres(etat: State<'_, EtatApp>) -> Resultat<Vec<Critere>> {
    etat.db().criteres().map_err(err)
}

fn valider(c: &Critere) -> Resultat<Critere> {
    let nom = c.nom.trim();
    if nom.is_empty() || nom.chars().count() > 100 {
        return Err("Donnez un nom au critère (100 caractères au plus).".into());
    }
    let portee = Portee::depuis_code(&c.portee).ok_or("Portée inconnue.")?;
    let m = mesure(&c.mesure).filter(|m| m.portee == portee).ok_or("Mesure inconnue pour cette portée.")?;
    let op = Operateur::depuis_code(&c.operateur).ok_or("Opérateur inconnu.")?;
    if !m.nature.accepte(op) {
        return Err("Pour cette mesure, choisissez « est » ou « n'est pas ».".into());
    }
    lire_seuil(m.nature, &c.seuil).ok_or("Seuil illisible.")?;
    if !["PEA", "PEA_PME", "TOUS"].contains(&c.enveloppe.as_str()) {
        return Err("Enveloppe inconnue.".into());
    }
    Ok(Critere { nom: nom.to_string(), seuil: c.seuil.trim().to_string(), ..c.clone() })
}

fn ajouter(db: &Store, c: &Critere, jour: Date) -> Resultat<Vec<Critere>> {
    let c = valider(c)?;
    db.ajouter_critere(&c, &jour.to_string()).map_err(err)?;
    db.criteres().map_err(err)
}

#[tauri::command]
pub fn ajouter_critere(etat: State<'_, EtatApp>, critere: Critere) -> Resultat<Vec<Critere>> {
    ajouter(&etat.db(), &critere, aujourd_hui())
}

#[tauri::command]
pub fn activer_critere(etat: State<'_, EtatApp>, id: i64, actif: bool) -> Resultat<Vec<Critere>> {
    let db = etat.db();
    db.activer_critere(id, actif).map_err(err)?;
    db.criteres().map_err(err)
}

#[tauri::command]
pub fn supprimer_critere(etat: State<'_, EtatApp>, id: i64) -> Resultat<Vec<Critere>> {
    let db = etat.db();
    db.supprimer_critere(id).map_err(err)?;
    db.criteres().map_err(err)
}

fn suivre(db: &Store, isin: &str, mic: &str, jour: Date) -> Resultat<()> {
    if !db.referentiel_isin(isin).map_err(err)?.iter().any(|l| l.mic == mic) {
        return Err("Valeur introuvable dans le référentiel.".into());
    }
    db.ajouter_surveillance(isin, mic, None, &jour.to_string()).map_err(err)
}

/// Ajoute une valeur du référentiel à la liste de surveillance.
#[tauri::command]
pub fn ajouter_surveillance(etat: State<'_, EtatApp>, isin: String, mic: String) -> Resultat<()> {
    suivre(&etat.db(), &isin, &mic, aujourd_hui())
}

#[tauri::command]
pub fn retirer_surveillance(etat: State<'_, EtatApp>, isin: String) -> Resultat<()> {
    etat.db().retirer_surveillance(&isin).map_err(err)?;
    Ok(())
}

// ---------- Évaluation ----------

fn ratio(r: &RatioDto) -> ValeurMesure {
    r.valeur.map_or(ValeurMesure::Absente, ValeurMesure::Nombre)
}

/// Valeur d'une mesure « valeur » d'après la fiche (dernier exercice connu, cours enregistré).
pub fn valeur_mesure(f: &FicheDto, cle: &str) -> ValeurMesure {
    let dernier = f.exercices.first();
    let par_exercice =
        |g: fn(&crate::fiche::ExerciceDto) -> &RatioDto| dernier.map_or(ValeurMesure::Absente, |e| ratio(g(e)));
    let texte = |v: Option<&String>| {
        v.filter(|s| !s.trim().is_empty()).map_or(ValeurMesure::Absente, |s| ValeurMesure::Texte(s.clone()))
    };
    let eligible = |e: Option<bool>| e.map_or(ValeurMesure::Absente, ValeurMesure::Booleen);
    match cle {
        "per" => ratio(&f.per),
        "rendement" => ratio(&f.rendement),
        "taux_distribution" => par_exercice(|e| &e.taux_distribution),
        "marge_operationnelle" => par_exercice(|e| &e.marge_operationnelle),
        "marge_nette" => par_exercice(|e| &e.marge_nette),
        "dette_nette_ebitda" => par_exercice(|e| &e.dette_nette_sur_ebitda),
        "gearing" => par_exercice(|e| &e.gearing),
        "roe" => par_exercice(|e| &e.roe),
        "croissance_ca_5" => ratio(&f.croissance.ca_5),
        "croissance_bpa_5" => ratio(&f.croissance.bpa_5),
        "croissance_dpa_5" => ratio(&f.croissance.dpa_5),
        "annees_dividende" if !f.exercices.is_empty() => {
            ValeurMesure::Nombre(f.croissance.annees_dividende as i64 * 1_000_000)
        }
        "cours" => match &f.cours {
            Some(c) if c.devise == "EUR" => ValeurMesure::Nombre(c.cours_micro),
            _ => ValeurMesure::Absente,
        },
        "eligible_pea" => eligible(f.referentiel.as_ref().and_then(|r| r.pea.eligible)),
        "eligible_pea_pme" => eligible(f.referentiel.as_ref().and_then(|r| r.pea_pme.eligible)),
        "secteur" => texte(f.profil.as_ref().and_then(|p| p.secteur.as_ref())),
        "pays_siege" => texte(f.profil.as_ref().and_then(|p| p.pays_siege.as_ref())),
        _ => ValeurMesure::Absente,
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct LigneSuiviDto {
    pub isin: String,
    pub nom: String,
    pub mnemonique: Option<String>,
    pub suivie: bool,
    /// Enveloppes où la valeur est détenue.
    pub detenue: Vec<String>,
    pub cours_micro: Option<i64>,
    pub cours_horodatage: Option<i64>,
    /// Un état par critère « valeur » actif, dans l'ordre de `criteres_valeur`.
    pub etats: Vec<&'static str>,
    /// Valeur mesurée (millionièmes, texte ou oui/non), pour l'info-bulle.
    pub mesures: Vec<Option<String>>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct DetailDto {
    pub nom: String,
    pub valeur_micro: Option<i64>,
    pub etat: &'static str,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CriterePortefeuilleDto {
    pub critere: Critere,
    pub ensemble: &'static str,
    pub details: Vec<DetailDto>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct SuiviDto {
    pub criteres_valeur: Vec<Critere>,
    pub lignes: Vec<LigneSuiviDto>,
    pub portefeuille: Vec<CriterePortefeuilleDto>,
}

fn texte_mesure(v: &ValeurMesure) -> Option<String> {
    match v {
        ValeurMesure::Nombre(n) => Some(n.to_string()),
        ValeurMesure::Texte(t) => Some(t.clone()),
        ValeurMesure::Booleen(b) => Some(if *b { "oui" } else { "non" }.into()),
        ValeurMesure::Absente => None,
    }
}

/// Ligne du portefeuille pour les critères : secteur de la fiche s'il est saisi, sinon celui du profil du titre
/// (corrigé ou d'après la source de cours) ; pays de la ligne.
pub(crate) fn ligne_portefeuille(
    db: &Store,
    l: &crate::portefeuille::LigneDto,
    env: Enveloppe,
) -> Resultat<LignePortefeuille> {
    let fiche = match &l.isin {
        Some(i) => db.profil_societe(i).map_err(err)?.and_then(|p| p.secteur),
        None => None,
    };
    let profil = db.profil(&l.symbole).map_err(err)?.unwrap_or_default();
    Ok(LignePortefeuille {
        nom: format!("{}{}", l.nom, if env == Enveloppe::PeaPme { " (PEA-PME)" } else { "" }),
        valeur_cents: l.valeur_cents,
        secteur: fiche.or(profil.secteur_manuel).or(profil.secteur),
        pays: l.pays.clone(),
    })
}

/// Lignes de l'enveloppe (« PEA », « PEA_PME » ou « TOUS »), avec leur ISIN et leur enveloppe.
pub(crate) fn lignes_avec_isin(
    db: &Store,
    enveloppe: &str,
    jour: Date,
) -> Resultat<Vec<(Option<String>, Enveloppe, LignePortefeuille)>> {
    let envs: Vec<Enveloppe> = match enveloppe {
        "PEA" => vec![Enveloppe::Pea],
        "PEA_PME" => vec![Enveloppe::PeaPme],
        _ => vec![Enveloppe::Pea, Enveloppe::PeaPme],
    };
    let mut res = Vec::new();
    for env in envs {
        for l in crate::portefeuille::calculer(db, env, jour)?.lignes {
            res.push((l.isin.clone(), env, ligne_portefeuille(db, &l, env)?));
        }
    }
    Ok(res)
}

fn lignes_portefeuille(db: &Store, enveloppe: &str, jour: Date) -> Resultat<Vec<LignePortefeuille>> {
    Ok(lignes_avec_isin(db, enveloppe, jour)?.into_iter().map(|(_, _, l)| l).collect())
}

fn tableau(db: &Store, jour: Date) -> Resultat<SuiviDto> {
    let criteres: Vec<Critere> = db.criteres().map_err(err)?.into_iter().filter(|c| c.actif).collect();
    let (valeur, portefeuille): (Vec<Critere>, Vec<Critere>) =
        criteres.into_iter().partition(|c| c.portee == Portee::Valeur.code());

    // Valeurs de la liste de surveillance seulement : le tableau aide à choisir de nouvelles valeurs (une ligne
    // détenue y figure si elle est suivie, avec son badge).
    let suivies = db.surveillance().map_err(err)?;
    let mut isins: Vec<String> = Vec::new();
    for (i, _, _) in &suivies {
        if !isins.contains(i) {
            isins.push(i.clone());
        }
    }
    let mut lignes = Vec::new();
    for isin in isins {
        let Ok(f) = construire(db, &isin, None) else { continue };
        let mesures: Vec<ValeurMesure> = valeur.iter().map(|c| valeur_mesure(&f, &c.mesure)).collect();
        let etats = valeur
            .iter()
            .zip(&mesures)
            .map(|(c, v)| match Operateur::depuis_code(&c.operateur) {
                Some(op) => evaluer(&c.mesure, op, &c.seuil, v).code(),
                None => Etat::NonEvaluable.code(),
            })
            .collect();
        lignes.push(LigneSuiviDto {
            suivie: suivies.iter().any(|(i, _, _)| *i == isin),
            detenue: f.positions.iter().map(|p| p.enveloppe.clone()).collect(),
            cours_micro: f.cours.as_ref().map(|c| c.cours_micro),
            cours_horodatage: f.cours.as_ref().map(|c| c.horodatage),
            mnemonique: f.mnemonique.clone(),
            nom: f.nom.clone(),
            isin,
            etats,
            mesures: mesures.iter().map(texte_mesure).collect(),
        });
    }
    lignes.sort_by_key(|l| l.nom.to_lowercase());

    let mut evaluations = Vec::new();
    for c in portefeuille {
        let l = lignes_portefeuille(db, &c.enveloppe, jour)?;
        let e = match Operateur::depuis_code(&c.operateur) {
            Some(op) => evaluer_portefeuille(&c.mesure, op, &c.seuil, &l),
            None => evaluer_portefeuille("", Operateur::Egal, "", &[]),
        };
        evaluations.push(CriterePortefeuilleDto {
            critere: c,
            ensemble: e.ensemble.code(),
            details: e
                .details
                .into_iter()
                .map(|(nom, v, etat)| DetailDto { nom, valeur_micro: v, etat: etat.code() })
                .collect(),
        });
    }
    Ok(SuiviDto { criteres_valeur: valeur, lignes, portefeuille: evaluations })
}

/// Tableau de suivi : valeurs de la liste de surveillance, une colonne par critère
/// « valeur » actif ; critères « portefeuille » évalués sur chaque ligne, secteur ou pays. Sans appel réseau :
/// cours enregistrés et données fondamentales déjà récupérées.
#[tauri::command]
pub fn tableau_suivi(etat: State<'_, EtatApp>) -> Resultat<SuiviDto> {
    tableau(&etat.db(), aujourd_hui())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jour() -> Date {
        "2026-12-01".parse().unwrap()
    }

    fn critere(nom: &str, portee: &str, mesure: &str, op: &str, seuil: &str) -> Critere {
        Critere {
            id: 0,
            nom: nom.into(),
            portee: portee.into(),
            mesure: mesure.into(),
            operateur: op.into(),
            seuil: seuil.into(),
            enveloppe: "TOUS".into(),
            actif: true,
        }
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
            &[ligne("FR0004050250", "NEURONES", "NRO"), ligne("FR0000120271", "TOTALENERGIES", "TTE")],
            "2026-12-01",
        )
        .unwrap();
        db
    }

    #[test]
    fn base_vierge_sans_critere() {
        let db = base();
        assert!(db.criteres().unwrap().is_empty());
        let t = tableau(&db, jour()).unwrap();
        assert!(t.criteres_valeur.is_empty() && t.lignes.is_empty() && t.portefeuille.is_empty());
    }

    #[test]
    fn controles_a_la_creation() {
        let db = base();
        assert!(ajouter(&db, &critere("", "valeur", "per", "lt", "15000000"), jour()).is_err());
        assert!(ajouter(&db, &critere("PER", "valeur", "inconnue", "lt", "1"), jour()).is_err());
        assert!(ajouter(&db, &critere("PER", "portefeuille", "per", "lt", "1"), jour()).is_err());
        assert!(ajouter(&db, &critere("Secteur", "valeur", "secteur", "lt", "Énergie"), jour()).is_err());
        assert!(ajouter(&db, &critere("PER", "valeur", "per", "lt", "quinze"), jour()).is_err());
        assert!(ajouter(&db, &critere("PEA", "valeur", "eligible_pea", "eq", "peut-être"), jour()).is_err());
        let l = ajouter(&db, &critere(" PER bas ", "valeur", "per", "lt", "15000000"), jour()).unwrap();
        assert_eq!(l[0].nom, "PER bas");
    }

    #[test]
    fn evaluation_des_valeurs_suivies_et_detenues() {
        let db = base();
        suivre(&db, "FR0004050250", "XPAR", jour()).unwrap();
        assert!(suivre(&db, "FR0004050250", "XAMS", jour()).is_err());
        ajouter(&db, &critere("PEA", "valeur", "eligible_pea", "eq", "oui"), jour()).unwrap();
        ajouter(&db, &critere("PER", "valeur", "per", "lt", "15000000"), jour()).unwrap();
        // NEURONES : exercice saisi, cours enregistré → PER 20.
        let e = escarcell_core::ratios::Exercice {
            annee: 2025,
            devise: "EUR".into(),
            resultat_net: Some(48_000_000),
            actions: Some(24_000_000),
            ..Default::default()
        };
        db.enregistrer_exercice("FR0004050250", "manuel", &e, "2026-12-01").unwrap();
        db.enregistrer_cotation("NRO.PA", 40_000_000, 1_764_600_000, "Yahoo Finance").unwrap();
        // TOTALENERGIES : détenue, sans données → PER non évaluable.
        db.ajouter_position(&crate::store::Position {
            id: 0,
            enveloppe: "PEA".into(),
            isin: Some("FR0000120271".into()),
            symbole: "TTE.PA".into(),
            nom: "TotalEnergies".into(),
            quantite_micro: 10_000_000,
            pru_micro: 50_000_000,
            pays: Some("FR".into()),
            journal: false,
        })
        .unwrap();
        let t = tableau(&db, jour()).unwrap();
        assert_eq!(t.criteres_valeur.len(), 2);
        let nro = t.lignes.iter().find(|l| l.isin == "FR0004050250").unwrap();
        assert!(nro.suivie && nro.detenue.is_empty());
        assert_eq!(nro.etats, vec!["respecte", "non_respecte"]);
        assert_eq!(nro.mesures[1].as_deref(), Some("20000000"));
        // TOTALENERGIES, détenue mais non suivie : absente du tableau ; suivie, elle y figure avec son badge.
        assert!(!t.lignes.iter().any(|l| l.isin == "FR0000120271"));
        suivre(&db, "FR0000120271", "XPAR", jour()).unwrap();
        let t = tableau(&db, jour()).unwrap();
        let tte = t.lignes.iter().find(|l| l.isin == "FR0000120271").unwrap();
        assert!(tte.suivie && tte.detenue == vec!["PEA".to_string()]);
        assert_eq!(tte.etats, vec!["respecte", "non_evaluable"]);
        // Critère désactivé : plus de colonne.
        let id = db.criteres().unwrap().iter().find(|c| c.mesure == "per").unwrap().id;
        db.activer_critere(id, false).unwrap();
        assert_eq!(tableau(&db, jour()).unwrap().criteres_valeur.len(), 1);
        // Retrait de la liste : la valeur disparaît du tableau.
        db.retirer_surveillance("FR0004050250").unwrap();
        assert_eq!(tableau(&db, jour()).unwrap().lignes.len(), 1);
    }

    #[test]
    fn criteres_de_portefeuille() {
        let db = base();
        let pos = |isin: &str, sym: &str, env: &str, q: i64| crate::store::Position {
            id: 0,
            enveloppe: env.into(),
            isin: Some(isin.into()),
            symbole: sym.into(),
            nom: sym.into(),
            quantite_micro: q,
            pru_micro: 10_000_000,
            pays: Some("FR".into()),
            journal: false,
        };
        db.ajouter_position(&pos("FR0000120271", "TTE.PA", "PEA", 6_000_000)).unwrap();
        db.ajouter_position(&pos("FR0004050250", "NRO.PA", "PEA_PME", 4_000_000)).unwrap();
        ajouter(&db, &critere("Poids max", "portefeuille", "ligne.poids", "le", "500000"), jour()).unwrap();
        let mut pea = critere("Lignes PEA", "portefeuille", "portefeuille.nombre_lignes", "ge", "2000000");
        pea.enveloppe = "PEA".into();
        ajouter(&db, &pea, jour()).unwrap();
        let t = tableau(&db, jour()).unwrap();
        // Sur PEA + PEA-PME : 60 % / 40 % → la plus grosse ligne dépasse 50 %.
        let poids = t.portefeuille.iter().find(|c| c.critere.mesure == "ligne.poids").unwrap();
        assert_eq!(poids.ensemble, "non_respecte");
        assert_eq!(poids.details.len(), 2);
        // Sur le PEA seul : une ligne, moins de 2.
        let n = t.portefeuille.iter().find(|c| c.critere.enveloppe == "PEA").unwrap();
        assert_eq!(n.ensemble, "non_respecte");
    }
}
