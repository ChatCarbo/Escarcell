//! Exposition des indices suivis par les ETF conseillés (0.8, lot 3).
//!
//! Un ETF du PEA qui suit un indice hors d'Europe est **synthétique** : il détient un panier d'actions européennes
//! et reçoit la performance de l'indice par un swap. Sa ventilation par pays et par secteur est donc celle de
//! **l'indice**, publiée par le fournisseur de l'indice, jamais l'inventaire du fonds.
//!
//! €scarcell ne livre **aucun pourcentage** (données sous licence, charte règle 6) : il prépare les cases (pays et
//! secteurs de l'indice), donne l'adresse de la page officielle, et l'utilisateur recopie les pourcentages.
//! L'application ne télécharge rien.

use crate::Rate;

const UN: i64 = 1_000_000;

/// Catégorie de la saisie guidée : code, nom français (celui de la répartition d'€scarcell), nom chez le fournisseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    pub code: &'static str,
    pub nom: &'static str,
    pub nom_source: &'static str,
}

/// Case « autres, non détaillés par la source » : compté « Non ventilé » (on ne sait pas où va cette part).
pub const AUTRES: &str = "autres";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indice {
    pub code: &'static str,
    pub nom: &'static str,
    pub fournisseur: &'static str,
    /// Page officielle de l'indice, ouverte par l'utilisateur dans son navigateur.
    pub page: &'static str,
    pub pays: &'static [Case],
    pub secteurs: &'static [Case],
    /// Écart au total de 100 % toléré, dû aux arrondis de la source (millionièmes).
    pub tolerance_micro: i64,
}

/// Un ETF conseillé, reconnu par son ISIN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EtfConseille {
    pub isin: &'static str,
    pub mnemonique: &'static str,
    pub nom: &'static str,
    pub indice: &'static str,
    pub remarque: &'static str,
}

const fn c(code: &'static str, nom: &'static str, nom_source: &'static str) -> Case {
    Case { code, nom, nom_source }
}

/// Secteurs GICS (classification de MSCI et S&P), avec les noms de secteur d'€scarcell.
const GICS: [Case; 11] = [
    c("it", "Technologie", "Information Technology"),
    c("fin", "Finance", "Financials"),
    c("sante", "Santé", "Health Care"),
    c("cons_disc", "Consommation cyclique", "Consumer Discretionary"),
    c("ind", "Industrie", "Industrials"),
    c("comm", "Communication et médias", "Communication Services"),
    c("cons_base", "Consommation de base", "Consumer Staples"),
    c("energie", "Énergie", "Energy"),
    c("mat", "Matériaux", "Materials"),
    c("util", "Services aux collectivités", "Utilities"),
    c("immo", "Immobilier", "Real Estate"),
];

/// Les 23 pays développés de MSCI (fiche de l'indice MSCI World), puis la case « autres ».
const PAYS_DEVELOPPES: [Case; 24] = [
    c("US", "États-Unis", "United States"),
    c("JP", "Japon", "Japan"),
    c("GB", "Royaume-Uni", "United Kingdom"),
    c("CA", "Canada", "Canada"),
    c("FR", "France", "France"),
    c("CH", "Suisse", "Switzerland"),
    c("DE", "Allemagne", "Germany"),
    c("AU", "Australie", "Australia"),
    c("NL", "Pays-Bas", "Netherlands"),
    c("SE", "Suède", "Sweden"),
    c("ES", "Espagne", "Spain"),
    c("IT", "Italie", "Italy"),
    c("DK", "Danemark", "Denmark"),
    c("HK", "Hong Kong", "Hong Kong"),
    c("SG", "Singapour", "Singapore"),
    c("FI", "Finlande", "Finland"),
    c("BE", "Belgique", "Belgium"),
    c("IL", "Israël", "Israel"),
    c("NO", "Norvège", "Norway"),
    c("IE", "Irlande", "Ireland"),
    c("NZ", "Nouvelle-Zélande", "New Zealand"),
    c("AT", "Autriche", "Austria"),
    c("PT", "Portugal", "Portugal"),
    c(AUTRES, "Autres, non détaillés", "Other"),
];

pub const INDICES: [Indice; 1] = [Indice {
    code: "msci_world",
    nom: "MSCI World Index",
    fournisseur: "MSCI",
    page: "https://www.msci.com/indexes/index/990100/msci-world-index",
    pays: &PAYS_DEVELOPPES,
    secteurs: &GICS,
    tolerance_micro: 1_000,
}];

