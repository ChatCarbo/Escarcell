//! Variation du jour des titres (0.7.5) : exacte ou rien.
//!
//! Pour chaque ligne, variation = valeur au dernier cours − valeur à la clôture de la séance précédente, ces deux
//! cours venant de la même réponse de la source (jamais deux cours pris à des moments différents). Une ligne est
//! écartée du total, avec sa raison, si son cours est saisi à la main, si la clôture précédente est inconnue, ou si
//! son cours date d'avant la dernière séance connue. Le total n'est jamais estimé : sans ligne retenue, il est
//! indisponible.

use crate::{Date, Money, Price, Rate};

/// Une ligne de titres, telle que la base la connaît.
#[derive(Clone, Copy, Debug)]
pub struct Ligne {
    pub quantite_micro: i64,
    /// Dernier cours connu.
    pub cours: Option<Price>,
    /// Clôture de la séance précédente, lue avec ce cours.
    pub cloture_precedente: Option<Price>,
    /// Jour de cotation du dernier cours.
    pub seance: Option<Date>,
    /// Cours saisi à la main.
    pub saisi: bool,
}

/// Raison pour laquelle une ligne n'entre pas dans la variation du jour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exclusion {
    SansCours,
    CoursSaisi,
    SansCloturePrecedente,
    /// Cours antérieur à la dernière séance connue (titre suspendu, non trouvé ce jour-là).
    CoursAncien,
}

impl Exclusion {
    pub fn libelle(self) -> &'static str {
        match self {
            Exclusion::SansCours => "aucun cours",
            Exclusion::CoursSaisi => "cours saisi à la main",
            Exclusion::SansCloturePrecedente => "clôture précédente inconnue",
            Exclusion::CoursAncien => "cours d'une séance antérieure",
        }
    }
}

/// Variation d'une ligne retenue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VariationLigne {
    /// Valeur au dernier cours − valeur à la clôture précédente.
    pub variation: Money,
    /// Valeur à la clôture précédente.
    pub base: Money,
}

impl VariationLigne {
    /// Variation relative ; indisponible si la valeur de départ est nulle.
    pub fn taux(&self) -> Option<Rate> {
        taux(self.variation, self.base)
    }
}

/// Variation d'un ensemble de lignes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Synthese {
    /// Résultat de chaque ligne, dans l'ordre reçu.
    pub lignes: Vec<Result<VariationLigne, Exclusion>>,
    /// Somme des lignes retenues ; `None` si aucune ne l'est.
    pub variation: Option<Money>,
    /// Valeur des lignes retenues à la clôture précédente.
    pub base: Money,
    /// Séance retenue : la plus récente parmi les lignes dont la variation est calculable.
    pub seance: Option<Date>,
}

impl Synthese {
    pub fn retenues(&self) -> usize {
        self.lignes.iter().filter(|l| l.is_ok()).count()
    }

    pub fn taux(&self) -> Option<Rate> {
        taux(self.variation?, self.base)
    }
}

fn taux(variation: Money, base: Money) -> Option<Rate> {
    (base.cents() > 0)
        .then(|| Rate::from_micro(crate::div_round(variation.cents() as i128 * 1_000_000, base.cents() as i128)))
}

/// Variation d'une ligne, sans regarder la séance des autres.
fn calculable(l: &Ligne) -> Result<VariationLigne, Exclusion> {
    let cours = l.cours.filter(|c| c.micro() > 0).ok_or(Exclusion::SansCours)?;
    if l.saisi {
        return Err(Exclusion::CoursSaisi);
    }
    let avant = l.cloture_precedente.filter(|c| c.micro() > 0).ok_or(Exclusion::SansCloturePrecedente)?;
    if l.seance.is_none() {
        return Err(Exclusion::CoursAncien);
    }
    // Les deux valeurs passent par le même arrondi que la valorisation des lignes : la variation affichée est
    // exactement l'écart entre deux valeurs affichables.
    let valeur = cours.valeur(l.quantite_micro);
    let base = avant.valeur(l.quantite_micro);
    Ok(VariationLigne { variation: valeur - base, base })
}

