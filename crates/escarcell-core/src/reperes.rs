//! Inflation et repères de marché (0.7.5).
//!
//! - Inflation : indice des prix à la consommation de l'Insee (ensemble des ménages, France, mensuel), lu dans la
//!   réponse SDMX du service des séries chronologiques. Sert à exprimer le patrimoine en euros constants et à donner
//!   la hausse des prix d'une période.
//! - Repères : indices et ETF cotés en euros, présentés en base 100 sur leur propre graphique. Jamais superposés au
//!   patrimoine, qui contient les versements : la comparaison serait fausse.
//!
//! Calculs en entiers : valeurs en millionièmes, base 100 = 100 000 000.

use crate::{Date, Rate};

/// Identifiant Insee de l'indice des prix à la consommation, ensemble des ménages, France, mensuel.
pub const SERIE_IPC: &str = "001759970";

/// Base 100, en millionièmes.
pub const BASE_100: i64 = 100_000_000;

/// Une cotation possible d'un repère, dans l'ordre de préférence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cotation {
    /// Symbole Yahoo Finance.
    pub symbole: &'static str,
    /// Nom affiché quand c'est cette cotation qui sert.
    pub nom: &'static str,
    /// Mention affichée sous le graphique.
    pub mention: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repere {
    pub code: &'static str,
    pub cotations: &'static [Cotation],
}

const HORS_DIVIDENDES: &str = "indice de prix, hors dividendes : il défavorise l'indice";
const ETF: &str = "ETF : frais déduits, dividendes réinvestis";

/// Repères proposés, tous cotés en euros (décision du 05/12/2026). Le CAC 40 GR (dividendes réinvestis) est
/// demandé d'abord ; s'il n'est pas disponible, le CAC 40 sans dividendes le remplace, avec sa mention.
pub const REPERES: [Repere; 5] = [
    Repere {
        code: "cac40",
        cotations: &[
            Cotation { symbole: "^PX1GR", nom: "CAC 40 GR", mention: "indice dividendes réinvestis" },
            Cotation { symbole: "^FCHI", nom: "CAC 40", mention: HORS_DIVIDENDES },
        ],
    },
    Repere {
        code: "eurostoxx50",
        cotations: &[Cotation { symbole: "^STOXX50E", nom: "Euro Stoxx 50", mention: HORS_DIVIDENDES }],
    },
    Repere {
        code: "stoxx600",
        cotations: &[Cotation { symbole: "^STOXX", nom: "STOXX Europe 600", mention: HORS_DIVIDENDES }],
    },
    Repere {
        code: "msciworld",
        cotations: &[Cotation { symbole: "CW8.PA", nom: "MSCI World (ETF Amundi, CW8)", mention: ETF }],
    },
    Repere {
        code: "sp500",
        cotations: &[Cotation { symbole: "ESE.PA", nom: "S&P 500 (ETF BNP Paribas Easy, ESE)", mention: ETF }],
    },
];

pub fn repere(code: &str) -> Option<&'static Repere> {
    REPERES.iter().find(|r| r.code == code)
}

/// Cotation d'un repère d'après son symbole.
pub fn cotation(code: &str, symbole: &str) -> Option<&'static Cotation> {
    repere(code)?.cotations.iter().find(|c| c.symbole == symbole)
}

/// Mois au format AAAA-MM.
fn mois_valide(m: &str) -> bool {
    let b = m.as_bytes();
    b.len() == 7
        && b[4] == b'-'
        && b[..4].iter().chain(&b[5..]).all(u8::is_ascii_digit)
        && matches!(m[5..].parse::<u8>(), Ok(1..=12))
}

/// Nombre décimal positif (« 122.36 ») en millionièmes, sans passer par un nombre à virgule.
fn decimal_micro(s: &str) -> Option<i64> {
    let (ent, dec) = s.split_once('.').unwrap_or((s, ""));
    if ent.is_empty() || ent.len() > 9 || dec.len() > 6 || !ent.bytes().chain(dec.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let dec = format!("{dec:0<6}");
    Some(ent.parse::<i64>().ok()? * 1_000_000 + dec.parse::<i64>().ok()?)
}

/// Valeur d'un attribut XML `nom="valeur"` dans un élément.
fn attribut<'a>(element: &'a str, nom: &str) -> Option<&'a str> {
    let mut reste = element;
    while let Some(i) = reste.find(nom) {
        let avant_ok = i == 0 || reste.as_bytes()[i - 1].is_ascii_whitespace();
        let apres = &reste[i + nom.len()..];
        if avant_ok {
            if let Some(v) = apres.strip_prefix("=\"") {
                return v.split_once('"').map(|(v, _)| v);
            }
        }
        reste = apres;
    }
    None
}

