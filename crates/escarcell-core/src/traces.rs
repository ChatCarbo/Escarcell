//! Outils de tracé des graphiques, version légère (0.6, lot 2) : ligne horizontale, droite oblique,
//! retracement de Fibonacci, rectangle ; aimantation sur l'ouverture, le plus haut, le plus bas ou la clôture.
//! L'analyse technique reste gelée : aucun nouvel indicateur.
//!
//! Les tracés sont **stockés** en coordonnées métier (horodatage, prix), stables d'une session à l'autre, et
//! **calculés** dans l'espace de l'index de bougie de l'unité de temps affichée : l'axe du temps saute les
//! week-ends et les jours fériés, une droite calculée en temps calendaire ne serait pas droite à l'écran.
//! Prix en millionièmes ([`Price`]), sans nombre à virgule.

use crate::json::{lire, Valeur};
use crate::price::Price;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outil {
    LigneHorizontale,
    Droite,
    Fibonacci,
    Rectangle,
}

impl Outil {
    pub const TOUS: [Outil; 4] = [Outil::LigneHorizontale, Outil::Droite, Outil::Fibonacci, Outil::Rectangle];

    pub fn code(self) -> &'static str {
        match self {
            Outil::LigneHorizontale => "hline",
            Outil::Droite => "trendline",
            Outil::Fibonacci => "fib",
            Outil::Rectangle => "rect",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|o| o.code() == s)
    }

    /// Nombre de points d'ancrage.
    pub fn points(self) -> usize {
        match self {
            Outil::LigneHorizontale => 1,
            _ => 2,
        }
    }
}

/// Point d'ancrage : horodatage (secondes Unix) et prix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub ts: i64,
    pub prix: Price,
}

/// Champ de la bougie retenu par l'aimant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Champ {
    Ouverture,
    Haut,
    Bas,
    Cloture,
}

impl Champ {
    pub fn code(self) -> &'static str {
        match self {
            Champ::Ouverture => "O",
            Champ::Haut => "H",
            Champ::Bas => "L",
            Champ::Cloture => "C",
        }
    }
}

/// Aimantation : valeur O, H, L ou C de la bougie la plus proche du prix du curseur (distance verticale).
/// À égalité, priorité H, L, C, O. Une bougie sans OHLC (clôture seule) rend la clôture.
pub fn aimanter(
    ouverture: Option<Price>,
    haut: Option<Price>,
    bas: Option<Price>,
    cloture: Price,
    curseur: Price,
) -> (Price, Champ) {
    let candidats =
        [(haut, Champ::Haut), (bas, Champ::Bas), (Some(cloture), Champ::Cloture), (ouverture, Champ::Ouverture)];
    let mut meilleur = (cloture, Champ::Cloture);
    let mut distance = i128::MAX;
    for (v, champ) in candidats {
        if let Some(v) = v {
            let d = (v.micro() as i128 - curseur.micro() as i128).abs();
            // Inégalité stricte : le premier dans l'ordre de priorité l'emporte à égalité.
            if d < distance {
                distance = d;
                meilleur = (v, champ);
            }
        }
    }
    meilleur
}

/// Ratios de Fibonacci, en millionièmes.
pub const RATIOS_FIB: [i64; 7] = [0, 236_000, 382_000, 500_000, 618_000, 786_000, 1_000_000];

/// Niveaux de retracement : P = P_fin − r × (P_fin − P_début). Le sens (haussier ou baissier) découle de
/// l'ordre de pose.
pub fn niveaux_fib(debut: Price, fin: Price) -> Vec<(i64, Price)> {
    let ecart = fin.micro() as i128 - debut.micro() as i128;
    RATIOS_FIB
        .iter()
        .map(|&r| {
            let p = fin.micro() as i128 - crate::div_round(r as i128 * ecart, 1_000_000) as i128;
            (r, Price::from_micro(p as i64))
        })
        .collect()
}

/// Index de bougie d'un horodatage dans une série triée : la bougie qui le contient (dernière bougie
/// commencée avant ou à cet instant). Avant la première bougie : 0. Au-delà de la dernière : extrapolation
/// selon la cadence moyenne de la série (prolongement dans le futur).
pub fn index_bougie(ts_bougies: &[i64], ts: i64) -> i64 {
    let n = ts_bougies.len();
    if n == 0 {
        return 0;
    }
    let dernier = ts_bougies[n - 1];
    if ts > dernier && n > 1 {
        let cadence = ((dernier - ts_bougies[0]) / (n as i64 - 1)).max(1);
        // La dernière bougie couvre une cadence entière.
        let ecart = ts - dernier;
        if ecart >= cadence {
            return (n as i64 - 1) + ecart / cadence;
        }
        return n as i64 - 1;
    }
    match ts_bougies.binary_search(&ts) {
        Ok(i) => i as i64,
        Err(0) => 0,
        Err(i) => i as i64 - 1,
    }
}

