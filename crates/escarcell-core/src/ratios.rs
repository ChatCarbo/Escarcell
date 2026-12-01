//! Données fondamentales d'une société et ratios calculés par €scarcell (0.6, lot 3).
//!
//! Des faits, jamais des recommandations : chaque ratio rend une valeur, ou dit explicitement pourquoi il
//! n'est pas significatif (dénominateur nul ou négatif) ou pas disponible (donnée manquante, devises
//! différentes). Les ratios publiés par une source externe ne sont jamais repris : seuls les chiffres bruts
//! sont stockés.
//!
//! Unités : montants des comptes en unités entières de la devise de publication (`i64` ; les comptes publiés
//! sont arrondis au million ou au millier, rien n'est perdu) ; nombre d'actions en unités ; cours, BPA et
//! dividende par action en millionièmes ([`Price`]) ; ratios en millionièmes (1,0 = 1 000 000 ; 5 % = 50 000).
//! Calculs intermédiaires en `i128`, arrondis explicites au plus proche ; un résultat hors des limites d'un
//! `i64` rend `Indisponible`, jamais une valeur fausse. Seule la croissance annualisée (racine n-ième) passe
//! par un nombre à virgule.

use crate::price::Price;

/// Chiffres bruts d'un exercice, en unités de la devise de publication. `None` : donnée inconnue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Exercice {
    pub annee: i32,
    /// Devise de publication des comptes (code ISO).
    pub devise: String,
    pub chiffre_affaires: Option<i64>,
    pub ebitda: Option<i64>,
    pub resultat_operationnel: Option<i64>,
    pub resultat_net: Option<i64>,
    pub dette_brute: Option<i64>,
    pub tresorerie: Option<i64>,
    pub capitaux_propres: Option<i64>,
    /// Nombre moyen d'actions (dilué si disponible).
    pub actions: Option<i64>,
    /// Dividende par action versé au titre de l'exercice.
    pub dpa: Option<Price>,
}

/// Fusion champ par champ : la valeur saisie à la main l'emporte, sinon la valeur automatique.
pub fn fusionner(auto: Option<&Exercice>, manuel: Option<&Exercice>) -> Option<Exercice> {
    match (auto, manuel) {
        (None, None) => None,
        (Some(a), None) => Some(a.clone()),
        (None, Some(m)) => Some(m.clone()),
        (Some(a), Some(m)) => Some(Exercice {
            annee: m.annee,
            devise: if m.devise.is_empty() { a.devise.clone() } else { m.devise.clone() },
            chiffre_affaires: m.chiffre_affaires.or(a.chiffre_affaires),
            ebitda: m.ebitda.or(a.ebitda),
            resultat_operationnel: m.resultat_operationnel.or(a.resultat_operationnel),
            resultat_net: m.resultat_net.or(a.resultat_net),
            dette_brute: m.dette_brute.or(a.dette_brute),
            tresorerie: m.tresorerie.or(a.tresorerie),
            capitaux_propres: m.capitaux_propres.or(a.capitaux_propres),
            actions: m.actions.or(a.actions),
            dpa: m.dpa.or(a.dpa),
        }),
    }
}