/// ETF conseillés par Avenue des Investisseurs (page trackers, mise à jour le 13/07/2026) dont l'indice a ses cases.
pub const ETF_CONSEILLES: [EtfConseille; 6] = [
    EtfConseille {
        isin: "IE0002XZSHO1",
        mnemonique: "WPEA",
        nom: "iShares MSCI World Swap PEA",
        indice: "msci_world",
        remarque: "",
    },
    EtfConseille {
        isin: "FR001400U5Q4",
        mnemonique: "DCAM",
        nom: "Amundi PEA Monde MSCI World",
        indice: "msci_world",
        remarque: "",
    },
    EtfConseille {
        isin: "LU1681043599",
        mnemonique: "CW8",
        nom: "Amundi MSCI World",
        indice: "msci_world",
        remarque: "",
    },
    EtfConseille {
        isin: "LU2655993207",
        mnemonique: "EWLD",
        nom: "Amundi MSCI World (distribuant)",
        indice: "msci_world",
        remarque: "",
    },
    EtfConseille {
        isin: "IE00055B2JD3",
        mnemonique: "WPEH",
        nom: "iShares MSCI World Swap PEA couvert en euros",
        indice: "msci_world",
        remarque: "Couverture de change : même répartition par pays et par secteur que l'indice.",
    },
    EtfConseille {
        isin: "FR0014010HV4",
        mnemonique: "LWLD",
        nom: "Amundi MSCI World ×2 (levier)",
        indice: "msci_world",
        remarque: "Levier ×2 quotidien : mêmes parts par pays et par secteur que l'indice.",
    },
];

pub fn indice(code: &str) -> Option<&'static Indice> {
    INDICES.iter().find(|i| i.code == code)
}

pub fn etf(isin: &str) -> Option<&'static EtfConseille> {
    ETF_CONSEILLES.iter().find(|e| e.isin.eq_ignore_ascii_case(isin.trim()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErreurExposition {
    CaseInconnue(String),
    PartNegative,
    /// Total hors de 100 % ± tolérance : (total, tolérance), en millionièmes.
    Total(i64, i64),
}

impl std::fmt::Display for ErreurExposition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let pct = |m: i64| format!("{:.2}", m as f64 / 10_000.0).replace('.', ",");
        match self {
            ErreurExposition::CaseInconnue(c) => write!(f, "Case inconnue pour cet indice : {c}."),
            ErreurExposition::PartNegative => f.write_str("Une part ne peut pas être négative."),
            ErreurExposition::Total(t, tol) => write!(
                f,
                "Le total fait {} % : il doit faire 100 % (à {} point près, pour les arrondis de la source).",
                pct(*t),
                pct(*tol)
            ),
        }
    }
}

/// Exposition prête à enregistrer : parts par nom de catégorie (la case « autres » est retirée, elle compte « Non
/// ventilé »), et ce qui a été corrigé pour les arrondis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposition {
    pub parts: Vec<(String, Rate)>,
    /// Total saisi (millionièmes).
    pub total: i64,
    /// Excédent d'arrondi retiré de la plus grande part : (catégorie, millionièmes).
    pub excedent_retire: Option<(String, i64)>,
    /// Part non détaillée ou manquante, comptée « Non ventilé » (millionièmes).
    pub non_ventile: i64,
}

