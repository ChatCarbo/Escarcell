//! Formule de frais de courtage choisie pour chaque plan (PEA, PEA-PME), depuis la 0.8. Elle sert au rééquilibrage
//! et servira au plan de versements.
//!
//! Réglages (`parametres`) : `courtage.<plan>.formule` (code d'une formule prête ou « personnalisee »),
//! `courtage.<plan>.tranches` (grille personnalisée) et `courtage.<plan>.ordre_minimum_cents`. Sans formule choisie,
//! les frais des réglages de la 0.4 à la 0.7.5 (minimum et pourcentage du rééquilibrage) sont repris en grille
//! personnalisée : rien ne change pour qui ne touche à rien.

use escarcell_core::courtage::{self as c, Bareme, Tranche};
use escarcell_core::repartition::Frais;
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

/// Montants des exemples affichés sous la formule, en euros.
const EXEMPLES: [i64; 7] = [100, 300, 500, 1_000, 2_000, 5_000, 10_000];
/// Montant minimal d'un ordre en saisie : 100 000 €.
const ORDRE_MINIMUM_MAX: i64 = 10_000_000;

fn cle(env: Enveloppe, nom: &str) -> String {
    format!("courtage.{}.{nom}", env.prefixe())
}

/// Clés des réglages de frais du rééquilibrage, de la 0.4 à la 0.7.5.
fn cle_ancienne(env: Enveloppe, nom: &str) -> String {
    match env {
        Enveloppe::Pea => format!("repartition.{nom}"),
        Enveloppe::PeaPme => format!("repartition_pea_pme.{nom}"),
    }
}