/// Résultat d'un calcul : jamais une valeur trompeuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    /// Valeur en millionièmes (pour le BPA : millionièmes de la devise).
    Valeur(i64),
    NonSignificatif(&'static str),
    Indisponible(&'static str),
}

impl Ratio {
    pub fn valeur(self) -> Option<i64> {
        match self {
            Ratio::Valeur(v) => Some(v),
            _ => None,
        }
    }
}

const MANQUANT: &str = "donnée manquante";
const DEVISES: &str = "cours et comptes dans des devises différentes";
const DEPASSEMENT: &str = "valeurs hors des limites de calcul";

/// a × `echelle` / b, arrondi au plus proche (b > 0). `None` en cas de dépassement.
fn quotient(a: i128, echelle: i128, b: i128) -> Option<i64> {
    let n = a.checked_mul(echelle)?;
    let q = if n >= 0 { n.checked_add(b / 2)? / b } else { n.checked_sub(b / 2)? / b };
    i64::try_from(q).ok()
}

/// a / b en millionièmes, arrondi au plus proche (b > 0) ; `Indisponible` en cas de dépassement.
fn division(a: i128, b: i128) -> Ratio {
    match quotient(a, 1_000_000, b) {
        Some(v) => Ratio::Valeur(v),
        None => Ratio::Indisponible(DEPASSEMENT),
    }
}

/// Rapport `numerateur / denominateur`, non significatif si le dénominateur est nul ou négatif.
fn rapport(numerateur: Option<i64>, denominateur: Option<i64>, ns: &'static str) -> Ratio {
    match (numerateur, denominateur) {
        (Some(n), Some(d)) if d > 0 => division(n as i128, d as i128),
        (Some(_), Some(_)) => Ratio::NonSignificatif(ns),
        _ => Ratio::Indisponible(MANQUANT),
    }
}

/// Bénéfice par action, en millionièmes de la devise : résultat net / nombre d'actions.
pub fn bpa(e: &Exercice) -> Ratio {
    match (e.resultat_net, e.actions) {
        (Some(n), Some(a)) if a > 0 => division(n as i128, a as i128),
        (Some(_), Some(_)) => Ratio::NonSignificatif("nombre d'actions nul"),
        _ => Ratio::Indisponible(MANQUANT),
    }
}

fn meme_devise(devise_cours: &str, e: &Exercice) -> bool {
    !e.devise.is_empty() && e.devise.eq_ignore_ascii_case(devise_cours)
}

/// PER : cours / BPA du dernier exercice. Non significatif si le BPA est nul ou négatif.
pub fn per(cours: Price, devise_cours: &str, e: &Exercice) -> Ratio {
    if !meme_devise(devise_cours, e) {
        return Ratio::Indisponible(DEVISES);
    }
    match bpa(e) {
        Ratio::Valeur(b) if b > 0 => division(cours.micro() as i128, b as i128),
        Ratio::Valeur(_) => Ratio::NonSignificatif("bénéfice par action nul ou négatif"),
        autre => autre,
    }
}

/// Rendement : DPA / cours.
pub fn rendement(cours: Price, devise_cours: &str, e: &Exercice) -> Ratio {
    if !meme_devise(devise_cours, e) {
        return Ratio::Indisponible(DEVISES);
    }
    rapport(e.dpa.map(|d| d.micro()), Some(cours.micro()), "cours nul")
}

/// Taux de distribution : DPA × actions / résultat net. Non significatif pour une perte.
pub fn taux_distribution(e: &Exercice) -> Ratio {
    match (e.dpa, e.actions, e.resultat_net) {
        // DPA (millionièmes) × actions / résultat net (unités) : le quotient est déjà en millionièmes.
        (Some(d), Some(a), Some(n)) if n > 0 => match (d.micro() as i128).checked_mul(a as i128) {
            Some(total) => match quotient(total, 1, n as i128) {
                Some(v) => Ratio::Valeur(v),
                None => Ratio::Indisponible(DEPASSEMENT),
            },
            None => Ratio::Indisponible(DEPASSEMENT),
        },
        (Some(_), Some(_), Some(_)) => Ratio::NonSignificatif("résultat net nul ou négatif"),
        _ => Ratio::Indisponible(MANQUANT),
    }
}

pub fn marge_operationnelle(e: &Exercice) -> Ratio {
    rapport(e.resultat_operationnel, e.chiffre_affaires, "chiffre d'affaires nul ou négatif")
}

pub fn marge_nette(e: &Exercice) -> Ratio {
    rapport(e.resultat_net, e.chiffre_affaires, "chiffre d'affaires nul ou négatif")
}

/// Dette nette, en unités de la devise : dette brute − trésorerie (négative : trésorerie nette).
pub fn dette_nette(e: &Exercice) -> Option<i64> {
    e.dette_brute?.checked_sub(e.tresorerie?)
}

pub fn dette_nette_sur_ebitda(e: &Exercice) -> Ratio {
    rapport(dette_nette(e), e.ebitda, "EBITDA nul ou négatif")
}

/// Gearing : dette nette / capitaux propres.
pub fn gearing(e: &Exercice) -> Ratio {
    rapport(dette_nette(e), e.capitaux_propres, "capitaux propres nuls ou négatifs")
}

/// ROE : résultat net / capitaux propres.
pub fn roe(e: &Exercice) -> Ratio {
    rapport(e.resultat_net, e.capitaux_propres, "capitaux propres nuls ou négatifs")
}

/// Croissance annualisée (TCAC) de `debut` à `fin` sur `annees` ans : (fin / début)^(1/n) − 1.
/// Non significative si l'une des deux valeurs est nulle ou négative.
pub fn tcac(debut: Option<i64>, fin: Option<i64>, annees: u32) -> Ratio {
    match (debut, fin) {
        _ if annees == 0 => Ratio::Indisponible(MANQUANT),
        (Some(d), Some(f)) if d > 0 && f > 0 => {
            let g = (f as f64 / d as f64).powf(1.0 / annees as f64) - 1.0;
            Ratio::Valeur((g * 1_000_000.0).round() as i64)
        }
        (Some(_), Some(_)) => Ratio::NonSignificatif("valeur de départ ou d'arrivée nulle ou négative"),
        _ => Ratio::Indisponible(MANQUANT),
    }
}

/// Grandeur suivie pour la croissance annualisée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grandeur {
    ChiffreAffaires,
    Bpa,
    Dpa,
}

