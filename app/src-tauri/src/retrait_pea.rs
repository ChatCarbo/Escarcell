//! Simulation de l'impôt d'un retrait du PEA. Rien n'est enregistré.

use escarcell_core::retrait_pea::{self, Simulation};
use escarcell_core::{Date, Money};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::enveloppe::Enveloppe;
use crate::Etat;

type Resultat<T> = Result<T, String>;

/// Données du plan proposées dans le formulaire : valeur des titres, versements nets, date d'ouverture.
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct DonneesPeaDto {
    pub valeur_cents: i64,
    pub versements_cents: Option<i64>,
    /// "saisie" (réglages de la synthèse), "operations" (journal des versements) ou "investi" (quantité × PRU,
    /// approximation à corriger).
    pub versements_source: Option<String>,
    pub ouverture: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct DemandeRetrait {
    pub montant_cents: i64,
    pub date: String,
    pub valeur_cents: i64,
    pub versements_cents: i64,
    pub ouverture: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct SimulationDto {
    pub retrait_cents: i64,
    pub gain_du_plan_cents: i64,
    pub part_de_gain_cents: i64,
    pub impot_revenu_cents: i64,
    pub prelevements_sociaux_cents: i64,
    pub net_cents: i64,
    pub taux_ir_micro: i64,
    pub taux_ps_micro: i64,
    pub cinq_ans: bool,
    pub date_cinq_ans: String,
    pub cloture: bool,
    pub approximatif: bool,
}

impl From<Simulation> for SimulationDto {
    fn from(s: Simulation) -> Self {
        SimulationDto {
            retrait_cents: s.retrait.cents(),
            gain_du_plan_cents: s.gain_du_plan.cents(),
            part_de_gain_cents: s.part_de_gain.cents(),
            impot_revenu_cents: s.impot_revenu.cents(),
            prelevements_sociaux_cents: s.prelevements_sociaux.cents(),
            net_cents: s.net.cents(),
            taux_ir_micro: s.taux_ir.micro(),
            taux_ps_micro: s.taux_ps.micro(),
            cinq_ans: s.cinq_ans,
            date_cinq_ans: s.date_cinq_ans.to_string(),
            cloture: s.cloture,
            approximatif: s.approximatif,
        }
    }
}

fn date(s: &str, quoi: &str) -> Resultat<Date> {
    s.trim().parse().map_err(|_| format!("Date {quoi} invalide (attendue : AAAA-MM-JJ)."))
}

#[tauri::command]
pub fn donnees_retrait_pea(etat: State<'_, Etat>, enveloppe: Option<String>) -> Resultat<DonneesPeaDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    let pf = crate::portefeuille::portefeuille(&etat, env)?;
    let db = etat.db();
    let (versements_cents, versements_source) = match crate::enveloppe::versements(&db, env)? {
        Some((v, s)) => (Some(v), Some(s.to_string())),
        // Faute de mieux : le montant investi (quantité × PRU des lignes), à corriger par l'utilisateur.
        None if pf.investi_cents > 0 => (Some(pf.investi_cents), Some("investi".to_string())),
        None => (None, None),
    };
    let ouverture = db.parametre(&format!("{}.ouverture", env.prefixe())).map_err(|e| e.to_string())?;
    Ok(DonneesPeaDto { valeur_cents: pf.valeur_cents, versements_cents, versements_source, ouverture })
}

/// Calcul pur, sans base : testable.
pub fn simuler(d: &DemandeRetrait) -> Resultat<SimulationDto> {
    let ouverture = date(&d.ouverture, "d'ouverture")?;
    let jour = date(&d.date, "du retrait")?;
    retrait_pea::simuler(
        Money::from_cents(d.valeur_cents),
        Money::from_cents(d.versements_cents),
        Money::from_cents(d.montant_cents),
        ouverture,
        jour,
    )
    .map(SimulationDto::from)
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn simuler_retrait_pea(demande: DemandeRetrait) -> Resultat<SimulationDto> {
    simuler(&demande)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demande(montant: i64, ouverture: &str) -> DemandeRetrait {
        DemandeRetrait {
            montant_cents: montant,
            date: "2026-11-28".into(),
            valeur_cents: 2_000_000,
            versements_cents: 1_200_000,
            ouverture: ouverture.into(),
        }
    }

    #[test]
    fn simulation_et_erreurs() {
        let s = simuler(&demande(500_000, "2019-03-01")).unwrap();
        assert_eq!((s.prelevements_sociaux_cents, s.impot_revenu_cents, s.net_cents), (37_200, 0, 462_800));
        assert_eq!(s.date_cinq_ans, "2024-03-01");
        let s = simuler(&demande(500_000, "2023-01-10")).unwrap();
        assert!(s.cloture && !s.cinq_ans);
        assert_eq!(s.net_cents, 437_200);
        assert!(simuler(&demande(500_000, "bientôt")).unwrap_err().contains("ouverture"));
        assert!(simuler(&demande(3_000_000, "2019-03-01")).unwrap_err().contains("dépasser"));
    }
}
