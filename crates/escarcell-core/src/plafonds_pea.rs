//! Plafonds de versements du PEA et du PEA-PME.
//!
//! Assiette : **versements bruts cumulés** depuis l'ouverture de chaque plan, frais de versement compris. Les
//! retraits ne libèrent aucune capacité, et les plus ou moins-values ni les dividendes réinvestis ne comptent.
//! - PEA : 150 000 € au plus ;
//! - PEA + PEA-PME : 225 000 € au plus au total (le PEA-PME seul peut donc recevoir jusqu'à 225 000 €).

use crate::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Pea,
    PeaPme,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EtatPlafonds {
    pub verse_pea: Money,
    pub verse_pme: Money,
    /// Encore possible sur le PEA : min(150 000 − PEA, 225 000 − total), jamais négatif.
    pub reste_pea: Money,
    /// Encore possible sur le PEA-PME : 225 000 − total, jamais négatif.
    pub reste_pme: Money,
    /// Encore possible sur les deux plans ensemble (225 000 − total).
    pub reste_cumul: Money,
    /// Versements au-delà d'un plafond (données incohérentes à signaler).
    pub depasse: bool,
}

/// État des plafonds pour des versements bruts cumulés donnés.
pub fn etat_plafonds(verse_pea: Money, verse_pme: Money, plafond_pea: Money, plafond_cumul: Money) -> EtatPlafonds {
    let total = verse_pea.cents() + verse_pme.cents();
    let reste_cumul = (plafond_cumul.cents() - total).max(0);
    let reste_pea = (plafond_pea.cents() - verse_pea.cents()).max(0).min(reste_cumul);
    EtatPlafonds {
        verse_pea,
        verse_pme,
        reste_pea: Money::from_cents(reste_pea),
        reste_pme: Money::from_cents(reste_cumul),
        reste_cumul: Money::from_cents(reste_cumul),
        depasse: verse_pea > plafond_pea || total > plafond_cumul.cents(),
    }
}

/// Un versement de `montant` sur `plan` est-il possible ? Sinon, rend le montant encore possible.
pub fn verifier_versement(plan: Plan, montant: Money, etat: &EtatPlafonds) -> Result<(), Money> {
    let reste = match plan {
        Plan::Pea => etat.reste_pea,
        Plan::PeaPme => etat.reste_pme,
    };
    if montant <= reste {
        Ok(())
    } else {
        Err(reste)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::embarque;
    use crate::Date;

    fn e(euros: i64) -> Money {
        Money::from_euros(euros)
    }

    fn etat(pea: i64, pme: i64) -> EtatPlafonds {
        let p = embarque::plafonds_pea();
        let jour = Date::ymd(2026, 11, 30);
        etat_plafonds(e(pea), e(pme), *p.pea.at(jour).unwrap(), *p.cumul.at(jour).unwrap())
    }

    #[test]
    fn plafonds_officiels() {
        let p = embarque::plafonds_pea();
        assert_eq!(p.pea.at(Date::ymd(2026, 1, 1)), Some(&e(150_000)));
        assert_eq!(p.cumul.at(Date::ymd(2026, 1, 1)), Some(&e(225_000)));
        assert_eq!(p.cumul.at(Date::ymd(2019, 5, 23)), None, "avant la loi PACTE, pas de plafond commun");
    }

    #[test]
    fn plafond_atteint_exactement_puis_depasse_d_un_centime() {
        let s = etat(149_000, 0);
        assert_eq!(verifier_versement(Plan::Pea, e(1_000), &s), Ok(()));
        assert_eq!(verifier_versement(Plan::Pea, Money::from_cents(100_001), &s), Err(e(1_000)));
        let s = etat(150_000, 0);
        assert_eq!(verifier_versement(Plan::Pea, Money::from_cents(1), &s), Err(Money::ZERO));
        assert!(!s.depasse);
    }

    #[test]
    fn pea_plein_laisse_75_000_au_pea_pme() {
        let s = etat(150_000, 0);
        assert_eq!((s.reste_pea, s.reste_pme, s.reste_cumul), (Money::ZERO, e(75_000), e(75_000)));
        assert_eq!(verifier_versement(Plan::PeaPme, e(75_000), &s), Ok(()));
        assert_eq!(verifier_versement(Plan::PeaPme, Money::from_cents(7_500_001), &s), Err(e(75_000)));
    }

    #[test]
    fn pea_pme_plein_ne_laisse_rien_au_pea() {
        let s = etat(0, 225_000);
        assert_eq!((s.reste_pea, s.reste_pme), (Money::ZERO, Money::ZERO));
        // PEA-PME à 100 000 € : le PEA garde ses 125 000 € (et non 150 000 €).
        let s = etat(0, 100_000);
        assert_eq!((s.reste_pea, s.reste_pme), (e(125_000), e(125_000)));
    }

    /// Les retraits et les plus-values ne changent pas l'assiette : seuls les versements bruts comptent (les
    /// fonctions reçoivent des versements bruts, jamais un solde ni une valeur).
    #[test]
    fn assiette_versements_bruts() {
        // 100 000 € versés puis 30 000 € retirés : l'assiette reste 100 000 €.
        let s = etat(100_000, 0);
        assert_eq!(s.reste_pea, e(50_000));
        assert_eq!(verifier_versement(Plan::Pea, e(50_001), &s), Err(e(50_000)));
    }

    #[test]
    fn depassement_signale() {
        assert!(etat(150_001, 0).depasse);
        assert!(etat(100_000, 130_000).depasse);
        assert!(!etat(100_000, 125_000).depasse);
    }
}
