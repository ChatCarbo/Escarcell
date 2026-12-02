//! Synthèse « Mon épargne » du tableau de bord (0.4, lot 6) : épargne de précaution, plafond du PEA,
//! répartition des livrets, composition et diversification du PEA, masquage des montants.
//! Uniquement des faits, chacun avec le critère qui le produit ; aucun conseil.

use escarcell_core::synthese::{
    deplacements, diversification, etf_large_d_apres_le_nom, objectif, proportion, EtatLivret, LigneDiversification,
    Methode, Seuils, MOIS, MOTS_ETF_LARGE,
};
use escarcell_core::{Money, Rate};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::enveloppe::Enveloppe;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Plafond légal des versements sur un PEA.
pub const PLAFOND_PEA: Money = Money::from_cents(15_000_000);

const METHODE: &str = "precaution.methode";
const MONTANT: &str = "precaution.montant_cents";
const NB_MOIS: &str = "precaution.mois";
pub(crate) const VERSEMENTS_PEA: &str = "pea.versements_cents";
pub(crate) const OUVERTURE_PEA: &str = "pea.ouverture";
pub(crate) const VERSEMENTS_PME: &str = "pea_pme.versements_cents";
pub(crate) const OUVERTURE_PME: &str = "pea_pme.ouverture";
/// Plafond des versements du PEA et du PEA-PME ensemble.
pub const PLAFOND_CUMUL: Money = Money::from_cents(22_500_000);
const SEUIL_ETF: &str = "diversification.part_etf_large_micro";
const SEUIL_ACTIONS: &str = "diversification.actions_min";
const SEUIL_SECTEURS: &str = "diversification.secteurs_min";
const SEUIL_POIDS: &str = "diversification.poids_max_micro";
const MASQUER: &str = "affichage.masquer_montants";

fn entier(db: &Store, cle: &str) -> Resultat<Option<i64>> {
    Ok(db.parametre(cle).map_err(err)?.and_then(|v| v.parse().ok()))
}

/// Réglages de la synthèse (Paramètres).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReglagesSynthese {
    /// « montant », « revenu » ou « depenses » ; `None` : pas d'objectif.
    pub methode: Option<String>,
    /// Montant fixe, ou revenu ou dépenses mensuels.
    pub montant_cents: Option<i64>,
    pub mois: u8,
    /// Total des versements sur le PEA, saisi (prioritaire sur le journal des opérations).
    pub pea_versements_cents: Option<i64>,
    pub pea_ouverture: Option<String>,
    /// Total des versements bruts sur le PEA-PME, saisi.
    #[serde(default)]
    pub pea_pme_versements_cents: Option<i64>,
    #[serde(default)]
    pub pea_pme_ouverture: Option<String>,
    pub seuil_part_etf_large_micro: i64,
    pub seuil_actions_min: u32,
    pub seuil_secteurs_min: u32,
    pub seuil_poids_max_micro: i64,
}

pub(crate) fn lire_reglages(db: &Store) -> Resultat<ReglagesSynthese> {
    let d = Seuils::default();
    Ok(ReglagesSynthese {
        methode: db.parametre(METHODE).map_err(err)?.filter(|m| Methode::depuis_code(m).is_some()),
        montant_cents: entier(db, MONTANT)?,
        mois: entier(db, NB_MOIS)?.map(|m| m.clamp(1, 12) as u8).unwrap_or(3),
        pea_versements_cents: entier(db, VERSEMENTS_PEA)?,
        pea_ouverture: db.parametre(OUVERTURE_PEA).map_err(err)?,
        pea_pme_versements_cents: entier(db, VERSEMENTS_PME)?,
        pea_pme_ouverture: db.parametre(OUVERTURE_PME).map_err(err)?,
        seuil_part_etf_large_micro: entier(db, SEUIL_ETF)?.unwrap_or(d.part_etf_large.micro()),
        seuil_actions_min: entier(db, SEUIL_ACTIONS)?.map(|v| v as u32).unwrap_or(d.actions_min),
        seuil_secteurs_min: entier(db, SEUIL_SECTEURS)?.map(|v| v as u32).unwrap_or(d.secteurs_min),
        seuil_poids_max_micro: entier(db, SEUIL_POIDS)?.unwrap_or(d.poids_max.micro()),
    })
}