/// Contrôle une saisie sur les cases `cases` : codes connus, parts positives, total à 100 % ± tolérance. Au-dessus de
/// 100 %, l'excédent d'arrondi est retiré de la plus grande part (et signalé) ; en dessous, le manque est « Non
/// ventilé ». Les parts nulles sont ignorées.
pub fn verifier(
    cases: &[Case],
    saisie: &[(String, i64)],
    tolerance_micro: i64,
) -> Result<Exposition, ErreurExposition> {
    let mut parts: Vec<(String, i64)> = Vec::new();
    let mut total = 0i64;
    for (code, m) in saisie {
        let case = cases.iter().find(|c| c.code == code).ok_or_else(|| ErreurExposition::CaseInconnue(code.clone()))?;
        if *m < 0 {
            return Err(ErreurExposition::PartNegative);
        }
        total += m;
        if *m == 0 {
            continue;
        }
        // « Autres » : on ne sait pas où va cette part, elle reste « Non ventilé ».
        if case.code != AUTRES {
            parts.push((case.nom.to_string(), *m));
        }
    }
    if (total - UN).abs() > tolerance_micro {
        return Err(ErreurExposition::Total(total, tolerance_micro));
    }
    let mut excedent_retire = None;
    if total > UN {
        let excedent = total - UN;
        let i = (0..parts.len()).max_by_key(|&i| (parts[i].1, std::cmp::Reverse(i))).expect("au moins une part");
        parts[i].1 -= excedent;
        excedent_retire = Some((parts[i].0.clone(), excedent));
    }
    let classe: i64 = parts.iter().map(|p| p.1).sum();
    Ok(Exposition {
        parts: parts.into_iter().map(|(n, m)| (n, Rate::from_micro(m))).collect(),
        total,
        excedent_retire,
        non_ventile: UN - classe,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[(&str, i64)]) -> Vec<(String, i64)> {
        v.iter().map(|(c, m)| (c.to_string(), *m)).collect()
    }

    #[test]
    fn listes_coherentes() {
        for i in INDICES {
            assert!(i.page.starts_with("https://"));
            for cases in [i.pays, i.secteurs] {
                for (k, x) in cases.iter().enumerate() {
                    assert!(cases[..k].iter().all(|y| y.code != x.code && y.nom != x.nom), "{} en double", x.code);
                }
            }
        }
        assert_eq!(indice("msci_world").unwrap().pays.len(), 24, "23 pays développés et « autres »");
        assert_eq!(indice("msci_world").unwrap().secteurs.len(), 11, "11 secteurs GICS");
        for e in ETF_CONSEILLES {
            assert!(crate::identifiants::isin_valide(e.isin), "{}", e.isin);
            assert!(indice(e.indice).is_some());
        }
        assert_eq!(etf(" lu1681043599 ").unwrap().mnemonique, "CW8");
        assert!(etf("FR0000120271").is_none());
    }

    #[test]
    fn total_exact_et_arrondis() {
        let i = indice("msci_world").unwrap();
        // Exactement 100 %.
        let e =
            verifier(i.pays, &s(&[("US", 720_000), ("JP", 60_000), ("GB", 40_000), (AUTRES, 180_000)]), 1_000).unwrap();
        assert_eq!(e.parts.len(), 3);
        assert_eq!(e.parts[0], ("États-Unis".to_string(), Rate::from_micro(720_000)));
        assert_eq!(e.non_ventile, 180_000, "« autres » compté non ventilé");
        assert_eq!(e.excedent_retire, None);
        // 100,05 % : 0,05 point retiré de la plus grande part.
        let e = verifier(i.pays, &s(&[("US", 720_500), ("JP", 280_000)]), 1_000).unwrap();
        assert_eq!(e.excedent_retire, Some(("États-Unis".to_string(), 500)));
        assert_eq!(e.parts.iter().map(|p| p.1.micro()).sum::<i64>(), 1_000_000);
        // 99,95 % : le manque est non ventilé.
        let e = verifier(i.secteurs, &s(&[("it", 500_000), ("fin", 499_500), ("immo", 0)]), 1_000).unwrap();
        assert_eq!((e.parts.len(), e.non_ventile), (2, 500));
    }

    #[test]
    fn saisies_refusees() {
        let i = indice("msci_world").unwrap();
        assert_eq!(verifier(i.pays, &s(&[("US", 700_000)]), 1_000), Err(ErreurExposition::Total(700_000, 1_000)));
        assert!(verifier(i.pays, &s(&[("US", 1_002_000)]), 1_000).is_err());
        assert_eq!(verifier(i.pays, &s(&[("XX", 1_000_000)]), 1_000), Err(ErreurExposition::CaseInconnue("XX".into())));
        assert_eq!(
            verifier(i.pays, &s(&[("US", 1_100_000), ("JP", -100_000)]), 1_000),
            Err(ErreurExposition::PartNegative)
        );
        assert!(verifier(i.secteurs, &s(&[("US", 1_000_000)]), 1_000).is_err(), "un pays n'est pas un secteur");
        assert!(ErreurExposition::Total(700_000, 1_000).to_string().contains("70,00 %"));
    }
}