/// Observations mensuelles d'une réponse SDMX de l'Insee : (AAAA-MM, valeur en millionièmes), triées par mois.
/// Une réponse inattendue est refusée en entier : rien n'est gardé d'une lecture douteuse.
pub fn lire_sdmx(xml: &str) -> Result<Vec<(String, i64)>, String> {
    let mut res = Vec::new();
    let mut reste = xml;
    while let Some(i) = reste.find("<Obs") {
        let suite = &reste[i + 4..];
        // « <Obs » doit être suivi d'un blanc (et non « <ObsDimension »…).
        if !suite.starts_with(|c: char| c.is_ascii_whitespace()) {
            reste = suite;
            continue;
        }
        let fin = suite.find('>').ok_or("Réponse de l'Insee tronquée.")?;
        let element = &suite[..fin];
        let mois = attribut(element, "TIME_PERIOD").ok_or("Observation de l'Insee sans période.")?;
        let valeur = attribut(element, "OBS_VALUE").ok_or("Observation de l'Insee sans valeur.")?;
        if !mois_valide(mois) {
            return Err(format!("Période inattendue dans la réponse de l'Insee : {mois}."));
        }
        let v = decimal_micro(valeur).filter(|v| *v > 0).ok_or(format!("Valeur inattendue de l'Insee : {valeur}."))?;
        res.push((mois.to_string(), v));
        reste = &suite[fin..];
    }
    if res.is_empty() {
        return Err("La réponse de l'Insee ne contient aucune valeur.".into());
    }
    res.sort();
    res.dedup_by(|a, b| a.0 == b.0);
    Ok(res)
}

fn mois_de(d: Date) -> String {
    format!("{:04}-{:02}", d.year(), d.month())
}

/// Indice du mois d'une date, s'il est publié.
pub fn ipc_du_mois(ipc: &[(String, i64)], d: Date) -> Option<i64> {
    let m = mois_de(d);
    ipc.iter().find(|(x, _)| *x == m).map(|(_, v)| *v)
}

/// Valeur exprimée aux prix du mois de référence : valeur × IPC(référence) / IPC(mois de la valeur), au centime.
pub fn euros_constants(valeur_cents: i64, ipc_valeur: i64, ipc_reference: i64) -> Option<i64> {
    (ipc_valeur > 0).then(|| crate::div_round(valeur_cents as i128 * ipc_reference as i128, ipc_valeur as i128))
}

/// Hausse des prix entre deux mois : IPC(fin) / IPC(début) − 1, au millionième.
pub fn inflation(ipc_debut: i64, ipc_fin: i64) -> Option<Rate> {
    (ipc_debut > 0)
        .then(|| Rate::from_micro(crate::div_round((ipc_fin - ipc_debut) as i128 * 1_000_000, ipc_debut as i128)))
}

/// Série en base 100 à partir du premier point au plus tôt le `debut` : (date, valeur en millionièmes).
pub fn base_100(points: &[(Date, i64)], debut: Date) -> Vec<(Date, i64)> {
    let mut retenus = points.iter().filter(|(d, v)| *d >= debut && *v > 0);
    let Some(&(d0, v0)) = retenus.next() else {
        return Vec::new();
    };
    std::iter::once((d0, BASE_100))
        .chain(retenus.map(|&(d, v)| (d, crate::div_round(v as i128 * BASE_100 as i128, v0 as i128))))
        .collect()
}

/// Évolution sur une série en base 100 : dernier point / premier − 1.
pub fn evolution(base: &[(Date, i64)]) -> Option<Rate> {
    let (_, fin) = base.last()?;
    Some(Rate::from_micro(crate::div_round((fin - BASE_100) as i128 * 1_000_000, BASE_100 as i128)))
}