#[tauri::command]
pub fn reglages_synthese(etat: State<'_, Etat>) -> Resultat<ReglagesSynthese> {
    lire_reglages(&etat.db())
}

fn ecrire_reglages(db: &Store, r: &ReglagesSynthese, jour: escarcell_core::Date) -> Resultat<()> {
    if let Some(m) = &r.methode {
        if Methode::depuis_code(m).is_none() {
            return Err("Méthode d'objectif inconnue.".into());
        }
        match r.montant_cents {
            Some(c) if c > 0 && c <= 1_000_000_000 => {}
            _ => return Err("Indiquez un montant positif (10 000 000 € au plus).".into()),
        }
    }
    if !MOIS.contains(&r.mois) {
        return Err("Le nombre de mois va de 1 à 12.".into());
    }
    if let Some(v) = r.pea_versements_cents {
        if !(0..=PLAFOND_PEA.cents()).contains(&v) {
            return Err("Les versements sur un PEA vont de 0 à 150 000 €.".into());
        }
    }
    if let Some(d) = &r.pea_ouverture {
        let d: escarcell_core::Date = d.parse().map_err(|_| "Date d'ouverture invalide.".to_string())?;
        if d > jour || d < escarcell_core::Date::new(1992, 7, 16).expect("date") {
            return Err("La date d'ouverture du PEA doit être comprise entre juillet 1992 et aujourd'hui.".into());
        }
    }
    if let Some(v) = r.pea_pme_versements_cents {
        if !(0..=PLAFOND_CUMUL.cents()).contains(&v) {
            return Err("Les versements sur un PEA-PME vont de 0 à 225 000 €.".into());
        }
        if r.pea_versements_cents.unwrap_or(0) + v > PLAFOND_CUMUL.cents() {
            return Err("Les versements du PEA et du PEA-PME ne peuvent pas dépasser 225 000 € au total.".into());
        }
    }
    if let Some(d) = &r.pea_pme_ouverture {
        let d: escarcell_core::Date = d.parse().map_err(|_| "Date d'ouverture invalide.".to_string())?;
        if d > jour || d < escarcell_core::Date::new(2014, 3, 5).expect("date") {
            return Err("La date d'ouverture du PEA-PME doit être comprise entre mars 2014 et aujourd'hui.".into());
        }
    }
    let taux_ok = |v: i64| (0..=1_000_000).contains(&v);
    if !taux_ok(r.seuil_part_etf_large_micro) || !taux_ok(r.seuil_poids_max_micro) {
        return Err("Les seuils en pourcentage vont de 0 à 100 %.".into());
    }
    if !(1..=100).contains(&r.seuil_actions_min) || !(1..=20).contains(&r.seuil_secteurs_min) {
        return Err("Seuils : de 1 à 100 actions, de 1 à 20 secteurs.".into());
    }
    let ecrire = |cle: &str, v: Option<String>| -> Resultat<()> {
        match v {
            Some(v) => db.definir_parametre(cle, &v),
            None => db.supprimer_parametre(cle),
        }
        .map_err(err)
    };
    ecrire(METHODE, r.methode.clone())?;
    ecrire(MONTANT, r.methode.as_ref().and(r.montant_cents).map(|v| v.to_string()))?;
    ecrire(NB_MOIS, Some(r.mois.to_string()))?;
    ecrire(VERSEMENTS_PEA, r.pea_versements_cents.map(|v| v.to_string()))?;
    ecrire(OUVERTURE_PEA, r.pea_ouverture.clone())?;
    ecrire(VERSEMENTS_PME, r.pea_pme_versements_cents.map(|v| v.to_string()))?;
    ecrire(OUVERTURE_PME, r.pea_pme_ouverture.clone())?;
    ecrire(SEUIL_ETF, Some(r.seuil_part_etf_large_micro.to_string()))?;
    ecrire(SEUIL_ACTIONS, Some(r.seuil_actions_min.to_string()))?;
    ecrire(SEUIL_SECTEURS, Some(r.seuil_secteurs_min.to_string()))?;
    ecrire(SEUIL_POIDS, Some(r.seuil_poids_max_micro.to_string()))?;
    Ok(())
}

#[tauri::command]
pub fn definir_reglages_synthese(etat: State<'_, Etat>, reglages: ReglagesSynthese) -> Resultat<ReglagesSynthese> {
    let db = etat.db();
    ecrire_reglages(&db, &reglages, crate::commands::aujourd_hui())?;
    lire_reglages(&db)
}