/// Prix d'une droite passant par (i1, p1) et (i2, p2) à l'index i : P1 + (P2 − P1)(i − i1)/(i2 − i1).
/// `None` si i1 = i2 (droite verticale).
pub fn prix_droite(i1: i64, p1: Price, i2: i64, p2: Price, i: i64) -> Option<Price> {
    if i1 == i2 {
        return None;
    }
    let num = (p2.micro() as i128 - p1.micro() as i128) * (i as i128 - i1 as i128);
    let v = p1.micro() as i128 + crate::div_round(num, i2 as i128 - i1 as i128) as i128;
    i64::try_from(v).ok().map(Price::from_micro)
}

/// Contrôle d'un tracé à l'écriture : nombre de points selon l'outil, prix strictement positifs ; une droite
/// dont les deux points tombent sur la même bougie est refusée à la pose.
pub fn valider(outil: Outil, points: &[Point], ts_bougies: &[i64]) -> Result<(), String> {
    if points.len() != outil.points() {
        return Err(format!("Ce tracé demande {} point{}.", outil.points(), if outil.points() > 1 { "s" } else { "" }));
    }
    if points.iter().any(|p| p.prix.micro() <= 0) {
        return Err("Le prix d'un point doit être strictement positif.".into());
    }
    if outil == Outil::Droite && index_bougie(ts_bougies, points[0].ts) == index_bougie(ts_bougies, points[1].ts) {
        return Err("Les deux points sont sur la même bougie : une droite verticale n'a pas de sens.".into());
    }
    Ok(())
}

/// Prix en texte exact (« 64.52 »), pour l'enregistrement.
fn texte_prix(p: Price) -> String {
    let m = p.micro();
    let signe = if m < 0 { "-" } else { "" };
    let a = m.unsigned_abs();
    let fraction = format!("{:06}", a % 1_000_000);
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() {
        format!("{signe}{}", a / 1_000_000)
    } else {
        format!("{signe}{}.{fraction}", a / 1_000_000)
    }
}

/// `[{"ts":1735689600,"price":"64.52"}]` : prix en texte, sans perte.
pub fn ecrire_points(points: &[Point]) -> String {
    let parts: Vec<String> =
        points.iter().map(|p| format!("{{\"ts\":{},\"price\":\"{}\"}}", p.ts, texte_prix(p.prix))).collect();
    format!("[{}]", parts.join(","))
}

pub fn lire_points(texte: &str) -> Result<Vec<Point>, String> {
    let v = lire(texte)?;
    let t = v.tableau().ok_or("points : tableau attendu")?;
    t.iter()
        .map(|p| {
            let ts = p.champ("ts").and_then(Valeur::entier).ok_or("points : ts manquant")?;
            let prix =
                p.champ("price").and_then(Valeur::texte).and_then(Price::parse).ok_or("points : prix illisible")?;
            Ok(Point { ts, prix })
        })
        .collect()
}

/// Géométrie d'un tracé dans l'unité de temps affichée (index de bougie et prix).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Geometrie {
    Horizontale {
        prix: Price,
    },
    /// Droite prolongée des deux côtés : prix au premier index affiché (0) et au dernier (`fin`).
    Droite {
        i1: i64,
        p1: Price,
        i2: i64,
        p2: Price,
        prix_debut: Price,
        prix_fin: Price,
        fin: i64,
    },
    /// Points confondus dans cette unité de temps : le tracé n'est pas dessiné (il reste intact en base).
    TropCourte,
    /// Rectangle et Fibonacci : sur la largeur d'une bougie si i1 = i2, niveaux exacts.
    Zone {
        i1: i64,
        i2: i64,
        haut: Price,
        bas: Price,
        niveaux: Vec<(i64, Price)>,
    },
}