fn grandeur(e: &Exercice, g: Grandeur) -> Option<i64> {
    match g {
        Grandeur::ChiffreAffaires => e.chiffre_affaires,
        Grandeur::Bpa => bpa(e).valeur(),
        Grandeur::Dpa => e.dpa.map(|d| d.micro()),
    }
}

/// TCAC sur `annees` ans, du dernier exercice à celui de `annees` ans plus tôt. `exercices` triés ou non.
pub fn croissance(exercices: &[Exercice], g: Grandeur, annees: u32) -> Ratio {
    let Some(dernier) = exercices.iter().max_by_key(|e| e.annee) else { return Ratio::Indisponible(MANQUANT) };
    let Some(depart) = exercices.iter().find(|e| e.annee == dernier.annee - annees as i32) else {
        return Ratio::Indisponible("exercice de départ manquant");
    };
    tcac(grandeur(depart, g), grandeur(dernier, g), annees)
}

/// Nombre d'exercices consécutifs, en remontant depuis le dernier, avec un dividende stable ou en hausse par
/// rapport à l'exercice précédent. Un trou d'exercice, un DPA inconnu ou nul arrête le décompte.
pub fn annees_dividende_stable_ou_en_hausse(exercices: &[Exercice]) -> u32 {
    let mut tri: Vec<&Exercice> = exercices.iter().collect();
    tri.sort_by_key(|e| std::cmp::Reverse(e.annee));
    let mut n = 0;
    for paire in tri.windows(2) {
        let (recent, avant) = (paire[0], paire[1]);
        match (recent.dpa, avant.dpa) {
            (Some(r), Some(a)) if recent.annee == avant.annee + 1 && a.micro() > 0 && r.micro() >= a.micro() => n += 1,
            _ => break,
        }
    }
    n
}

// ---------- Lecture des séries annuelles de Yahoo Finance ----------

/// Séries demandées à Yahoo (`ws/fundamentals-timeseries`), dans l'ordre de priorité : pour le nombre
/// d'actions, le nombre dilué remplace le nombre de base quand il est connu.
pub const SERIES_YAHOO: [&str; 9] = [
    "annualTotalRevenue",
    "annualEBITDA",
    "annualOperatingIncome",
    "annualNetIncomeCommonStockholders",
    "annualTotalDebt",
    "annualCashAndCashEquivalents",
    "annualStockholdersEquity",
    "annualBasicAverageShares",
    "annualDilutedAverageShares",
];

