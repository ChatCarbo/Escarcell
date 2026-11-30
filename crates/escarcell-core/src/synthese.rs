//! Synthèse « Mon épargne » du tableau de bord : uniquement des faits vérifiables, chacun avec le critère qui
//! le produit. Aucun jugement de valeur, aucun conseil.

use crate::{Money, Rate};

/// Proportion `partie / total` en millionièmes (1 000 000 = 100 %), 0 si le total est nul.
pub fn proportion(partie: Money, total: Money) -> Rate {
    if total.cents() <= 0 {
        return Rate::ZERO;
    }
    Rate::from_micro(crate::div_round(partie.cents() as i128 * 1_000_000, total.cents() as i128))
}

// ---------- Épargne de précaution ----------

/// Méthode de calcul de l'objectif d'épargne de précaution (aucune n'est imposée).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Methode {
    /// Montant fixe en euros.
    Montant,
    /// Revenu net mensuel × N mois.
    MoisDeRevenu,
    /// Dépenses mensuelles × N mois.
    MoisDeDepenses,
}

impl Methode {
    pub fn code(self) -> &'static str {
        match self {
            Methode::Montant => "montant",
            Methode::MoisDeRevenu => "revenu",
            Methode::MoisDeDepenses => "depenses",
        }
    }

    pub fn depuis_code(c: &str) -> Option<Methode> {
        Some(match c {
            "montant" => Methode::Montant,
            "revenu" => Methode::MoisDeRevenu,
            "depenses" => Methode::MoisDeDepenses,
            _ => return None,
        })
    }
}

/// Nombre de mois admis pour les méthodes « mois de revenu » et « mois de dépenses ».
pub const MOIS: std::ops::RangeInclusive<u8> = 1..=12;

/// Objectif en euros : le montant saisi, ou le montant mensuel × le nombre de mois.
pub fn objectif(methode: Methode, montant: Money, mois: u8) -> Money {
    match methode {
        Methode::Montant => montant,
        _ => Money::from_cents(montant.cents().saturating_mul(mois.clamp(*MOIS.start(), *MOIS.end()) as i64)),
    }
}

// ---------- Livrets ----------

/// Livret détenu, à une date donnée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EtatLivret {
    pub nom: String,
    pub solde: Money,
    pub plafond: Money,
    pub taux: Rate,
}

/// Déplacement qui mettrait de l'argent d'un livret vers un livret détenu mieux rémunéré et pas plein.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deplacement {
    /// Indices dans la liste fournie.
    pub de: usize,
    pub vers: usize,
    pub montant: Money,
}

/// Montants qui sont sur un livret moins rémunéré alors qu'un livret détenu mieux rémunéré a de la place.
/// Liste vide : « répartition par taux respectée ». On remplit d'abord le livret le mieux rémunéré, avec
/// l'argent du livret le moins rémunéré ; à taux égaux, rien ne bouge.
pub fn deplacements(livrets: &[EtatLivret]) -> Vec<Deplacement> {
    let mut soldes: Vec<i64> = livrets.iter().map(|l| l.solde.cents().max(0)).collect();
    let mut cibles: Vec<usize> = (0..livrets.len()).collect();
    cibles.sort_by_key(|&i| (std::cmp::Reverse(livrets[i].taux.micro()), i));
    let mut res = Vec::new();
    for &v in &cibles {
        let mut place = (livrets[v].plafond.cents() - soldes[v]).max(0);
        let mut sources: Vec<usize> =
            (0..livrets.len()).filter(|&s| livrets[s].taux.micro() < livrets[v].taux.micro()).collect();
        // Comme pour un retrait : d'abord le moins rémunéré, à taux égaux le plus petit plafond.
        sources.sort_by_key(|&s| (livrets[s].taux.micro(), livrets[s].plafond.cents(), s));
        for s in sources {
            if place == 0 {
                break;
            }
            let m = place.min(soldes[s]);
            if m > 0 {
                soldes[s] -= m;
                soldes[v] += m;
                place -= m;
                res.push(Deplacement { de: s, vers: v, montant: Money::from_cents(m) });
            }
        }
    }
    res
}

// ---------- Diversification du PEA ----------

/// Mots qui, dans le nom d'un ETF, désignent un indice large (multi-régions ou multi-secteurs, plusieurs
/// centaines de sociétés). Comparaison sans casse ni accents.
pub const MOTS_ETF_LARGE: &[&str] = &[
    "msci world",
    "world",
    "monde",
    "acwi",
    "all-world",
    "all world",
    "all country",
    "ftse developed",
    "msci europe",
    "stoxx europe 600",
    "stoxx 600",
    "msci emu",
    "s&p 500",
    "s&p500",
    "sp 500",
    "sp500",
    "msci usa",
    "msci emerging",
    "emerging markets",
    "marches emergents",
    "total market",
];