#[tauri::command]
pub fn masquer_montants(etat: State<'_, Etat>) -> Resultat<bool> {
    Ok(etat.db().parametre(MASQUER).map_err(err)?.as_deref() == Some("1"))
}

#[tauri::command]
pub fn definir_masquage(etat: State<'_, Etat>, masquer: bool) -> Resultat<bool> {
    etat.db().definir_parametre(MASQUER, if masquer { "1" } else { "0" }).map_err(err)?;
    Ok(masquer)
}

/// Correction d'un titre par l'utilisateur (`None` : valeur d'origine).
#[tauri::command]
pub fn corriger_titre(
    etat: State<'_, Etat>,
    symbole: String,
    secteur: Option<String>,
    etf_large: Option<bool>,
) -> Resultat<()> {
    let secteur = secteur.map(|s| s.trim().chars().take(60).collect::<String>()).filter(|s| !s.is_empty());
    etat.db().corriger_profil(&symbole, secteur.as_deref(), etf_large).map_err(err)
}

// ---------- Synthèse ----------

#[derive(Serialize)]
pub struct PrecautionDto {
    pub methode: String,
    pub mois: u8,
    pub montant_cents: i64,
    pub objectif_cents: i64,
    pub part_micro: i64,
}

#[derive(Serialize)]
pub struct DeplacementDto {
    pub de: String,
    pub vers: String,
    pub montant_cents: i64,
    pub taux_de_micro: i64,
    pub taux_vers_micro: i64,
}

#[derive(Serialize)]
pub struct TitreDto {
    pub symbole: String,
    pub nom: String,
    pub valeur_cents: i64,
    pub poids_micro: i64,
    /// « ETF » ou « Action ».
    #[serde(rename = "type")]
    pub type_: String,
    /// Type déduit du nom, faute de profil.
    pub type_deduit: bool,
    pub etf_large: bool,
    pub etf_large_corrige: bool,
    pub secteur: Option<String>,
    pub secteur_corrige: bool,
}

#[derive(Serialize)]
pub struct DiversificationDto {
    pub diversifie: bool,
    pub condition: Option<u8>,
    pub lignes: usize,
    pub actions: usize,
    pub etf: usize,
    pub secteurs: usize,
    pub secteurs_inconnus: usize,
    pub poids_max_micro: i64,
    pub plus_grosse_ligne: String,
    pub part_etf_micro: i64,
    pub part_etf_large_micro: i64,
}

#[derive(Serialize)]
pub struct SyntheseDto {
    pub livrets_cents: i64,
    pub precaution: Option<PrecautionDto>,
    pub pea_versements_cents: Option<i64>,
    /// « saisie » ou « operations ».
    pub pea_versements_source: Option<&'static str>,
    pub pea_plafond_cents: i64,
    pub pea_part_plafond_micro: i64,
    pub livrets_detenus: usize,
    pub deplacements: Vec<DeplacementDto>,
    pub pea_valeur_cents: i64,
    /// PEA-PME : versements bruts (saisis ou des opérations), et s'il est détenu (lignes ou compte).
    pub pea_pme_versements_cents: Option<i64>,
    pub pea_pme_versements_source: Option<&'static str>,
    pub pea_pme_detenu: bool,
    /// Plafonds : PEA + PEA-PME (225 000 €) et capacités restantes (versements inconnus comptés pour 0).
    pub plafond_cumul_cents: i64,
    pub reste_pea_cents: i64,
    pub reste_pme_cents: i64,
    pub diversification: Option<DiversificationDto>,
    pub titres: Vec<TitreDto>,
    pub reglages: ReglagesSynthese,
    pub mots_etf_large: Vec<&'static str>,
}

/// Type d'un titre sans profil : d'après son nom.
pub(crate) fn type_d_apres_le_nom(nom: &str) -> &'static str {
    let n = nom.to_lowercase();
    if n.contains("etf") || n.contains("ucits") || n.contains("tracker") {
        "ETF"
    } else {
        "Action"
    }
}