/// Indice des prix ramené en base 100 aux mêmes dates qu'une série, pour le superposer aux repères : chaque date
/// prend l'indice de son mois ; sans indice publié, le point est absent.
pub fn ipc_base_100(ipc: &[(String, i64)], dates: &[Date]) -> Vec<(Date, i64)> {
    let points: Vec<(Date, i64)> = dates.iter().filter_map(|&d| Some((d, ipc_du_mois(ipc, d)?))).collect();
    match dates.first() {
        Some(&d) => base_100(&points, d),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(a: i32, m: u8, j: u8) -> Date {
        Date::new(a, m, j).unwrap()
    }

    const REPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<message:StructureSpecificData xmlns:message="http://www.sdmx.org/resources/sdmxml/schemas/v2_1/message">
<message:DataSet><Series IDBANK="001759970" FREQ="M" TITLE_FR="Indice des prix à la consommation">
<Obs TIME_PERIOD="2026-10" OBS_VALUE="122.36" OBS_STATUS="A" OBS_QUAL="DEF" OBS_TYPE="A"/>
<Obs TIME_PERIOD="2026-09" OBS_VALUE="122.1" OBS_STATUS="A" OBS_QUAL="DEF" OBS_TYPE="A"/>
<Obs TIME_PERIOD="2021-11" OBS_VALUE="110.89" OBS_STATUS="A" OBS_QUAL="DEF" OBS_TYPE="A"/>
</Series></message:DataSet></message:StructureSpecificData>"#;

    #[test]
    fn lecture_de_la_reponse_de_l_insee() {
        let v = lire_sdmx(REPONSE).unwrap();
        assert_eq!(
            v,
            vec![("2021-11".into(), 110_890_000), ("2026-09".into(), 122_100_000), ("2026-10".into(), 122_360_000)]
        );
        // Réponses refusées en entier.
        assert!(lire_sdmx("<html>erreur</html>").is_err());
        assert!(lire_sdmx(r#"<Obs TIME_PERIOD="2026-13" OBS_VALUE="1"/>"#).is_err());
        assert!(lire_sdmx(r#"<Obs TIME_PERIOD="2026-10" OBS_VALUE="NaN"/>"#).is_err());
        assert!(lire_sdmx(r#"<Obs TIME_PERIOD="2026-10" OBS_VALUE="-1.5"/>"#).is_err());
        assert!(lire_sdmx(r#"<Obs TIME_PERIOD="2026-10" OBS_VALUE="1.1234567"/>"#).is_err());
        // « <ObsDimension » n'est pas une observation.
        assert_eq!(lire_sdmx(r#"<ObsDimension id="x"/><Obs OBS_VALUE="2" TIME_PERIOD="2026-01"/>"#).unwrap().len(), 1);
    }

    #[test]
    fn euros_constants_et_inflation() {
        let ipc = lire_sdmx(REPONSE).unwrap();
        // 10 000 € de novembre 2021, aux prix d'octobre 2026 : 10 000 × 122,36 / 110,89 = 11 034,36 €.
        let nov = ipc_du_mois(&ipc, d(2021, 11, 30)).unwrap();
        let oct = ipc_du_mois(&ipc, d(2026, 10, 31)).unwrap();
        assert_eq!(euros_constants(1_000_000, nov, oct), Some(1_103_436));
        // Hausse des prix : 122,36 / 110,89 − 1 = 10,343 6 %.
        assert_eq!(inflation(nov, oct), Some(Rate::from_micro(103_436)));
        assert_eq!(ipc_du_mois(&ipc, d(2026, 11, 30)), None, "mois pas encore publié");
        assert_eq!(euros_constants(100, 0, oct), None);
    }

    #[test]
    fn base_100_et_evolution() {
        let points =
            [(d(2023, 12, 1), 7_000_000_000), (d(2023, 12, 4), 7_200_000_000), (d(2026, 12, 4), 8_400_000_000)];
        let b = base_100(&points, d(2023, 12, 2));
        assert_eq!(b, vec![(d(2023, 12, 4), BASE_100), (d(2026, 12, 4), 116_666_667)]);
        assert_eq!(evolution(&b), Some(Rate::from_micro(166_667)));
        assert!(base_100(&points, d(2027, 1, 1)).is_empty());
        assert_eq!(evolution(&[]), None);
    }

    #[test]
    fn ipc_aux_dates_des_reperes() {
        let ipc = lire_sdmx(REPONSE).unwrap();
        let b = ipc_base_100(&ipc, &[d(2026, 9, 15), d(2026, 10, 1), d(2026, 11, 2)]);
        // Novembre n'est pas publié : point absent, jamais inventé.
        assert_eq!(b, vec![(d(2026, 9, 15), BASE_100), (d(2026, 10, 1), 100_212_940)]);
    }

    #[test]
    fn table_des_reperes() {
        assert_eq!(REPERES.len(), 5);
        assert!(REPERES.iter().all(|r| !r.cotations.is_empty()));
        assert_eq!(cotation("cac40", "^FCHI").unwrap().nom, "CAC 40");
        assert_eq!(repere("inconnu"), None);
        let codes: Vec<_> = REPERES.iter().map(|r| r.code).collect();
        let mut tries = codes.clone();
        tries.sort();
        tries.dedup();
        assert_eq!(tries.len(), codes.len(), "codes uniques");
    }
}