fn entier(db: &Store, cle: &str) -> Resultat<Option<i64>> {
    Ok(db.parametre(cle).map_err(err)?.and_then(|v| v.trim().parse().ok()))
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct TrancheDto {
    /// Montant d'ordre jusqu'auquel la tranche s'applique (inclus) ; `None` : sans limite.
    pub jusqu_a_cents: Option<i64>,
    pub fixe_cents: i64,
    pub taux_micro: i64,
    pub minimum_cents: i64,
    pub plafond_cents: Option<i64>,
}

impl From<&Tranche> for TrancheDto {
    fn from(t: &Tranche) -> Self {
        TrancheDto {
            jusqu_a_cents: t.jusqu_a.map(Money::cents),
            fixe_cents: t.fixe.cents(),
            taux_micro: t.taux.micro(),
            minimum_cents: t.minimum.cents(),
            plafond_cents: t.plafond.map(Money::cents),
        }
    }
}

impl From<&TrancheDto> for Tranche {
    fn from(t: &TrancheDto) -> Self {
        Tranche {
            jusqu_a: t.jusqu_a_cents.map(Money::from_cents),
            fixe: Money::from_cents(t.fixe_cents),
            taux: Rate::from_micro(t.taux_micro),
            minimum: Money::from_cents(t.minimum_cents),
            plafond: t.plafond_cents.map(Money::from_cents),
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct FormuleDto {
    pub code: String,
    pub nom: String,
    pub source: String,
    pub date: String,
    pub remarques: String,
    pub tranches: Vec<TrancheDto>,
    pub gratuit_premier_du_mois_cents: Option<i64>,
    pub gratuit_plan_programme: bool,
    pub ordre_minimum_cents: i64,
}

impl From<&c::Formule> for FormuleDto {
    fn from(f: &c::Formule) -> Self {
        FormuleDto {
            code: f.code.into(),
            nom: f.nom.into(),
            source: f.source.into(),
            date: f.date.into(),
            remarques: f.remarques.into(),
            tranches: f.bareme.tranches.iter().map(TrancheDto::from).collect(),
            gratuit_premier_du_mois_cents: f.bareme.gratuit_premier_du_mois.map(Money::cents),
            gratuit_plan_programme: f.bareme.gratuit_plan_programme,
            ordre_minimum_cents: f.bareme.ordre_minimum.cents(),
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ExempleDto {
    pub montant_cents: i64,
    pub frais_cents: i64,
    /// Gratuit s'il est le premier ordre du mois (formule avec ordre gratuit).
    pub gratuit_possible: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CourtageDto {
    pub enveloppe: String,
    /// Code de la formule choisie, ou « personnalisee ».
    pub formule: String,
    pub nom: String,
    /// Grille en vigueur (celle de la formule, ou la grille personnalisée).
    pub tranches: Vec<TrancheDto>,
    pub ordre_minimum_cents: i64,
    pub gratuit_premier_du_mois_cents: Option<i64>,
    /// Aucune formule choisie : grille reprise des anciens réglages du rééquilibrage.
    pub reprise: bool,
    pub exemples: Vec<ExempleDto>,
    pub plafond_legal: String,
    pub formules: Vec<FormuleDto>,
}

/// Formule en vigueur pour un plan : (code, nom, barème, reprise des anciens réglages).
fn lire(db: &Store, env: Enveloppe) -> Resultat<(String, String, Bareme, bool)> {
    let code = db.parametre(&cle(env, "formule")).map_err(err)?;
    match code.as_deref() {
        None => {
            let minimum = entier(db, &cle_ancienne(env, "frais_fixes_cents"))?.unwrap_or(0);
            let taux = entier(db, &cle_ancienne(env, "frais_micro"))?.unwrap_or(0);
            let b = Bareme::ancien(Money::from_cents(minimum), Rate::from_micro(taux));
            Ok((c::PERSONNALISEE.into(), "Personnalisée".into(), b, true))
        }
        Some(c::PERSONNALISEE) => {
            let tranches = db
                .parametre(&cle(env, "tranches"))
                .map_err(err)?
                .and_then(|t| c::lire_tranches(&t))
                .ok_or("La grille de frais personnalisée est illisible : saisissez-la de nouveau.")?;
            let ordre_minimum = Money::from_cents(entier(db, &cle(env, "ordre_minimum_cents"))?.unwrap_or(0));
            let b = Bareme { tranches, ordre_minimum, ..Bareme::default() };
            b.valider().map_err(err)?;
            Ok((c::PERSONNALISEE.into(), "Personnalisée".into(), b, false))
        }
        Some(code) => {
            let f = c::formule(code)
                .ok_or_else(|| format!("Formule de courtage inconnue ({code}) : choisissez-la de nouveau."))?;
            Ok((f.code.into(), f.nom.into(), f.bareme, false))
        }
    }
}

/// Frais à appliquer aux ordres du plan, plafond légal compris (PEA et PEA-PME), et nom de la formule.
pub(crate) fn frais(db: &Store, env: Enveloppe) -> Resultat<(Frais, String)> {
    let (_, nom, bareme, _) = lire(db, env)?;
    Ok((Frais { bareme, plafond_legal: true }, nom))
}

pub(crate) fn etat(db: &Store, env: Enveloppe) -> Resultat<CourtageDto> {
    let (formule, nom, b, reprise) = lire(db, env)?;
    Ok(CourtageDto {
        enveloppe: env.code().into(),
        formule,
        nom,
        tranches: b.tranches.iter().map(TrancheDto::from).collect(),
        ordre_minimum_cents: b.ordre_minimum.cents(),
        gratuit_premier_du_mois_cents: b.gratuit_premier_du_mois.map(Money::cents),
        reprise,
        exemples: EXEMPLES
            .iter()
            .map(|&e| {
                let m = Money::from_euros(e);
                ExempleDto {
                    montant_cents: m.cents(),
                    frais_cents: b.frais(m, true).cents(),
                    gratuit_possible: b.gratuit_possible(m),
                }
            })
            .collect(),
        plafond_legal: c::SOURCE_PLAFOND_LEGAL.into(),
        formules: c::formules().iter().map(FormuleDto::from).collect(),
    })
}

pub(crate) fn definir(
    db: &Store,
    env: Enveloppe,
    formule: &str,
    tranches: &[TrancheDto],
    ordre_minimum_cents: i64,
) -> Resultat<()> {
    if formule == c::PERSONNALISEE {
        if !(0..=ORDRE_MINIMUM_MAX).contains(&ordre_minimum_cents) {
            return Err("Montant minimal d'un ordre : de 0 à 100 000 €.".into());
        }
        let b = Bareme {
            tranches: tranches.iter().map(Tranche::from).collect(),
            ordre_minimum: Money::from_cents(ordre_minimum_cents),
            ..Bareme::default()
        };
        b.valider().map_err(err)?;
        db.definir_parametre(&cle(env, "tranches"), &c::ecrire_tranches(&b.tranches)).map_err(err)?;
        db.definir_parametre(&cle(env, "ordre_minimum_cents"), &ordre_minimum_cents.to_string()).map_err(err)?;
    } else if c::formule(formule).is_none() {
        return Err("Formule de courtage inconnue.".into());
    }
    db.definir_parametre(&cle(env, "formule"), formule).map_err(err)
}

#[tauri::command]
pub fn courtage(etat: State<'_, Etat>, enveloppe: Option<String>) -> Resultat<CourtageDto> {
    self::etat(&etat.db(), Enveloppe::lire(enveloppe.as_deref())?)
}

#[tauri::command]
pub fn definir_courtage(
    etat: State<'_, Etat>,
    enveloppe: Option<String>,
    formule: String,
    tranches: Option<Vec<TrancheDto>>,
    ordre_minimum_cents: Option<i64>,
) -> Resultat<CourtageDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    let db = etat.db();
    definir(&db, env, &formule, tranches.as_deref().unwrap_or(&[]), ordre_minimum_cents.unwrap_or(0))?;
    self::etat(&db, env)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(jusqu_a: Option<i64>, fixe: i64, taux: i64) -> TrancheDto {
        TrancheDto { jusqu_a_cents: jusqu_a, fixe_cents: fixe, taux_micro: taux, minimum_cents: 0, plafond_cents: None }
    }

    #[test]
    fn reprise_des_anciens_reglages() {
        let db = Store::en_memoire().unwrap();
        // Rien de réglé : aucun frais.
        let e = etat(&db, Enveloppe::Pea).unwrap();
        assert!(e.reprise && e.formule == c::PERSONNALISEE);
        assert!(e.exemples.iter().all(|x| x.frais_cents == 0));
        // 0.7.5 : 1,99 € minimum et 0,5 % sur le PEA-PME seulement.
        db.definir_parametre("repartition_pea_pme.frais_fixes_cents", "199").unwrap();
        db.definir_parametre("repartition_pea_pme.frais_micro", "5000").unwrap();
        let (f, nom) = frais(&db, Enveloppe::PeaPme).unwrap();
        assert_eq!(nom, "Personnalisée");
        assert_eq!(f.de(Money::from_euros(1_000)), Money::from_cents(500));
        assert_eq!(f.de(Money::from_euros(500)), Money::from_cents(250), "1,99 € sous le plafond légal");
        assert_eq!(f.de(Money::from_euros(100)), Money::from_cents(50), "1,99 € ramenés à 0,50 %");
        assert_eq!(frais(&db, Enveloppe::Pea).unwrap().0.de(Money::from_euros(1_000)), Money::ZERO);
    }

    #[test]
    fn formule_prete_et_personnalisee() {
        let db = Store::en_memoire().unwrap();
        definir(&db, Enveloppe::Pea, "fortuneo_starter", &[], 0).unwrap();
        let e = etat(&db, Enveloppe::Pea).unwrap();
        assert_eq!((e.formule.as_str(), e.reprise), ("fortuneo_starter", false));
        assert_eq!(e.gratuit_premier_du_mois_cents, Some(50_000));
        let x500 = e.exemples.iter().find(|x| x.montant_cents == 50_000).unwrap();
        assert_eq!((x500.frais_cents, x500.gratuit_possible), (175, true));
        // Le PEA-PME garde son propre réglage.
        assert!(etat(&db, Enveloppe::PeaPme).unwrap().reprise);
        // Grille personnalisée : 2 € jusqu'à 1 000 €, puis 0,2 % ; ordre minimal 50 €.
        let g = [t(Some(100_000), 200, 0), t(None, 0, 2_000)];
        definir(&db, Enveloppe::Pea, c::PERSONNALISEE, &g, 5_000).unwrap();
        let e = etat(&db, Enveloppe::Pea).unwrap();
        assert_eq!((e.tranches, e.ordre_minimum_cents), (g.to_vec(), 5_000));
        assert_eq!(frais(&db, Enveloppe::Pea).unwrap().0.bareme.ordre_minimum, Money::from_euros(50));
        // Erreurs : formule inconnue, grille invalide, minimum hors limites. Le réglage précédent est gardé.
        assert!(definir(&db, Enveloppe::Pea, "inconnue", &[], 0).is_err());
        assert!(definir(&db, Enveloppe::Pea, c::PERSONNALISEE, &[t(Some(100), 1, 0)], 0).is_err());
        assert!(definir(&db, Enveloppe::Pea, c::PERSONNALISEE, &g, -1).is_err());
        assert_eq!(etat(&db, Enveloppe::Pea).unwrap().ordre_minimum_cents, 5_000);
        // Code inconnu en base (base d'une version plus récente) : message clair.
        db.definir_parametre("courtage.pea.formule", "nouvelle_formule").unwrap();
        assert!(etat(&db, Enveloppe::Pea).unwrap_err().contains("choisissez-la de nouveau"));
    }
}