/// Synthèse à partir des livrets (type, nom, solde, plafond, taux) et des lignes du PEA (symbole, nom, valeur).
pub fn calculer(
    db: &Store,
    livrets: &[(String, Money, Money, Rate)],
    lignes_pea: &[(String, String, Money)],
) -> Resultat<SyntheseDto> {
    let r = lire_reglages(db)?;
    let total_livrets = Money::from_cents(livrets.iter().map(|l| l.1.cents()).sum());
    let precaution = match (r.methode.as_deref().and_then(Methode::depuis_code), r.montant_cents) {
        (Some(m), Some(c)) if c > 0 => {
            let o = objectif(m, Money::from_cents(c), r.mois);
            Some(PrecautionDto {
                methode: m.code().into(),
                mois: r.mois,
                montant_cents: c,
                objectif_cents: o.cents(),
                part_micro: proportion(total_livrets, o).micro(),
            })
        }
        _ => None,
    };
    let (versements, source) = match crate::enveloppe::versements(db, Enveloppe::Pea)? {
        Some((v, s)) => (Some(v), Some(s)),
        None => (None, None),
    };
    let (versements_pme, source_pme) = match crate::enveloppe::versements(db, Enveloppe::PeaPme)? {
        Some((v, s)) => (Some(v), Some(s)),
        None => (None, None),
    };
    let plafonds = crate::enveloppe::plafonds(db, crate::commands::aujourd_hui())?;
    let pme_detenu = versements_pme.is_some()
        || !db.positions(Enveloppe::PeaPme.code()).map_err(err)?.is_empty()
        || db.comptes().map_err(err)?.iter().any(|c| c.type_ == Enveloppe::PeaPme.code());

    let etats: Vec<EtatLivret> = livrets
        .iter()
        .map(|(nom, solde, plafond, taux)| EtatLivret {
            nom: nom.clone(),
            solde: *solde,
            plafond: *plafond,
            taux: *taux,
        })
        .collect();
    let deplacements = deplacements(&etats)
        .into_iter()
        .map(|d| DeplacementDto {
            de: etats[d.de].nom.clone(),
            vers: etats[d.vers].nom.clone(),
            montant_cents: d.montant.cents(),
            taux_de_micro: etats[d.de].taux.micro(),
            taux_vers_micro: etats[d.vers].taux.micro(),
        })
        .collect();

    let valeur_pea = Money::from_cents(lignes_pea.iter().map(|l| l.2.cents().max(0)).sum());
    let mut titres = Vec::new();
    for (symbole, nom, valeur) in lignes_pea {
        let p = db.profil(symbole).map_err(err)?.unwrap_or_default();
        let (type_, deduit) = match p.type_.as_deref() {
            Some(t) => (t.to_string(), false),
            None => (type_d_apres_le_nom(nom).to_string(), true),
        };
        let etf = type_ == "ETF";
        let large_auto = etf && etf_large_d_apres_le_nom(nom);
        titres.push(TitreDto {
            symbole: symbole.clone(),
            nom: nom.clone(),
            valeur_cents: valeur.cents(),
            poids_micro: proportion(*valeur, valeur_pea).micro(),
            etf_large: etf && p.etf_large_manuel.unwrap_or(large_auto),
            etf_large_corrige: p.etf_large_manuel.is_some(),
            secteur: if etf { None } else { p.secteur_manuel.clone().or(p.secteur.clone()) },
            secteur_corrige: p.secteur_manuel.is_some(),
            type_,
            type_deduit: deduit,
        });
    }
    let seuils = Seuils {
        part_etf_large: Rate::from_micro(r.seuil_part_etf_large_micro),
        actions_min: r.seuil_actions_min,
        secteurs_min: r.seuil_secteurs_min,
        poids_max: Rate::from_micro(r.seuil_poids_max_micro),
    };
    let lignes_div: Vec<LigneDiversification> = titres
        .iter()
        .map(|t| LigneDiversification {
            valeur: Money::from_cents(t.valeur_cents),
            etf: t.type_ == "ETF",
            etf_large: t.etf_large,
            secteur: t.secteur.clone(),
        })
        .collect();
    let diversification = diversification(&lignes_div, seuils).map(|d| DiversificationDto {
        diversifie: d.diversifie,
        condition: d.condition,
        lignes: d.lignes,
        actions: d.actions,
        etf: d.etf,
        secteurs: d.secteurs,
        secteurs_inconnus: d.secteurs_inconnus,
        poids_max_micro: d.poids_max.micro(),
        plus_grosse_ligne: titres.iter().max_by_key(|t| t.valeur_cents).map(|t| t.nom.clone()).unwrap_or_default(),
        part_etf_micro: d.part_etf.micro(),
        part_etf_large_micro: d.part_etf_large.micro(),
    });
    titres.sort_by_key(|t| std::cmp::Reverse(t.valeur_cents));
    Ok(SyntheseDto {
        livrets_cents: total_livrets.cents(),
        precaution,
        pea_versements_cents: versements,
        pea_versements_source: source,
        pea_plafond_cents: PLAFOND_PEA.cents(),
        pea_part_plafond_micro: versements.map(|v| proportion(Money::from_cents(v), PLAFOND_PEA).micro()).unwrap_or(0),
        livrets_detenus: livrets.len(),
        deplacements,
        pea_valeur_cents: valeur_pea.cents(),
        pea_pme_versements_cents: versements_pme,
        pea_pme_versements_source: source_pme,
        pea_pme_detenu: pme_detenu,
        plafond_cumul_cents: PLAFOND_CUMUL.cents(),
        reste_pea_cents: plafonds.reste_pea.cents(),
        reste_pme_cents: plafonds.reste_pme.cents(),
        diversification,
        titres,
        reglages: r,
        mots_etf_large: MOTS_ETF_LARGE.to_vec(),
    })
}

