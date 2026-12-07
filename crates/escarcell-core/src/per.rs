//! Simulation d'un versement volontaire sur un plan d'épargne retraite (0.8, lot 4). Des faits : part déductible,
//! impôt avant et après, tranche, limite de la tranche. Jamais de conseil.
//!
//! Sources : service-public.gouv.fr, fiche F34982 « Plan d'épargne retraite » (vérifiée le 12/10/2026) ; barème et
//! calcul de l'impôt : module [`crate::impot`].
//!
//! Le plafond de déduction est celui de l'avis d'impôt (rubrique « plafond épargne retraite »), saisi par
//! l'utilisateur : il comprend les reports des années précédentes, que €scarcell ne connaît pas.

use crate::impot::{calculer, Bareme, ErreurFoyer, Foyer, Impot};
use crate::{Money, Rate};

/// Plafond de déduction des versements de 2026, à titre indicatif (F34982) : 10 % des revenus professionnels nets de
/// 2025, entre 4 710 € et 37 680 €. Sans les reports : le plafond de l'avis d'impôt fait foi.
pub const PLANCHER_2026: Money = Money::from_euros(4_710);
pub const PLAFOND_MAX_2026: Money = Money::from_euros(37_680);
/// Âge à partir duquel un versement n'est plus déductible (versements depuis le 01/01/2026).
pub const AGE_LIMITE: u32 = 70;
/// Prélèvement forfaitaire sur les gains à la sortie en capital (12,8 % + 18,6 %), depuis le 01/01/2026.
pub const PFU_SORTIE: Rate = Rate::from_micro(314_000);
pub const SOURCE: &str = "service-public.gouv.fr, fiche F34982 (vérifiée le 12/10/2026)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demande {
    pub foyer: Foyer,
    /// Revenu net imposable du foyer avant le versement.
    pub revenu: Money,
    /// Plafond épargne retraite disponible du déclarant qui verse (avis d'impôt).
    pub plafond: Money,
    pub versement: Money,
    /// Versement fait avant 70 ans.
    pub moins_de_70_ans: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Simulation {
    pub deductible: Money,
    /// Part du versement non déductible (au-delà du plafond, ou après 70 ans).
    pub non_deductible: Money,
    pub avant: Impot,
    pub apres: Impot,
    /// Impôt à payer en moins.
    pub economie: Money,
    /// Versement moins l'impôt évité.
    pub cout_net: Money,
    /// Montant déductible au-delà duquel le quotient quitte la tranche actuelle : chaque euro jusqu'à cette limite est
    /// déduit au taux de la tranche (hors effets du plafonnement et de la décote).
    pub reste_dans_la_tranche: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurPer {
    Foyer(ErreurFoyer),
    /// Montant négatif.
    Montant,
}

impl std::fmt::Display for ErreurPer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErreurPer::Foyer(e) => e.fmt(f),
            ErreurPer::Montant => f.write_str("Revenu, plafond et versement : montants positifs ou nuls."),
        }
    }
}

pub fn simuler(b: &Bareme, d: Demande) -> Result<Simulation, ErreurPer> {
    if d.revenu.is_negative() || d.plafond.is_negative() || d.versement.is_negative() {
        return Err(ErreurPer::Montant);
    }
    let deductible = if d.moins_de_70_ans { d.versement.cents().min(d.plafond.cents()) } else { 0 };
    // Le revenu imposable ne descend pas sous zéro.
    let deductible = deductible.min(d.revenu.cents());
    let avant = calculer(b, d.foyer, d.revenu).map_err(ErreurPer::Foyer)?;
    let apres = calculer(b, d.foyer, Money::from_cents(d.revenu.cents() - deductible)).map_err(ErreurPer::Foyer)?;
    let economie = avant.a_payer.cents() - apres.a_payer.cents();
    Ok(Simulation {
        deductible: Money::from_cents(deductible),
        non_deductible: Money::from_cents(d.versement.cents() - deductible),
        avant,
        apres,
        economie: Money::from_cents(economie),
        cout_net: Money::from_cents(d.versement.cents() - economie),
        reste_dans_la_tranche: Money::from_cents((d.revenu.cents() - avant.borne_basse_tranche.cents()).max(0)),
    })
}