fn champ_yahoo<'a>(e: &'a mut Exercice, serie: &str) -> Option<&'a mut Option<i64>> {
    Some(match serie {
        "annualTotalRevenue" => &mut e.chiffre_affaires,
        "annualEBITDA" => &mut e.ebitda,
        "annualOperatingIncome" => &mut e.resultat_operationnel,
        "annualNetIncomeCommonStockholders" => &mut e.resultat_net,
        "annualTotalDebt" => &mut e.dette_brute,
        "annualCashAndCashEquivalents" => &mut e.tresorerie,
        "annualStockholdersEquity" => &mut e.capitaux_propres,
        "annualBasicAverageShares" | "annualDilutedAverageShares" => &mut e.actions,
        _ => return None,
    })
}

/// Lit la réponse de Yahoo Finance (`{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},
/// "annualTotalRevenue":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":8.57175E8}}]}]}}`)
/// en exercices (année de clôture). Valeurs converties exactement en entiers. Une structure inattendue fait
/// rejeter toute la réponse : rien n'est enregistré. Le dividende par action n'est pas fourni par ces séries.
pub fn lire_series_yahoo(texte: &str) -> Result<Vec<Exercice>, String> {
    let rejet = |m: &str| format!("Réponse de Yahoo inattendue ({m}) : rien n'est enregistré.");
    let doc = crate::json::lire(texte).map_err(|e| rejet(&e))?;
    let series = doc
        .champ("timeseries")
        .and_then(|t| t.champ("result"))
        .and_then(|r| r.tableau())
        .ok_or_else(|| rejet("timeseries.result absent"))?;
    let mut lues: Vec<(&str, &[crate::json::Valeur])> = Vec::new();
    for serie in series {
        let nom = serie
            .champ("meta")
            .and_then(|m| m.champ("type"))
            .and_then(|t| t.tableau())
            .and_then(|t| t.first())
            .and_then(|t| t.texte())
            .ok_or_else(|| rejet("meta.type absent"))?;
        match serie.champ(nom) {
            None | Some(crate::json::Valeur::Nul) => {}
            Some(v) => lues.push((nom, v.tableau().ok_or_else(|| rejet("série qui n'est pas un tableau"))?)),
        }
    }
    let mut exercices: Vec<Exercice> = Vec::new();
    for nom in SERIES_YAHOO {
        for (_, points) in lues.iter().filter(|(n, _)| *n == nom) {
            for point in points.iter() {
                if *point == crate::json::Valeur::Nul {
                    continue;
                }
                let date = point.champ("asOfDate").and_then(|d| d.texte()).ok_or_else(|| rejet("asOfDate absent"))?;
                let annee: i32 = date.parse::<crate::Date>().map_err(|_| rejet("asOfDate illisible"))?.year();
                let devise = point.champ("currencyCode").and_then(|d| d.texte()).unwrap_or("");
                let valeur = point
                    .champ("reportedValue")
                    .and_then(|r| r.champ("raw"))
                    .and_then(|r| r.entier())
                    .ok_or_else(|| rejet("reportedValue.raw absent ou illisible"))?;
                let i = match exercices.iter().position(|e| e.annee == annee) {
                    Some(i) => i,
                    None => {
                        exercices.push(Exercice { annee, ..Default::default() });
                        exercices.len() - 1
                    }
                };
                let e = &mut exercices[i];
                // Le nombre d'actions n'a pas de devise.
                if !nom.ends_with("AverageShares") && !devise.is_empty() {
                    if e.devise.is_empty() {
                        e.devise = devise.to_string();
                    } else if e.devise != devise {
                        return Err(rejet("devises différentes dans un même exercice"));
                    }
                }
                if let Some(c) = champ_yahoo(e, nom) {
                    *c = Some(valeur);
                }
            }
        }
    }
    exercices.retain(|e| !e.devise.is_empty());
    exercices.sort_by_key(|e| e.annee);
    Ok(exercices)
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: i64 = 1_000_000; // 1 million d'euros

    /// Jeu d'exemple, valeurs de référence calculées à la main.
    fn ex(annee: i32) -> Exercice {
        Exercice {
            annee,
            devise: "EUR".into(),
            chiffre_affaires: Some(1_000 * M),
            ebitda: Some(200 * M),
            resultat_operationnel: Some(150 * M),
            resultat_net: Some(100 * M),
            dette_brute: Some(300 * M),
            tresorerie: Some(100 * M),
            capitaux_propres: Some(800 * M),
            actions: Some(50_000_000),
            dpa: Some(Price::from_micro(1_000_000)),
        }
    }

    #[test]
    fn ratios_de_reference() {
        let e = ex(2025);
        assert_eq!(bpa(&e), Ratio::Valeur(2_000_000)); // 100 M€ / 50 M actions = 2 €
        let cours = Price::from_micro(30_000_000);
        assert_eq!(per(cours, "EUR", &e), Ratio::Valeur(15_000_000)); // 30 / 2
        assert_eq!(rendement(cours, "EUR", &e), Ratio::Valeur(33_333)); // 1 / 30 = 3,33 %
        assert_eq!(taux_distribution(&e), Ratio::Valeur(500_000)); // 50 M€ / 100 M€
        assert_eq!(marge_operationnelle(&e), Ratio::Valeur(150_000));
        assert_eq!(marge_nette(&e), Ratio::Valeur(100_000));
        assert_eq!(dette_nette(&e), Some(200 * M));
        assert_eq!(dette_nette_sur_ebitda(&e), Ratio::Valeur(1_000_000));
        assert_eq!(gearing(&e), Ratio::Valeur(250_000));
        assert_eq!(roe(&e), Ratio::Valeur(125_000));
    }

    #[test]
    fn cas_non_significatifs_et_indisponibles() {
        let mut perte = ex(2025);
        perte.resultat_net = Some(-10 * M);
        let cours = Price::from_micro(30_000_000);
        assert!(matches!(per(cours, "EUR", &perte), Ratio::NonSignificatif(_)));
        assert!(matches!(taux_distribution(&perte), Ratio::NonSignificatif(_)));
        let mut cp_negatifs = ex(2025);
        cp_negatifs.capitaux_propres = Some(-5 * M);
        assert!(matches!(gearing(&cp_negatifs), Ratio::NonSignificatif(_)));
        assert!(matches!(roe(&cp_negatifs), Ratio::NonSignificatif(_)));
        let mut manque = ex(2025);
        manque.ebitda = None;
        assert_eq!(dette_nette_sur_ebitda(&manque), Ratio::Indisponible(MANQUANT));
        manque.tresorerie = None;
        assert_eq!(dette_nette(&manque), None);
        // Cours en dollars, comptes en euros : pas de conversion.
        assert_eq!(per(cours, "USD", &ex(2025)), Ratio::Indisponible(DEVISES));
        assert_eq!(rendement(cours, "USD", &ex(2025)), Ratio::Indisponible(DEVISES));
        let mut sans_ca = ex(2025);
        sans_ca.chiffre_affaires = Some(0);
        assert!(matches!(marge_nette(&sans_ca), Ratio::NonSignificatif(_)));
    }

    // Réponse d'exemple écrite à la main, au format de Yahoo (valeurs inventées).
    const YAHOO: &str = r#"{"timeseries":{"result":[
      {"meta":{"symbol":["XYZ.PA"],"type":["annualTotalRevenue"]},"timestamp":[1735603200,1767139200],
       "annualTotalRevenue":[{"dataId":20100,"asOfDate":"2024-12-31","periodType":"12M","currencyCode":"EUR","reportedValue":{"raw":8.10353E8,"fmt":"810.35M"}},
                             {"dataId":20100,"asOfDate":"2025-12-31","periodType":"12M","currencyCode":"EUR","reportedValue":{"raw":8.57175E8,"fmt":"857.17M"}}]},
      {"meta":{"symbol":["XYZ.PA"],"type":["annualNetIncomeCommonStockholders"]},
       "annualNetIncomeCommonStockholders":[null,{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":5.2073E7}}]},
      {"meta":{"symbol":["XYZ.PA"],"type":["annualBasicAverageShares"]},
       "annualBasicAverageShares":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":2.41E7}}]},
      {"meta":{"symbol":["XYZ.PA"],"type":["annualDilutedAverageShares"]},
       "annualDilutedAverageShares":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":2.45E7}}]},
      {"meta":{"symbol":["XYZ.PA"],"type":["annualEBITDA"]}},
      {"meta":{"symbol":["XYZ.PA"],"type":["annualAutreChose"]},"annualAutreChose":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":1}}]}
    ],"error":null}}"#;

    #[test]
    fn lecture_des_series_yahoo() {
        let l = lire_series_yahoo(YAHOO).unwrap();
        assert_eq!(l.iter().map(|e| e.annee).collect::<Vec<_>>(), vec![2024, 2025]);
        let e = &l[1];
        assert_eq!(e.devise, "EUR");
        assert_eq!(e.chiffre_affaires, Some(857_175_000));
        assert_eq!(e.resultat_net, Some(52_073_000));
        assert_eq!(e.actions, Some(24_500_000)); // dilué de préférence au nombre de base
        assert_eq!(e.ebitda, None); // série vide
        assert_eq!(l[0].resultat_net, None); // point nul
        assert_eq!(bpa(e), Ratio::Valeur(2_125_429)); // 52,073 M€ / 24,5 M actions
    }

    #[test]
    fn reponse_yahoo_rejetee() {
        assert!(lire_series_yahoo("pas du json").is_err());
        assert!(lire_series_yahoo(r#"{"autre":1}"#).unwrap_err().contains("rien n'est enregistré"));
        let sans_valeur = r#"{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"asOfDate":"2025-12-31","currencyCode":"EUR"}]}]}}"#;
        assert!(lire_series_yahoo(sans_valeur).is_err());
        let devises = r#"{"timeseries":{"result":[
          {"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":1}}]},
          {"meta":{"type":["annualTotalDebt"]},"annualTotalDebt":[{"asOfDate":"2025-12-31","currencyCode":"USD","reportedValue":{"raw":1}}]}]}}"#;
        assert!(lire_series_yahoo(devises).unwrap_err().contains("devises"));
        // Valeur inconnue de Yahoo : aucune série, aucun exercice.
        assert!(lire_series_yahoo(r#"{"timeseries":{"result":[],"error":null}}"#).unwrap().is_empty());
    }

    #[test]
    fn limites_de_calcul() {
        // Très grande capitalisation : 100 milliards d'euros de chiffre d'affaires, 5 milliards d'actions,
        // DPA de 10 € : aucun dépassement.
        let g = Exercice {
            annee: 2025,
            devise: "EUR".into(),
            chiffre_affaires: Some(100_000_000_000),
            resultat_net: Some(60_000_000_000),
            capitaux_propres: Some(200_000_000_000),
            actions: Some(5_000_000_000),
            dpa: Some(Price::from_micro(10_000_000)),
            ..Default::default()
        };
        assert_eq!(bpa(&g), Ratio::Valeur(12_000_000)); // 12 €
        assert_eq!(taux_distribution(&g), Ratio::Valeur(833_333)); // 50 / 60 Md€
        assert_eq!(marge_nette(&g), Ratio::Valeur(600_000));
        assert_eq!(per(Price::from_micro(240_000_000), "EUR", &g), Ratio::Valeur(20_000_000));
        // Très petite valeur cotée au 1/10 000 € : aucune perte de précision.
        let p = Exercice {
            devise: "EUR".into(),
            resultat_net: Some(1_000_000),
            actions: Some(250_000_000),
            dpa: Some(Price::from_micro(1_200)),
            ..Default::default()
        };
        assert_eq!(bpa(&p), Ratio::Valeur(4_000)); // 0,004 €
        assert_eq!(per(Price::from_micro(1_200), "EUR", &p), Ratio::Valeur(300_000)); // 0,0012 / 0,004
        assert_eq!(rendement(Price::from_micro(1_200), "EUR", &p), Ratio::Valeur(1_000_000));
        // Dépassement forcé : indisponible, jamais une valeur fausse ni un plantage.
        let d = Exercice { resultat_net: Some(i64::MAX), actions: Some(1), ..Default::default() };
        assert_eq!(bpa(&d), Ratio::Indisponible(DEPASSEMENT));
        let d2 = Exercice { dette_brute: Some(i64::MIN), tresorerie: Some(1), ..Default::default() };
        assert_eq!(dette_nette(&d2), None);
        let d3 = Exercice {
            dpa: Some(Price::from_micro(i64::MAX)),
            actions: Some(i64::MAX),
            resultat_net: Some(1),
            ..Default::default()
        };
        assert_eq!(taux_distribution(&d3), Ratio::Indisponible(DEPASSEMENT));
    }

    #[test]
    fn croissance_annualisee() {
        // 100 → 121 en 2 ans : +10 % par an.
        assert_eq!(tcac(Some(100), Some(121), 2), Ratio::Valeur(100_000));
        assert!(matches!(tcac(Some(0), Some(121), 2), Ratio::NonSignificatif(_)));
        assert!(matches!(tcac(Some(-5), Some(121), 2), Ratio::NonSignificatif(_)));
        assert_eq!(tcac(None, Some(1), 3), Ratio::Indisponible(MANQUANT));
        let mut l: Vec<Exercice> = (2020..=2025).map(ex).collect();
        l[5].chiffre_affaires = Some(1_331 * M); // 2025
        l[2].chiffre_affaires = Some(1_000 * M); // 2022
        assert_eq!(croissance(&l, Grandeur::ChiffreAffaires, 3), Ratio::Valeur(100_000));
        assert_eq!(croissance(&l, Grandeur::Dpa, 5), Ratio::Valeur(0));
        assert_eq!(croissance(&l, Grandeur::Bpa, 5), Ratio::Valeur(0));
        assert_eq!(croissance(&l, Grandeur::Bpa, 9), Ratio::Indisponible("exercice de départ manquant"));
    }

    #[test]
    fn historique_du_dividende() {
        let dpa = |a: i32, d: i64| Exercice { annee: a, dpa: Some(Price::from_micro(d)), ..Default::default() };
        // 2021 : 1 ; 2022 : 0,9 (baisse) ; 2023 : 0,9 ; 2024 : 1,1 ; 2025 : 1,2 → 3 exercices.
        let l = vec![
            dpa(2023, 900_000),
            dpa(2021, 1_000_000),
            dpa(2025, 1_200_000),
            dpa(2024, 1_100_000),
            dpa(2022, 900_000),
        ];
        assert_eq!(annees_dividende_stable_ou_en_hausse(&l), 3);
        // Un exercice manquant arrête le décompte.
        let trou = vec![dpa(2025, 2), dpa(2023, 1)];
        assert_eq!(annees_dividende_stable_ou_en_hausse(&trou), 0);
        assert_eq!(annees_dividende_stable_ou_en_hausse(&[]), 0);
    }

    #[test]
    fn fusion_champ_par_champ() {
        let auto = ex(2025);
        let manuel = Exercice { annee: 2025, resultat_net: Some(90 * M), ..Default::default() };
        let f = fusionner(Some(&auto), Some(&manuel)).unwrap();
        assert_eq!(f.resultat_net, Some(90 * M)); // saisi à la main : l'emporte
        assert_eq!(f.chiffre_affaires, auto.chiffre_affaires); // non saisi : valeur automatique
        assert_eq!(f.devise, "EUR");
        assert_eq!(fusionner(None, None), None);
        assert_eq!(fusionner(None, Some(&manuel)), Some(manuel));
    }
}
