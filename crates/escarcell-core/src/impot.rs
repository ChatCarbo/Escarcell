//! Impôt sur le revenu au barème progressif (0.8, lot 4) : barème, quotient familial et son plafonnement, décote,
//! seuil de mise en recouvrement. Calcul exact en centimes, sans virgule flottante.
//!
//! Sources : service-public.gouv.fr, fiche F1419 (barème, vérifiée le 12/11/2026) et actualité A14660 « Calcul de
//! l'impôt » (exemples chiffrés, vérifiée le 15/04/2026) ; economie.gouv.fr et BOFiP BOI-IR-LIQ-20-20-30 (décote) ;
//! loi n° 2026-103 du 19/02/2026 de finances pour 2026, art. 4.
//!
//! Hors périmètre : réductions et crédits d'impôt, contribution sur les hauts revenus, revenus exceptionnels ou au
//! quotient, demi-parts spéciales (invalidité, ancien combattant, veuf), résidence alternée (quarts de part).

use crate::{Money, Rate};

const UN: i128 = 1_000_000;

/// Barème d'une année de revenus, par part : (borne basse en euros, taux), dans l'ordre croissant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bareme {
    /// Année des revenus imposés.
    pub revenus: i32,
    pub tranches: [(i64, Rate); 5],
    /// Plafonnement de l'avantage d'une demi-part au-delà de la situation de base.
    pub plafond_demi_part: Money,
    /// Plafonnement de la part du premier enfant d'un parent isolé (deux demi-parts).
    pub plafond_parent_isole: Money,
    /// Décote : forfait d'une imposition individuelle, d'une imposition commune, et taux.
    pub decote_seul: Money,
    pub decote_couple: Money,
    pub decote_taux: Rate,
    /// Impôt non mis en recouvrement en dessous de ce montant (après décote).
    pub seuil_recouvrement: Money,
    pub source: &'static str,
}

/// Barème des revenus 2025 (impôt payé en 2026). C'est le dernier publié : celui des revenus 2026 sera fixé par la loi
/// de finances pour 2027.
pub const BAREME_2025: Bareme = Bareme {
    revenus: 2025,
    tranches: [
        (0, Rate::from_micro(0)),
        (11_600, Rate::from_micro(110_000)),
        (29_579, Rate::from_micro(300_000)),
        (84_577, Rate::from_micro(410_000)),
        (181_917, Rate::from_micro(450_000)),
    ],
    plafond_demi_part: Money::from_euros(1_807),
    plafond_parent_isole: Money::from_euros(4_262),
    decote_seul: Money::from_euros(897),
    decote_couple: Money::from_euros(1_483),
    decote_taux: Rate::from_micro(452_500),
    seuil_recouvrement: Money::from_euros(61),
    source: "service-public.gouv.fr F1419 et A14660 ; loi de finances pour 2026, art. 4 ; BOFiP BOI-IR-LIQ-20-20-30",
};

/// Dernier barème publié.
pub fn dernier_bareme() -> &'static Bareme {
    &BAREME_2025
}

/// Foyer fiscal : nombre de parts en demi-parts (2 = 1 part), situation de base (personne seule ou couple soumis à
/// imposition commune), parent isolé (case T).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Foyer {
    pub demi_parts: i64,
    pub couple: bool,
    pub parent_isole: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurFoyer {
    /// Moins de parts que la situation de base, ou plus de 20 parts.
    Parts,
    /// Parent isolé en couple, ou sans enfant (moins de 2 parts).
    ParentIsole,
    RevenuNegatif,
}

impl std::fmt::Display for ErreurFoyer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErreurFoyer::Parts => {
                "Nombre de parts : au moins 1 (personne seule) ou 2 (couple), par demi-part, 20 au plus."
            }
            ErreurFoyer::ParentIsole => {
                "Parent isolé : seulement pour une personne seule avec au moins un enfant (2 parts)."
            }
            ErreurFoyer::RevenuNegatif => "Le revenu imposable ne peut pas être négatif.",
        })
    }
}

impl Foyer {
    fn base(&self) -> i64 {
        if self.couple {
            4
        } else {
            2
        }
    }

