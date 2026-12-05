//! Évolution du patrimoine (0.5) : une valeur par fin de mois pour les livrets (reconstituée à partir des
//! opérations), le PEA et le PEA-PME (relevés de valeur enregistrés à l'actualisation des cours ou saisis).

use escarcell_core::patrimoine::{fins_de_mois, totaux, valeurs_aux_dates, variation};
use escarcell_core::reperes;
use escarcell_core::{Date, Money};
use serde::Serialize;
use tauri::State;

use crate::commands::aujourd_hui;
use crate::enveloppe::Enveloppe;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct SerieDto {
    pub cle: String,
    pub libelle: String,
    pub couleur: String,
    /// Une valeur par date (centimes), `None` si inconnue.
    pub valeurs: Vec<Option<i64>>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct VariationDto {
    pub depuis: String,
    pub debut_cents: i64,
    pub fin_cents: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ValorisationDto {
    pub date: String,
    pub enveloppe: String,
    pub valeur_cents: i64,
    pub origine: String,
}

/// Hausse des prix sur la période (0.7.5), d'après l'indice des prix de l'Insee.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct InflationDto {
    /// Premier mois de la période dont l'indice est publié (AAAA-MM).
    pub debut: String,
    /// Mois de référence des euros constants : dernier indice publié (AAAA-MM).
    pub reference: String,
    pub hausse_micro: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EvolutionDto {
    pub dates: Vec<String>,
    pub series: Vec<SerieDto>,
    pub total: Vec<Option<i64>>,
    /// Total en euros constants, aux prix du mois de référence ; vide pour un mois sans indice publié.
    pub total_constant: Vec<Option<i64>>,
    pub inflation: Option<InflationDto>,
    pub variation: Option<VariationDto>,
    pub valorisations: Vec<ValorisationDto>,
}

/// Premier mois montré selon la période (« 1a », « 3a », « 5a », sinon tout).
pub(crate) fn debut_periode(periode: Option<&str>, jour: Date) -> Option<Date> {
    let ans = match periode? {
        "1a" => 1,
        "3a" => 3,
        "5a" => 5,
        _ => return None,
    };
    Date::new(jour.year() - ans, jour.month(), 1).ok()
}

pub fn calculer(db: &Store, jour: Date, periode: Option<&str>) -> Resultat<EvolutionDto> {
    // Livrets : opérations de chaque livret détenu.
    let mut livrets = Vec::new();
    for c in db.comptes().map_err(err)?.into_iter().filter(|c| matches!(c.type_.as_str(), "LIVRET_A" | "LDDS" | "LEP"))
    {
        let ops = db.operations(c.id).map_err(err)?;
        let premiere = ops.iter().filter_map(|o| o.date.parse::<Date>().ok()).min();
        if let Some(p) = premiere {
            livrets.push((c.type_.clone(), ops, db.interets_releves(c.id).map_err(err)?, p));
        }
    }
    let valorisations = db.valorisations().map_err(err)?;
    let releves = |env: Enveloppe| -> Vec<(Date, Money)> {
        valorisations
            .iter()
            .filter(|v| v.1 == env.code())
            .filter_map(|v| Some((v.0.parse::<Date>().ok()?, Money::from_cents(v.2))))
            .collect()
    };
    let (pea, pme) = (releves(Enveloppe::Pea), releves(Enveloppe::PeaPme));

    let premier = livrets.iter().map(|l| l.3).chain(pea.iter().chain(&pme).map(|r| r.0)).min();
    let debut = match (premier, debut_periode(periode, jour)) {
        (Some(p), Some(b)) => Some(p.max(b)),
        (p, _) => p,
    };
    let dates = debut.map(|d| fins_de_mois(d, jour)).unwrap_or_default();

    let mut series = Vec::new();
    if !livrets.is_empty() {
        let mut valeurs = Vec::with_capacity(dates.len());
        for &d in &dates {
            let mut total: Option<Money> = None;
            for (t, ops, rel, premiere) in &livrets {
                if *premiere <= d {
                    let (mut solde, annees) = crate::livrets::simulation(t, ops, rel, d)?;
                    // Au 31 décembre, les intérêts de l'année sont crédités : ils comptent dans ce point.
                    if d.month() == 12 && d.day() == 31 {
                        solde += annees.iter().filter(|a| a.annee == d.year()).map(|a| a.interets).sum::<Money>();
                    }
                    total = Some(total.unwrap_or(Money::ZERO) + solde);
                }
            }
            valeurs.push(total);
        }
        series.push(("livrets", "Livrets", "var(--env-livrets)", valeurs));
    }
    for (env, rel, couleur) in
        [(Enveloppe::Pea, &pea, "var(--env-pea)"), (Enveloppe::PeaPme, &pme, "var(--env-pea-pme)")]
    {
        if !rel.is_empty() {
            series.push((env.code(), env.libelle(), couleur, valeurs_aux_dates(rel, &dates)));
        }
    }
    let valeurs: Vec<Vec<Option<Money>>> = series.iter().map(|s| s.3.clone()).collect();
    let total = totaux(&valeurs);
    let var = variation(&dates, &total);

    // Euros constants (0.7.5) : chaque point aux prix du dernier mois publié par l'Insee.
    let ipc = db.ipc().map_err(err)?;
    let fin_mois = dates.last().map(|d| format!("{:04}-{:02}", d.year(), d.month()));
    let reference = ipc.iter().rev().find(|(m, _)| fin_mois.as_ref().is_some_and(|f| m <= f)).cloned();
    let total_constant: Vec<Option<i64>> = dates
        .iter()
        .zip(&total)
        .map(|(d, t)| {
            let (_, r) = reference.as_ref()?;
            reperes::euros_constants(t.as_ref()?.cents(), reperes::ipc_du_mois(&ipc, *d)?, *r)
        })
        .collect();
    let inflation = reference.as_ref().and_then(|(mois_ref, r)| {
        let (d, i) = dates.iter().find_map(|d| Some((d, reperes::ipc_du_mois(&ipc, *d)?)))?;
        Some(InflationDto {
            debut: format!("{:04}-{:02}", d.year(), d.month()),
            reference: mois_ref.clone(),
            hausse_micro: reperes::inflation(i, *r)?.micro(),
        })
    });

    Ok(EvolutionDto {
        dates: dates.iter().map(Date::to_string).collect(),
        series: series
            .into_iter()
            .map(|(cle, libelle, couleur, v)| SerieDto {
                cle: cle.into(),
                libelle: libelle.into(),
                couleur: couleur.into(),
                valeurs: v.into_iter().map(|x| x.map(|m| m.cents())).collect(),
            })
            .collect(),
        total: total.into_iter().map(|x| x.map(|m| m.cents())).collect(),
        total_constant,
        inflation,
        variation: var.map(|(d, a, b)| VariationDto {
            depuis: d.to_string(),
            debut_cents: a.cents(),
            fin_cents: b.cents(),
        }),
        valorisations: valorisations
            .into_iter()
            .rev()
            .map(|(date, enveloppe, valeur_cents, origine)| ValorisationDto { date, enveloppe, valeur_cents, origine })
            .collect(),
    })
}

#[tauri::command]
pub fn evolution_patrimoine(etat: State<'_, Etat>, periode: Option<String>) -> Resultat<EvolutionDto> {
    calculer(&etat.db(), aujourd_hui(), periode.as_deref())
}

/// Valeur passée du PEA ou du PEA-PME saisie par l'utilisateur (relevé annuel du courtier, par exemple).
fn ajouter(db: &Store, date: &str, enveloppe: &str, valeur_cents: i64, jour: Date) -> Resultat<()> {
    let env = Enveloppe::lire(Some(enveloppe))?;
    let d: Date = date.parse().map_err(|_| "Date invalide.".to_string())?;
    if d > jour {
        return Err("La date ne peut pas être dans le futur.".into());
    }
    if d < Date::new(1992, 7, 16).expect("date") {
        return Err("La date doit être postérieure à la création du PEA (juillet 1992).".into());
    }
    if !(0..=10_000_000_000).contains(&valeur_cents) {
        return Err("Valeur invalide.".into());
    }
    db.enregistrer_valorisation(&d.to_string(), env.code(), valeur_cents, "saisie").map_err(err)
}

#[tauri::command]
pub fn ajouter_valorisation(
    etat: State<'_, Etat>,
    date: String,
    enveloppe: String,
    valeur_cents: i64,
    periode: Option<String>,
) -> Resultat<EvolutionDto> {
    let jour = aujourd_hui();
    let db = etat.db();
    ajouter(&db, &date, &enveloppe, valeur_cents, jour)?;
    calculer(&db, jour, periode.as_deref())
}

#[tauri::command]
pub fn supprimer_valorisation(
    etat: State<'_, Etat>,
    date: String,
    enveloppe: String,
    periode: Option<String>,
) -> Resultat<EvolutionDto> {
    let db = etat.db();
    db.supprimer_valorisation(&date, &enveloppe).map_err(err)?;
    calculer(&db, aujourd_hui(), periode.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Compte, Operation};

    fn jour() -> Date {
        "2026-03-15".parse().unwrap()
    }

    #[test]
    fn livrets_releves_et_total() {
        let db = Store::en_memoire().unwrap();
        assert!(calculer(&db, jour(), None).unwrap().dates.is_empty(), "rien de suivi");
        let id = db
            .ajouter_compte(&Compte {
                id: 0,
                nom: "Livret A".into(),
                type_: "LIVRET_A".into(),
                etablissement: String::new(),
                produit: None,
                ouverture: "2025-12-01".into(),
            })
            .unwrap();
        db.ajouter_operation(&Operation {
            id: 0,
            compte_id: id,
            date: "2025-12-10".into(),
            type_: "VERSEMENT".into(),
            montant_cents: Some(1_000_000),
            isin: None,
            quantite_micro: None,
            cours_micro: None,
            frais_cents: 0,
            valeur_plan_cents: None,
            libelle: None,
        })
        .unwrap();
        // PEA : relevé auto en janvier, saisie en mars ; une valeur auto ne remplace pas une saisie.
        db.enregistrer_valorisation("2026-01-20", "PEA", 500_000, "auto").unwrap();
        db.enregistrer_valorisation("2026-03-01", "PEA", 520_000, "saisie").unwrap();
        db.enregistrer_valorisation("2026-03-01", "PEA", 1, "auto").unwrap();
        let e = calculer(&db, jour(), None).unwrap();
        assert_eq!(e.dates, vec!["2025-12-31", "2026-01-31", "2026-02-28", "2026-03-15"]);
        let livrets = &e.series[0];
        // 10 000 € versés le 10/12/2025 (rémunérés à partir du 16/12) : au 31/12, intérêts de la quinzaine
        // compris ; même solde fin janvier.
        assert!(livrets.valeurs[0].unwrap() > 1_000_000);
        assert_eq!(livrets.valeurs[0], livrets.valeurs[1]);
        assert_eq!(e.series[1].valeurs, vec![None, Some(500_000), None, Some(520_000)]);
        // Total : avant le premier relevé du PEA, livrets seuls ; en février, PEA inconnu.
        assert_eq!(e.total[0], livrets.valeurs[0]);
        assert_eq!(e.total[2], None);
        assert_eq!(e.total[3], Some(livrets.valeurs[3].unwrap() + 520_000));
        assert_eq!(e.valorisations[0].origine, "saisie");
        // Période d'un an : à partir de mars 2025, mais pas avant le premier suivi.
        assert_eq!(calculer(&db, jour(), Some("1a")).unwrap().dates[0], "2025-12-31");
    }

    #[test]
    fn controles_de_saisie() {
        let db = Store::en_memoire().unwrap();
        assert!(ajouter(&db, "2026-04-01", "PEA", 100, jour()).is_err(), "futur");
        assert!(ajouter(&db, "1990-01-01", "PEA", 100, jour()).is_err());
        assert!(ajouter(&db, "2026-01-01", "CTO", 100, jour()).is_err());
        assert!(ajouter(&db, "2026-01-01", "PEA", -1, jour()).is_err());
        ajouter(&db, "2025-12-31", "PEA_PME", 300_000, jour()).unwrap();
        assert_eq!(db.valorisations().unwrap()[0].1, "PEA_PME");
    }
}