/// Variation du jour d'un ensemble de lignes.
pub fn calculer(lignes: &[Ligne]) -> Synthese {
    let brutes: Vec<_> = lignes.iter().map(calculable).collect();
    let seance = lignes.iter().zip(&brutes).filter(|(_, r)| r.is_ok()).filter_map(|(l, _)| l.seance).max();
    let lignes: Vec<_> = lignes
        .iter()
        .zip(brutes)
        .map(|(l, r)| match r {
            Ok(_) if l.seance < seance => Err(Exclusion::CoursAncien),
            autre => autre,
        })
        .collect();
    let retenues: Vec<&VariationLigne> = lignes.iter().filter_map(|r| r.as_ref().ok()).collect();
    let variation = (!retenues.is_empty()).then(|| retenues.iter().map(|v| v.variation).sum());
    let base = retenues.iter().map(|v| v.base).sum();
    Synthese { lignes, variation, base, seance }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(j: u8) -> Option<Date> {
        Some(Date::new(2026, 12, j).unwrap())
    }

    fn ligne(q: i64, cours: i64, avant: i64, seance: Option<Date>) -> Ligne {
        Ligne {
            quantite_micro: q * 1_000_000,
            cours: Some(Price::from_micro(cours)),
            cloture_precedente: Some(Price::from_micro(avant)),
            seance,
            saisi: false,
        }
    }

    #[test]
    fn somme_exacte_des_lignes() {
        // 10 × (101,23 − 100,00) = 12,30 € ; 3 × (49,50 − 50,00) = −1,50 €.
        let s = calculer(&[ligne(10, 101_230_000, 100_000_000, d(4)), ligne(3, 49_500_000, 50_000_000, d(4))]);
        assert_eq!(s.variation, Some(Money::from_cents(1_080)));
        assert_eq!(s.base, Money::from_cents(115_000));
        assert_eq!(s.retenues(), 2);
        assert_eq!(s.seance, d(4));
        // 10,80 / 1 150,00 = 0,939 1 % (arrondi au millionième).
        assert_eq!(s.taux(), Some(Rate::from_micro(9_391)));
        assert_eq!(s.lignes[1].as_ref().unwrap().taux(), Some(Rate::from_micro(-10_000)));
    }

    #[test]
    fn meme_arrondi_que_la_valorisation() {
        // Quantité fractionnaire : variation = écart des deux valeurs arrondies, pas arrondi de l'écart.
        let l = Ligne { quantite_micro: 1_500_000, ..ligne(0, 10_003_000, 10_000_000, d(4)) };
        let v = calculer(&[l]).lignes[0].unwrap();
        let attendu = Price::from_micro(10_003_000).valeur(1_500_000) - Price::from_micro(10_000_000).valeur(1_500_000);
        assert_eq!(v.variation, attendu);
    }

    #[test]
    fn lignes_ecartees_avec_leur_raison() {
        let mut saisie = ligne(5, 20_000_000, 19_000_000, d(4));
        saisie.saisi = true;
        let mut sans_cloture = ligne(5, 20_000_000, 0, d(4));
        sans_cloture.cloture_precedente = None;
        let mut sans_cours = ligne(5, 0, 19_000_000, d(4));
        sans_cours.cours = None;
        let ancienne = ligne(5, 20_000_000, 19_000_000, d(2));
        let bonne = ligne(2, 11_000_000, 10_000_000, d(4));
        let s = calculer(&[saisie, sans_cloture, sans_cours, ancienne, bonne]);
        assert_eq!(s.lignes[0], Err(Exclusion::CoursSaisi));
        assert_eq!(s.lignes[1], Err(Exclusion::SansCloturePrecedente));
        assert_eq!(s.lignes[2], Err(Exclusion::SansCours));
        assert_eq!(s.lignes[3], Err(Exclusion::CoursAncien));
        assert_eq!(s.retenues(), 1);
        assert_eq!(s.variation, Some(Money::from_cents(200)));
    }

    #[test]
    fn un_cours_saisi_recent_ne_fixe_pas_la_seance() {
        // Le cours saisi aujourd'hui n'est pas une séance : la séance retenue reste celle de la source.
        let mut saisie = ligne(1, 20_000_000, 19_000_000, d(5));
        saisie.saisi = true;
        let s = calculer(&[saisie, ligne(1, 11_000_000, 10_000_000, d(4))]);
        assert_eq!(s.seance, d(4));
        assert_eq!(s.retenues(), 1);
    }

    #[test]
    fn indisponible_sans_ligne_retenue() {
        let s = calculer(&[]);
        assert_eq!((s.variation, s.taux(), s.seance), (None, None, None));
        let mut saisie = ligne(1, 20_000_000, 19_000_000, d(4));
        saisie.saisi = true;
        let s = calculer(&[saisie]);
        assert_eq!((s.variation, s.taux(), s.retenues()), (None, None, 0));
    }

    #[test]
    fn variation_nulle_reste_un_chiffre() {
        // Cours inchangé : 0,00 €, pas « indisponible ».
        let s = calculer(&[ligne(4, 10_000_000, 10_000_000, d(4))]);
        assert_eq!(s.variation, Some(Money::ZERO));
        assert_eq!(s.taux(), Some(Rate::ZERO));
    }
}