fn sans_accents(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Vrai si le nom d'un ETF désigne un indice large (liste [`MOTS_ETF_LARGE`]).
pub fn etf_large_d_apres_le_nom(nom: &str) -> bool {
    let n = sans_accents(nom);
    MOTS_ETF_LARGE.iter().any(|m| n.contains(m))
}

/// Ligne du PEA vue par la règle de diversification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LigneDiversification {
    pub valeur: Money,
    pub etf: bool,
    pub etf_large: bool,
    /// Secteur d'une action (`None` : inconnu).
    pub secteur: Option<String>,
}

/// Seuils de la règle (modifiables).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seuils {
    /// Part minimale de la valeur en ETF larges (première condition).
    pub part_etf_large: Rate,
    /// Seconde condition : au moins ce nombre d'actions…
    pub actions_min: u32,
    /// … sur au moins ce nombre de secteurs…
    pub secteurs_min: u32,
    /// … et aucune ligne au-dessus de ce poids.
    pub poids_max: Rate,
}

impl Default for Seuils {
    fn default() -> Self {
        Seuils {
            part_etf_large: Rate::from_micro(500_000),
            actions_min: 10,
            secteurs_min: 5,
            poids_max: Rate::from_micro(200_000),
        }
    }
}

/// Faits sur lesquels repose le statut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diversification {
    pub diversifie: bool,
    /// Condition remplie : 1 (ETF larges), 2 (actions, secteurs, poids), ou `None`.
    pub condition: Option<u8>,
    pub lignes: usize,
    pub actions: usize,
    pub etf: usize,
    /// Secteurs connus des actions.
    pub secteurs: usize,
    /// Nombre d'actions dont le secteur est inconnu.
    pub secteurs_inconnus: usize,
    /// Poids de la plus grosse ligne dans la valeur du PEA.
    pub poids_max: Rate,
    pub part_etf: Rate,
    pub part_etf_large: Rate,
}