    pub fn verifier(&self) -> Result<(), ErreurFoyer> {
        if self.demi_parts < self.base() || self.demi_parts > 40 {
            return Err(ErreurFoyer::Parts);
        }
        if self.parent_isole && (self.couple || self.demi_parts < 4) {
            return Err(ErreurFoyer::ParentIsole);
        }
        Ok(())
    }
}

/// Résultat du calcul, en centimes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Impot {
    /// Impôt par le barème avec toutes les parts, avant plafonnement.
    pub avant_plafonnement: Money,
    /// Impôt brut après plafonnement du quotient familial.
    pub brut: Money,
    pub decote: Money,
    /// Impôt après décote.
    pub net: Money,
    /// Impôt à payer : nul sous le seuil de mise en recouvrement.
    pub a_payer: Money,
    /// Taux de la tranche où se trouve le quotient (revenu / parts).
    pub tranche_marginale: Rate,
    /// Borne basse de cette tranche, pour le foyer (borne par part × parts), en centimes.
    pub borne_basse_tranche: Money,
}

/// Impôt du barème pour `demi_parts`, en centimes, tronqué au centime comme les exemples de service-public :
/// Σ taux × max(0, min(R, haut × parts) − bas × parts).
fn bareme_parts(b: &Bareme, revenu_cents: i64, demi_parts: i64) -> i64 {
    let r = revenu_cents as i128;
    let mut total: i128 = 0; // centimes × millionièmes
    for (i, (bas, taux)) in b.tranches.iter().enumerate() {
        let bas_foyer = *bas as i128 * 100 * demi_parts as i128 / 2;
        let haut_foyer = b.tranches.get(i + 1).map(|(h, _)| *h as i128 * 100 * demi_parts as i128 / 2);
        let haut = haut_foyer.map_or(r, |h| r.min(h));
        if haut > bas_foyer {
            total += (haut - bas_foyer) * taux.micro() as i128;
        }
    }
    (total / UN) as i64
}