/// Géométrie d'un tracé pour la série de bougies affichée (`ts_bougies`, triée).
pub fn geometrie(outil: Outil, points: &[Point], ts_bougies: &[i64]) -> Option<Geometrie> {
    let fin = ts_bougies.len().saturating_sub(1) as i64;
    match (outil, points) {
        (Outil::LigneHorizontale, [p]) => Some(Geometrie::Horizontale { prix: p.prix }),
        (Outil::Droite, [a, b]) => {
            let (i1, i2) = (index_bougie(ts_bougies, a.ts), index_bougie(ts_bougies, b.ts));
            if i1 == i2 {
                return Some(Geometrie::TropCourte);
            }
            Some(Geometrie::Droite {
                i1,
                p1: a.prix,
                i2,
                p2: b.prix,
                prix_debut: prix_droite(i1, a.prix, i2, b.prix, 0)?,
                prix_fin: prix_droite(i1, a.prix, i2, b.prix, fin.max(i1).max(i2))?,
                fin: fin.max(i1).max(i2),
            })
        }
        (Outil::Fibonacci | Outil::Rectangle, [a, b]) => {
            let (i1, i2) = (index_bougie(ts_bougies, a.ts), index_bougie(ts_bougies, b.ts));
            Some(Geometrie::Zone {
                i1: i1.min(i2),
                i2: i1.max(i2),
                haut: a.prix.max(b.prix),
                bas: a.prix.min(b.prix),
                niveaux: if outil == Outil::Fibonacci { niveaux_fib(a.prix, b.prix) } else { Vec::new() },
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(e: i64) -> Price {
        Price::from_micro(e)
    }

    #[test]
    fn aimantation() {
        let (o, h, l, c) = (Some(p(10_000_000)), Some(p(12_000_000)), Some(p(9_000_000)), p(11_000_000));
        assert_eq!(aimanter(o, h, l, c, p(11_900_000)), (p(12_000_000), Champ::Haut));
        assert_eq!(aimanter(o, h, l, c, p(8_000_000)), (p(9_000_000), Champ::Bas));
        assert_eq!(aimanter(o, h, l, c, p(11_100_000)), (p(11_000_000), Champ::Cloture));
        assert_eq!(aimanter(o, h, l, c, p(10_100_000)), (p(10_000_000), Champ::Ouverture));
        // Égalité H / C à 0,5 € : H l'emporte ; L / O : L l'emporte.
        assert_eq!(aimanter(o, h, l, c, p(11_500_000)).1, Champ::Haut);
        assert_eq!(aimanter(o, h, l, c, p(9_500_000)).1, Champ::Bas);
        // Doji (O = H = L = C) : H.
        let d = Some(p(5_000_000));
        assert_eq!(aimanter(d, d, d, p(5_000_000), p(7_000_000)), (p(5_000_000), Champ::Haut));
        // Clôture seule.
        assert_eq!(aimanter(None, None, None, c, p(20_000_000)), (c, Champ::Cloture));
    }

    #[test]
    fn retracement_de_fibonacci() {
        // Haussier : de 100 à 200 ; le niveau 0 est à 200, 100 % à 100.
        let n = niveaux_fib(p(100_000_000), p(200_000_000));
        assert_eq!(n[0], (0, p(200_000_000)));
        assert_eq!(n[2], (382_000, p(161_800_000)));
        assert_eq!(n[4], (618_000, p(138_200_000)));
        assert_eq!(n[6], (1_000_000, p(100_000_000)));
        // Baissier : de 200 à 100.
        let n = niveaux_fib(p(200_000_000), p(100_000_000));
        assert_eq!(n[2], (382_000, p(138_200_000)));
        assert_eq!(n[6], (1_000_000, p(200_000_000)));
    }

    const JOUR: i64 = 86_400;

    /// Séances du lundi 05/01/2026 au vendredi 16/01/2026 (pas de week-end).
    fn journalier() -> Vec<i64> {
        let lundi = 1_767_571_200; // 05/01/2026 00:00 UTC
        (0..14).map(|k| lundi + k * JOUR).filter(|t| ((t / JOUR) + 3).rem_euclid(7) < 5).collect()
    }

    #[test]
    fn index_de_bougie() {
        let j = journalier();
        assert_eq!(j.len(), 10);
        assert_eq!(index_bougie(&j, j[0]), 0);
        assert_eq!(index_bougie(&j, j[4] + 3_600), 4); // pendant la séance du vendredi
                                                       // Samedi et dimanche : rattachés au vendredi (bougie qui les contient).
        assert_eq!(index_bougie(&j, j[4] + JOUR), 4);
        assert_eq!(index_bougie(&j, j[4] + 2 * JOUR), 4);
        assert_eq!(index_bougie(&j, j[5]), 5); // lundi suivant
        assert_eq!(index_bougie(&j, j[0] - JOUR), 0);
        // Futur : extrapolation à la cadence moyenne (11 jours sur 9 intervalles → 1,22 jour).
        let cadence = (j[9] - j[0]) / 9;
        assert_eq!(index_bougie(&j, j[9] + cadence * 3), 12);
        // Passage à l'hebdomadaire : les deux dates d'une même semaine tombent sur la même bougie.
        let semaines = vec![j[0], j[5]];
        assert_eq!(index_bougie(&semaines, j[1]), index_bougie(&semaines, j[3]));
        assert_eq!(index_bougie(&semaines, j[6]), 1);
    }

    #[test]
    fn droite_oblique() {
        // Pente nulle, négative, et 4 décimales.
        assert_eq!(prix_droite(0, p(10_000_000), 4, p(10_000_000), 9), Some(p(10_000_000)));
        assert_eq!(prix_droite(0, p(10_000_000), 2, p(8_000_000), 5), Some(p(5_000_000)));
        assert_eq!(prix_droite(1, p(1_234_500), 3, p(1_234_700), 2), Some(p(1_234_600)));
        assert_eq!(prix_droite(2, p(1), 2, p(2), 3), None);
        // Refus de la droite verticale à la pose.
        let j = journalier();
        let pts = [Point { ts: j[1], prix: p(10_000_000) }, Point { ts: j[1] + 600, prix: p(11_000_000) }];
        assert!(valider(Outil::Droite, &pts, &j).unwrap_err().contains("même bougie"));
        assert!(valider(Outil::LigneHorizontale, &pts, &j).is_err());
        assert!(valider(Outil::LigneHorizontale, &[Point { ts: 0, prix: p(0) }], &j).is_err());
        assert!(valider(Outil::Rectangle, &pts, &j).is_ok());
    }

    #[test]
    fn points_confondus_en_hebdomadaire() {
        let j = journalier();
        let semaines = vec![j[0], j[5]];
        let pts = [Point { ts: j[1], prix: p(10_000_000) }, Point { ts: j[3], prix: p(12_000_000) }];
        // Droite posée en journalier : dessinée en journalier, pas en hebdomadaire ; les points restent intacts.
        assert!(matches!(geometrie(Outil::Droite, &pts, &j), Some(Geometrie::Droite { .. })));
        assert_eq!(geometrie(Outil::Droite, &pts, &semaines), Some(Geometrie::TropCourte));
        // Rectangle et Fibonacci : dessinés sur une bougie, niveaux exacts.
        match geometrie(Outil::Fibonacci, &pts, &semaines) {
            Some(Geometrie::Zone { i1, i2, haut, niveaux, .. }) => {
                assert_eq!((i1, i2, haut), (0, 0, p(12_000_000)));
                assert_eq!(niveaux[3], (500_000, p(11_000_000)));
            }
            g => panic!("{g:?}"),
        }
        assert!(matches!(geometrie(Outil::Rectangle, &pts, &semaines), Some(Geometrie::Zone { i1: 0, i2: 0, .. })));
        // Droite prolongée : prix au début et à la fin de la série.
        match geometrie(Outil::Droite, &pts, &j) {
            Some(Geometrie::Droite { prix_debut, prix_fin, fin, .. }) => {
                assert_eq!((prix_debut, fin), (p(9_000_000), 9));
                assert_eq!(prix_fin, p(18_000_000));
            }
            g => panic!("{g:?}"),
        }
    }

    #[test]
    fn enregistrement_sans_perte() {
        let pts =
            vec![Point { ts: 1_735_689_600, prix: p(64_520_000) }, Point { ts: 1_735_776_000, prix: p(1_234_567) }];
        let t = ecrire_points(&pts);
        assert_eq!(t, r#"[{"ts":1735689600,"price":"64.52"},{"ts":1735776000,"price":"1.234567"}]"#);
        assert_eq!(lire_points(&t).unwrap(), pts);
        assert_eq!(texte_prix(p(5_000_000)), "5");
        assert!(lire_points("[{\"ts\":1}]").is_err());
        assert!(lire_points("pas du json").is_err());
        for o in Outil::TOUS {
            assert_eq!(Outil::depuis_code(o.code()), Some(o));
        }
    }
}
