//! Page Fiscalité, onglet PER (0.8, lot 4) : simulation d'un versement volontaire. Calcul pur, rien n'est
//! enregistré ni téléchargé.

use escarcell_core::impot::{dernier_bareme, Foyer, Impot};
use escarcell_core::per::{self, Demande};
use escarcell_core::Money;
use serde::{Deserialize, Serialize};

type Resultat<T> = Result<T, String>;

/// Plafond des montants saisis : 100 millions d'euros.
const MONTANT_MAX: i64 = 10_000_000_000;

#[derive(Deserialize, Debug, Clone)]
pub struct DemandePerDto {
    pub demi_parts: i64,
    pub couple: bool,
    pub parent_isole: bool,
    pub revenu_cents: i64,
    /// Plafond épargne retraite de l'avis d'impôt. À défaut, `revenus_pro_cents` donne un plafond indicatif.
    pub plafond_cents: Option<i64>,
    pub revenus_pro_cents: Option<i64>,
    pub versement_cents: i64,
    pub moins_de_70_ans: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ImpotDto {
    pub brut_cents: i64,
    pub decote_cents: i64,
    pub net_cents: i64,
    pub a_payer_cents: i64,
    /// Impôt net sous le seuil de mise en recouvrement : rien à payer.
    pub non_recouvre: bool,
    pub tranche_micro: i64,
}

impl From<&Impot> for ImpotDto {
    fn from(i: &Impot) -> Self {
        ImpotDto {
            brut_cents: i.brut.cents(),
            decote_cents: i.decote.cents(),
            net_cents: i.net.cents(),
            a_payer_cents: i.a_payer.cents(),
            non_recouvre: i.net.cents() > 0 && i.a_payer.cents() == 0,
            tranche_micro: i.tranche_marginale.micro(),
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct SimulationPerDto {
    pub plafond_cents: i64,
    /// Plafond calculé par €scarcell (sans les reports) au lieu de celui de l'avis d'impôt.
    pub plafond_indicatif: bool,
    pub deductible_cents: i64,
    pub non_deductible_cents: i64,
    pub avant: ImpotDto,
    pub apres: ImpotDto,
    pub economie_cents: i64,
    pub cout_net_cents: i64,
    pub reste_dans_la_tranche_cents: i64,
    /// Année des revenus du barème utilisé.
    pub bareme_revenus: i32,
    pub source_bareme: String,
    pub source_per: String,
    pub pfu_sortie_micro: i64,
}

pub fn simuler(d: &DemandePerDto) -> Resultat<SimulationPerDto> {
    for m in [Some(d.revenu_cents), d.plafond_cents, d.revenus_pro_cents, Some(d.versement_cents)].into_iter().flatten()
    {
        if !(0..=MONTANT_MAX).contains(&m) {
            return Err("Montants : de 0 à 100 millions d'euros.".into());
        }
    }
    let (plafond, indicatif) = match (d.plafond_cents, d.revenus_pro_cents) {
        (Some(p), _) => (Money::from_cents(p), false),
        (None, Some(r)) => (per::plafond_indicatif_2026(Money::from_cents(r)), true),
        (None, None) => {
            return Err(
                "Indiquez votre plafond épargne retraite (avis d'impôt), ou vos revenus professionnels de 2025.".into(),
            )
        }
    };
    let b = dernier_bareme();
    let s = per::simuler(
        b,
        Demande {
            foyer: Foyer { demi_parts: d.demi_parts, couple: d.couple, parent_isole: d.parent_isole },
            revenu: Money::from_cents(d.revenu_cents),
            plafond,
            versement: Money::from_cents(d.versement_cents),
            moins_de_70_ans: d.moins_de_70_ans,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(SimulationPerDto {
        plafond_cents: plafond.cents(),
        plafond_indicatif: indicatif,
        deductible_cents: s.deductible.cents(),
        non_deductible_cents: s.non_deductible.cents(),
        avant: ImpotDto::from(&s.avant),
        apres: ImpotDto::from(&s.apres),
        economie_cents: s.economie.cents(),
        cout_net_cents: s.cout_net.cents(),
        reste_dans_la_tranche_cents: s.reste_dans_la_tranche.cents(),
        bareme_revenus: b.revenus,
        source_bareme: b.source.into(),
        source_per: per::SOURCE.into(),
        pfu_sortie_micro: per::PFU_SORTIE.micro(),
    })
}

#[tauri::command]
pub fn simuler_per(demande: DemandePerDto) -> Resultat<SimulationPerDto> {
    simuler(&demande)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d() -> DemandePerDto {
        DemandePerDto {
            demi_parts: 2,
            couple: false,
            parent_isole: false,
            revenu_cents: 4_000_000,
            plafond_cents: Some(500_000),
            revenus_pro_cents: None,
            versement_cents: 300_000,
            moins_de_70_ans: true,
        }
    }

    #[test]
    fn simulation_et_controles() {
        let s = simuler(&d()).unwrap();
        assert_eq!((s.economie_cents, s.cout_net_cents, s.bareme_revenus), (90_000, 210_000, 2025));
        assert!(!s.plafond_indicatif);
        // Sans avis : plafond indicatif d'après les revenus professionnels (10 %, au moins 4 710 €).
        let mut x = d();
        x.plafond_cents = None;
        x.revenus_pro_cents = Some(4_000_000);
        let s = simuler(&x).unwrap();
        assert_eq!((s.plafond_cents, s.plafond_indicatif), (471_000, true));
        x.revenus_pro_cents = None;
        assert!(simuler(&x).is_err());
        let mut x = d();
        x.versement_cents = -1;
        assert!(simuler(&x).is_err());
        x = d();
        x.demi_parts = 1;
        assert!(simuler(&x).unwrap_err().contains("parts"));
    }
}