/// Applique la règle : diversifié si au moins `part_etf_large` de la valeur est en ETF larges, ou si le PEA
/// compte au moins `actions_min` actions réparties sur au moins `secteurs_min` secteurs, sans ligne au-dessus
/// de `poids_max`. `None` pour un PEA vide.
pub fn diversification(lignes: &[LigneDiversification], seuils: Seuils) -> Option<Diversification> {
    let lignes: Vec<&LigneDiversification> = lignes.iter().filter(|l| l.valeur.cents() > 0).collect();
    let total = Money::from_cents(lignes.iter().map(|l| l.valeur.cents()).sum());
    if total.cents() <= 0 {
        return None;
    }
    let somme = |f: &dyn Fn(&LigneDiversification) -> bool| {
        Money::from_cents(lignes.iter().filter(|l| f(l)).map(|l| l.valeur.cents()).sum())
    };
    let actions: Vec<&&LigneDiversification> = lignes.iter().filter(|l| !l.etf).collect();
    let mut secteurs: Vec<String> =
        actions.iter().filter_map(|l| l.secteur.as_ref().map(|s| sans_accents(s.trim()))).collect();
    secteurs.sort();
    secteurs.dedup();
    let poids_max = proportion(Money::from_cents(lignes.iter().map(|l| l.valeur.cents()).max().unwrap_or(0)), total);
    let part_etf_large = proportion(somme(&|l| l.etf && l.etf_large), total);
    let c1 = part_etf_large.micro() >= seuils.part_etf_large.micro();
    let c2 = actions.len() as u32 >= seuils.actions_min
        && secteurs.len() as u32 >= seuils.secteurs_min
        && poids_max.micro() <= seuils.poids_max.micro();
    Some(Diversification {
        diversifie: c1 || c2,
        condition: if c1 {
            Some(1)
        } else if c2 {
            Some(2)
        } else {
            None
        },
        lignes: lignes.len(),
        actions: actions.len(),
        etf: lignes.len() - actions.len(),
        secteurs: secteurs.len(),
        secteurs_inconnus: actions.iter().filter(|l| l.secteur.is_none()).count(),
        poids_max,
        part_etf: proportion(somme(&|l| l.etf), total),
        part_etf_large,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(euros: i64) -> Money {
        Money::from_euros(euros)
    }

    #[test]
    fn objectifs() {
        assert_eq!(objectif(Methode::Montant, e(7_500), 3), e(7_500));
        assert_eq!(objectif(Methode::MoisDeRevenu, e(2_500), 3), e(7_500));
        assert_eq!(objectif(Methode::MoisDeDepenses, e(1_800), 6), e(10_800));
        assert_eq!(objectif(Methode::MoisDeDepenses, e(1_000), 40), e(12_000), "12 mois au plus");
        assert_eq!(Methode::depuis_code("revenu"), Some(Methode::MoisDeRevenu));
        assert_eq!(proportion(e(6_150), e(7_500)), Rate::from_micro(820_000));
        assert_eq!(proportion(e(1), Money::ZERO), Rate::ZERO);
    }

    fn livret(nom: &str, solde: i64, plafond: i64, taux_micro: i64) -> EtatLivret {
        EtatLivret { nom: nom.into(), solde: e(solde), plafond: e(plafond), taux: Rate::from_micro(taux_micro) }
    }

    #[test]
    fn repartition_des_livrets() {
        // LEP 2,5 % pas plein, Livret A et LDDS à 1,7 % : on remplit le LEP avec le LDDS (même taux que le
        // Livret A, plus petit plafond), puis le Livret A si besoin.
        let l = [
            livret("Livret A", 2_000, 22_950, 17_000),
            livret("LDDS", 3_000, 12_000, 17_000),
            livret("LEP", 6_000, 10_000, 25_000),
        ];
        assert_eq!(
            deplacements(&l),
            vec![Deplacement { de: 1, vers: 2, montant: e(3_000) }, Deplacement { de: 0, vers: 2, montant: e(1_000) }]
        );
        // Taux égaux : rien ne bouge.
        assert!(deplacements(&l[..2]).is_empty());
        // Le mieux rémunéré est plein : rien ne bouge.
        let l = [livret("Livret A", 5_000, 22_950, 17_000), livret("LEP", 10_000, 10_000, 25_000)];
        assert!(deplacements(&l).is_empty());
        // Au-dessus du plafond (intérêts capitalisés) : pas de place.
        let l = [livret("Livret A", 5_000, 22_950, 17_000), livret("LEP", 10_200, 10_000, 25_000)];
        assert!(deplacements(&l).is_empty());
    }

    #[test]
    fn etf_larges() {
        assert!(etf_large_d_apres_le_nom("Amundi PEA Monde (MSCI World) UCITS ETF"));
        assert!(etf_large_d_apres_le_nom("BNP Paribas Easy S&P 500 UCITS ETF"));
        assert!(etf_large_d_apres_le_nom("Amundi PEA Marchés Émergents ESG"));
        assert!(!etf_large_d_apres_le_nom("Amundi Euro Stoxx Banks"));
        assert!(!etf_large_d_apres_le_nom("Lyxor CAC 40"));
    }

    fn ligne(valeur: i64, etf: bool, large: bool, secteur: Option<&str>) -> LigneDiversification {
        LigneDiversification { valeur: e(valeur), etf, etf_large: large, secteur: secteur.map(String::from) }
    }

    #[test]
    fn regle_de_diversification() {
        let s = Seuils::default();
        // Exemple réel : 52 % en ETF Monde → diversifié par la première condition.
        let pea = [
            ligne(2_094, false, false, Some("Matériaux")),
            ligne(9_876, true, true, None),
            ligne(3_014, false, false, Some("Industrie")),
            ligne(3_918, false, false, Some("Énergie")),
        ];
        let d = diversification(&pea, s).unwrap();
        assert!(d.diversifie);
        assert_eq!(d.condition, Some(1));
        assert_eq!((d.lignes, d.actions, d.etf, d.secteurs), (4, 3, 1, 3));
        assert_eq!(d.part_etf_large, Rate::from_micro(522_484));

        // Une seule action : concentré, 100 % sur une ligne.
        let d = diversification(&[ligne(1_000, false, false, Some("Énergie"))], s).unwrap();
        assert!(!d.diversifie);
        assert_eq!((d.actions, d.secteurs, d.poids_max), (1, 1, Rate::from_micro(1_000_000)));

        // 10 actions sur 5 secteurs, 10 % chacune : diversifié par la seconde condition.
        let secteurs = ["A", "B", "C", "D", "E"];
        let dix: Vec<_> = (0..10).map(|i| ligne(100, false, false, Some(secteurs[i % 5]))).collect();
        assert_eq!(diversification(&dix, s).unwrap().condition, Some(2));
        // … mais une ligne à plus de 20 % : concentré.
        let mut lourde = dix.clone();
        lourde[0].valeur = e(400);
        assert!(!diversification(&lourde, s).unwrap().diversifie);
        // … ou un secteur inconnu de trop : 4 secteurs connus seulement.
        let mut inconnus = dix.clone();
        inconnus[4].secteur = None;
        inconnus[9].secteur = None;
        let d = diversification(&inconnus, s).unwrap();
        assert!(!d.diversifie);
        assert_eq!((d.secteurs, d.secteurs_inconnus), (4, 2));
        // Secteurs comparés sans casse ni accents.
        let d = diversification(&[ligne(1, false, false, Some("Énergie")), ligne(1, false, false, Some("energie"))], s)
            .unwrap();
        assert_eq!(d.secteurs, 1);

        assert!(diversification(&[], s).is_none());
    }
}