#[tauri::command]
pub fn synthese_epargne(etat: State<'_, Etat>) -> Resultat<SyntheseDto> {
    let livrets: Vec<(String, Money, Money, Rate)> = crate::livrets::tous(&etat)?
        .into_iter()
        .filter(|l| l.compte_id.is_some())
        .map(|l| {
            (
                l.nom,
                Money::from_cents(l.solde_cents),
                Money::from_cents(l.plafond_cents),
                Rate::from_micro(l.taux_micro),
            )
        })
        .collect();
    let pf = crate::portefeuille::portefeuille(&etat, Enveloppe::Pea)?;
    let lignes: Vec<(String, String, Money)> =
        pf.lignes.iter().map(|l| (l.symbole.clone(), l.nom.clone(), Money::from_cents(l.valeur_cents))).collect();
    calculer(&etat.db(), &livrets, &lignes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jour() -> escarcell_core::Date {
        "2026-11-27".parse().unwrap()
    }

    fn e(euros: i64) -> Money {
        Money::from_euros(euros)
    }

    fn pea() -> Vec<(String, String, Money)> {
        [
            ("AI.PA", "Air Liquide SA", 2_094),
            ("DCAM.PA", "Amundi PEA Monde (MSCI World) UCITS ETF", 9_876),
            ("AM.PA", "Dassault Aviation SA", 3_014),
            ("TTE.PA", "TotalEnergies SE", 3_918),
        ]
        .iter()
        .map(|(s, n, v)| (s.to_string(), n.to_string(), e(*v)))
        .collect()
    }

    #[test]
    fn synthese_complete() {
        let db = Store::en_memoire().unwrap();
        db.enregistrer_profil("AI.PA", "Action", Some("Matériaux"), 1).unwrap();
        db.enregistrer_profil("DCAM.PA", "ETF", None, 1).unwrap();
        db.enregistrer_profil("TTE.PA", "Action", Some("Énergie"), 1).unwrap();
        // Dassault sans profil : type déduit du nom (action), secteur inconnu.
        let livrets = vec![
            ("Livret A".to_string(), e(6_150), e(22_950), Rate::from_micro(17_000)),
            ("LEP".to_string(), e(9_000), e(10_000), Rate::from_micro(25_000)),
        ];
        // Sans objectif ni versements.
        let s = calculer(&db, &livrets, &pea()).unwrap();
        assert!(s.precaution.is_none() && s.pea_versements_cents.is_none());
        assert_eq!(s.deplacements.len(), 1);
        assert_eq!(
            (s.deplacements[0].de.as_str(), s.deplacements[0].vers.as_str(), s.deplacements[0].montant_cents),
            ("Livret A", "LEP", 100_000)
        );
        let d = s.diversification.as_ref().unwrap();
        assert!(d.diversifie && d.condition == Some(1));
        assert_eq!((d.secteurs, d.secteurs_inconnus), (2, 1));
        assert_eq!(s.titres[0].symbole, "DCAM.PA");
        assert!(s.titres[0].etf_large);
        assert!(s.titres.iter().any(|t| t.symbole == "AM.PA" && t.type_deduit && t.secteur.is_none()));

        // Objectif 3 mois de revenu à 2 500 € ; versements saisis 91 500 €.
        let mut r = lire_reglages(&db).unwrap();
        r.methode = Some("revenu".into());
        r.montant_cents = Some(250_000);
        r.mois = 3;
        r.pea_versements_cents = Some(9_150_000);
        r.pea_ouverture = Some("2019-03-01".into());
        ecrire_reglages(&db, &r, jour()).unwrap();
        let s = calculer(&db, &livrets, &pea()).unwrap();
        let p = s.precaution.unwrap();
        assert_eq!((p.objectif_cents, p.part_micro), (750_000, 2_020_000));
        assert_eq!((s.pea_versements_source, s.pea_part_plafond_micro), (Some("saisie"), 610_000));

        // Correction : l'ETF n'est pas large ; le secteur de Dassault est saisi.
        db.corriger_profil("DCAM.PA", None, Some(false)).unwrap();
        db.corriger_profil("AM.PA", Some("Industrie"), None).unwrap();
        let s = calculer(&db, &livrets, &pea()).unwrap();
        let d = s.diversification.unwrap();
        assert!(!d.diversifie);
        assert_eq!((d.secteurs, d.secteurs_inconnus, d.part_etf_large_micro), (3, 0, 0));
        // Une mise à jour du profil ne touche pas aux corrections.
        db.enregistrer_profil("DCAM.PA", "ETF", None, 2).unwrap();
        assert_eq!(db.profil("DCAM.PA").unwrap().unwrap().etf_large_manuel, Some(false));
    }

    #[test]
    fn reglages_controles() {
        let db = Store::en_memoire().unwrap();
        let base = lire_reglages(&db).unwrap();
        let essai = |f: &dyn Fn(&mut ReglagesSynthese)| {
            let mut r = base.clone();
            f(&mut r);
            ecrire_reglages(&db, &r, jour())
        };
        assert!(essai(&|r| r.methode = Some("autre".into())).is_err());
        assert!(essai(&|r| r.methode = Some("montant".into())).is_err(), "montant manquant");
        assert!(essai(&|r| r.mois = 13).is_err());
        assert!(essai(&|r| r.pea_versements_cents = Some(15_000_001)).is_err());
        assert!(essai(&|r| r.pea_ouverture = Some("2030-01-01".into())).is_err());
        // PEA-PME : 225 000 € au plus, et PEA + PEA-PME 225 000 € au total.
        assert!(essai(&|r| r.pea_pme_versements_cents = Some(22_500_001)).is_err());
        assert!(essai(&|r| {
            r.pea_versements_cents = Some(15_000_000);
            r.pea_pme_versements_cents = Some(7_500_001);
        })
        .unwrap_err()
        .contains("225 000"));
        assert!(essai(&|r| {
            r.pea_versements_cents = Some(15_000_000);
            r.pea_pme_versements_cents = Some(7_500_000);
        })
        .is_ok());
        assert!(essai(&|r| r.pea_pme_ouverture = Some("2013-01-01".into())).is_err());
        assert!(essai(&|r| r.seuil_poids_max_micro = 1_000_001).is_err());
        assert!(essai(&|r| r.seuil_secteurs_min = 0).is_err());
        // Supprimer l'objectif efface aussi le montant.
        essai(&|r| {
            r.methode = Some("montant".into());
            r.montant_cents = Some(500_000);
        })
        .unwrap();
        essai(&|r| r.methode = None).unwrap();
        let r = lire_reglages(&db).unwrap();
        assert_eq!((r.methode, r.montant_cents), (None, None));
    }

    #[test]
    fn versements_du_journal() {
        let mut db = Store::en_memoire().unwrap();
        db.ajouter_dividende("PEA", "2026-01-02", None, "X", 100, "x").unwrap(); // ouvre le compte PEA
        let pea = db.comptes().unwrap()[0].id;
        db.ajouter_operation(&crate::store::Operation {
            id: 0,
            compte_id: pea,
            date: "2025-01-02".into(),
            type_: "VERSEMENT".into(),
            montant_cents: Some(500_000),
            isin: None,
            quantite_micro: None,
            cours_micro: None,
            frais_cents: 0,
            valeur_plan_cents: None,
            libelle: None,
        })
        .unwrap();
        let s = calculer(&db, &[], &[]).unwrap();
        assert_eq!((s.pea_versements_cents, s.pea_versements_source), (Some(500_000), Some("operations")));
        assert!(s.diversification.is_none());
    }
}