/// Plafond indicatif des versements de 2026 à partir des revenus professionnels nets de 2025 (sans les reports).
pub fn plafond_indicatif_2026(revenus_pro_2025: Money) -> Money {
    let dix_pourcent = revenus_pro_2025.cents().max(0) / 10;
    Money::from_cents(dix_pourcent.clamp(PLANCHER_2026.cents(), PLAFOND_MAX_2026.cents()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::impot::BAREME_2025;

    fn e(x: i64) -> Money {
        Money::from_euros(x)
    }

    fn demande(revenu: i64, versement: i64, plafond: i64) -> Demande {
        Demande {
            foyer: Foyer { demi_parts: 2, couple: false, parent_isole: false },
            revenu: e(revenu),
            plafond: e(plafond),
            versement: e(versement),
            moins_de_70_ans: true,
        }
    }

    #[test]
    fn versement_dans_la_tranche_a_30() {
        // Seul, 40 000 € : quotient dans la tranche à 30 % (borne 29 579 €). 3 000 € déduits : 900 € d'impôt en moins.
        let s = simuler(&BAREME_2025, demande(40_000, 3_000, 5_000)).unwrap();
        assert_eq!(s.deductible, e(3_000));
        assert_eq!(s.economie, e(900));
        assert_eq!(s.cout_net, e(2_100));
        assert_eq!(s.avant.tranche_marginale, Rate::from_micro(300_000));
        assert_eq!(s.reste_dans_la_tranche, e(10_421));
    }

    #[test]
    fn plafond_age_et_changement_de_tranche() {
        // Au-delà du plafond : seule la part sous le plafond est déduite.
        let s = simuler(&BAREME_2025, demande(40_000, 8_000, 4_710)).unwrap();
        assert_eq!((s.deductible, s.non_deductible), (e(4_710), e(3_290)));
        // Après 70 ans : rien de déductible, aucune économie.
        let mut d = demande(40_000, 3_000, 5_000);
        d.moins_de_70_ans = false;
        let s = simuler(&BAREME_2025, d).unwrap();
        assert_eq!((s.deductible, s.economie, s.cout_net), (Money::ZERO, Money::ZERO, e(3_000)));
        // 30 000 € : 421 € dans la tranche à 30 %, le reste à 11 % : 126,30 + 173,69 = 299,99 € par le seul barème.
        // Mais à 28 000 €, l'impôt brut (1 804 €) passe sous le seuil de la décote (80,69 €) : 380,68 € en moins en
        // tout. D'où le calcul complet, jamais « versement × tranche ».
        let s = simuler(&BAREME_2025, demande(30_000, 2_000, 5_000)).unwrap();
        assert_eq!(s.avant.brut.cents() - s.apres.brut.cents(), 29_999);
        assert_eq!(s.apres.decote.cents(), 8_069);
        assert_eq!(s.economie.cents(), 38_068);
        assert_eq!(s.apres.tranche_marginale, Rate::from_micro(110_000));
    }

    #[test]
    fn proprietes() {
        // L'économie ne dépasse jamais 45 % du déductible, ne baisse pas quand le versement augmente, et est nulle sans
        // versement.
        for revenu in [0, 9_000, 17_418, 25_000, 40_000, 95_000, 250_000] {
            let mut avant = 0;
            for v in [0, 500, 1_000, 4_710, 10_000, 37_680] {
                let s = simuler(&BAREME_2025, demande(revenu, v, 37_680)).unwrap();
                assert!(s.economie.cents() * 100 <= s.deductible.cents() * 45 + 100, "{revenu} {v}");
                assert!(s.economie.cents() >= avant, "{revenu} {v}");
                assert!(s.economie.cents() >= 0);
                avant = s.economie.cents();
            }
            assert_eq!(simuler(&BAREME_2025, demande(revenu, 0, 37_680)).unwrap().economie, Money::ZERO);
        }
        assert!(simuler(&BAREME_2025, demande(40_000, -1, 5_000)).is_err());
    }

    #[test]
    fn plafond_indicatif() {
        assert_eq!(plafond_indicatif_2026(e(30_000)), e(4_710));
        assert_eq!(plafond_indicatif_2026(e(60_000)), e(6_000));
        assert_eq!(plafond_indicatif_2026(e(1_000_000)), e(37_680));
    }
}