/// Impôt d'un foyer sur `revenu` (revenu net imposable).
pub fn calculer(b: &Bareme, foyer: Foyer, revenu: Money) -> Result<Impot, ErreurFoyer> {
    foyer.verifier()?;
    if revenu.is_negative() {
        return Err(ErreurFoyer::RevenuNegatif);
    }
    let r = revenu.cents();
    let avec = bareme_parts(b, r, foyer.demi_parts);
    // Plafonnement : l'avantage des demi-parts au-delà de la base est limité.
    let base = foyer.base();
    let sup = foyer.demi_parts - base;
    let plafond = if foyer.parent_isole {
        b.plafond_parent_isole.cents() + (sup - 2) * b.plafond_demi_part.cents()
    } else {
        sup * b.plafond_demi_part.cents()
    };
    let brut = avec.max(bareme_parts(b, r, base) - plafond);
    let forfait = if foyer.couple { b.decote_couple } else { b.decote_seul };
    let decote = (forfait.cents() - crate::div_round(brut as i128 * b.decote_taux.micro() as i128, UN)).clamp(0, brut);
    let net = brut - decote;
    let a_payer = if net < b.seuil_recouvrement.cents() { 0 } else { net };
    // Tranche du quotient (revenu par part) : la dernière dont la borne basse est dépassée.
    let quotient2 = r as i128 * 2; // revenu × 2, à comparer à borne × demi-parts × 100
    let i =
        b.tranches.iter().rposition(|(bas, _)| quotient2 > *bas as i128 * 100 * foyer.demi_parts as i128).unwrap_or(0);
    Ok(Impot {
        avant_plafonnement: Money::from_cents(avec),
        brut: Money::from_cents(brut),
        decote: Money::from_cents(decote),
        net: Money::from_cents(net),
        a_payer: Money::from_cents(a_payer),
        tranche_marginale: b.tranches[i].1,
        borne_basse_tranche: Money::from_cents((b.tranches[i].0 as i128 * 100 * foyer.demi_parts as i128 / 2) as i64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foyer(parts_x2: i64, couple: bool, parent_isole: bool) -> Foyer {
        Foyer { demi_parts: parts_x2, couple, parent_isole }
    }

    fn brut(f: Foyer, euros: i64) -> i64 {
        calculer(&BAREME_2025, f, Money::from_euros(euros)).unwrap().brut.cents()
    }

    /// Les neuf exemples de service-public.gouv.fr (A14660, revenus 2025), au centime.
    #[test]
    fn exemples_de_service_public() {
        assert_eq!(brut(foyer(2, false, false), 30_000), 210_399);
        assert_eq!(brut(foyer(4, true, false), 60_000), 420_798);
        assert_eq!(brut(foyer(4, true, false), 90_000), 1_320_798);
        assert_eq!(brut(foyer(5, true, false), 60_000), 341_000);
        // Plafonnement : 9 759,97 € avec 2,5 parts, mais l'avantage est limité à 1 807 € → 11 400,98 €.
        let i = calculer(&BAREME_2025, foyer(5, true, false), Money::from_euros(90_000)).unwrap();
        assert_eq!((i.avant_plafonnement.cents(), i.brut.cents()), (975_997, 1_140_098));
        assert_eq!(brut(foyer(6, true, false), 60_000), 277_200);
        assert_eq!(brut(foyer(6, true, false), 90_000), 959_398);
        assert_eq!(brut(foyer(4, false, true), 30_000), 74_800);
        assert_eq!(brut(foyer(5, false, true), 30_000), 11_000);
        // Tranche marginale.
        let i = calculer(&BAREME_2025, foyer(2, false, false), Money::from_euros(30_000)).unwrap();
        assert_eq!(i.tranche_marginale, Rate::from_micro(300_000));
        assert_eq!(i.borne_basse_tranche, Money::from_euros(29_579));
        let i = calculer(&BAREME_2025, foyer(5, true, false), Money::from_euros(60_000)).unwrap();
        assert_eq!(i.tranche_marginale, Rate::from_micro(110_000));
    }

    /// Exemples de décote de service-public (impôt brut donné) et seuil de recouvrement.
    #[test]
    fn decote_et_recouvrement() {
        let d = |couple: bool, brut: i64| {
            let forfait = if couple { 148_300 } else { 89_700 };
            (forfait - crate::div_round(brut as i128 * 452_500, UN)).clamp(0, brut)
        };
        assert_eq!(d(false, 140_000), 26_350);
        assert_eq!(d(true, 280_000), 21_600);
        // Revenu de 17 000 € seul : brut 594,00 €, décote 897 − 268,79 = 628,21 > brut → impôt nul.
        let i = calculer(&BAREME_2025, foyer(2, false, false), Money::from_euros(17_000)).unwrap();
        assert_eq!((i.brut.cents(), i.net.cents(), i.a_payer.cents()), (59_400, 0, 0));
        // Au-dessus du seuil de décote : pas de décote.
        let i = calculer(&BAREME_2025, foyer(2, false, false), Money::from_euros(30_000)).unwrap();
        assert_eq!((i.decote.cents(), i.a_payer.cents()), (0, 210_399));
        // Impôt net sous 61 € : non recouvré.
        let i = calculer(&BAREME_2025, foyer(2, false, false), Money::from_euros(17_418)).unwrap();
        assert!(i.net.cents() > 0 && i.net.cents() < 6_100, "{:?}", i);
        assert_eq!(i.a_payer, Money::ZERO);
    }

    #[test]
    fn bornes_et_controles() {
        // Exactement à la borne de 11 600 € : rien ; un euro de plus : 0,11 €.
        assert_eq!(brut(foyer(2, false, false), 11_600), 0);
        assert_eq!(brut(foyer(2, false, false), 11_601), 11);
        assert_eq!(brut(foyer(2, false, false), 0), 0);
        assert_eq!(foyer(1, false, false).verifier(), Err(ErreurFoyer::Parts));
        assert_eq!(foyer(3, true, false).verifier(), Err(ErreurFoyer::Parts));
        assert_eq!(foyer(4, true, true).verifier(), Err(ErreurFoyer::ParentIsole));
        assert_eq!(foyer(3, false, true).verifier(), Err(ErreurFoyer::ParentIsole));
        assert!(calculer(&BAREME_2025, foyer(2, false, false), Money::from_cents(-1)).is_err());
        // Croissant avec le revenu.
        let mut avant = 0;
        for e in (0..400_000).step_by(1_234) {
            let x = calculer(&BAREME_2025, foyer(5, true, false), Money::from_euros(e)).unwrap().net.cents();
            assert!(x >= avant, "{e}");
            avant = x;
        }
    }
}
