//! Référentiel des valeurs cotées sur Euronext (0.6) : identification par (ISIN, MIC), éligibilité
//! **indicative** au PEA et au PEA-PME, recherche locale, bilan d'une synchronisation, séances d'Euronext et
//! début de l'historique à télécharger. Sans réseau : la lecture des fichiers d'Euronext est faite à part.

use crate::date::Date;
use crate::identifiants::isin_valide;
use crate::import_csv::normaliser;
use crate::params::{embarque, PlaceEuronext};

/// Valeur du référentiel. Un même ISIN peut être coté sur plusieurs places : la clé est (ISIN, MIC).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instrument {
    pub isin: String,
    pub mic: String,
    pub ticker: String,
    pub nom: String,
    pub marche: String,
    pub devise: String,
}

impl Instrument {
    /// Identifiant Euronext `ISIN-MIC`.
    pub fn identifiant_euronext(&self) -> String {
        format!("{}-{}", self.isin, self.mic)
    }

    /// Symbole Yahoo déduit du MIC (table des places) ; `None` pour un MIC inconnu.
    pub fn symbole_yahoo(&self) -> Option<String> {
        symbole_yahoo(&self.ticker, &self.mic)
    }
}

pub fn place(mic: &str) -> Option<&'static PlaceEuronext> {
    embarque::places_euronext().iter().find(|p| p.mic == mic)
}

/// Symbole Yahoo : mnémonique + suffixe de la place. Le mnémonique doit être de la forme acceptée par la
/// recherche des cours (lettres, chiffres, point, tiret ; 20 caractères au plus).
pub fn symbole_yahoo(ticker: &str, mic: &str) -> Option<String> {
    let t = ticker.trim();
    let correct =
        !t.is_empty() && t.len() <= 20 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    match place(mic) {
        Some(p) if correct => Some(format!("{}{}", t.to_ascii_uppercase(), p.suffixe_yahoo)),
        _ => None,
    }
}

// ---------- Éligibilité (indicative) ----------

/// Éligibilité au PEA calculée : jamais garantie (le pays de l'ISIN n'est pas forcément celui du siège).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatutPea {
    Probable,
    Non,
    Inconnu,
}

impl StatutPea {
    pub fn code(self) -> &'static str {
        match self {
            StatutPea::Probable => "probable",
            StatutPea::Non => "non",
            StatutPea::Inconnu => "inconnu",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        [StatutPea::Probable, StatutPea::Non, StatutPea::Inconnu].into_iter().find(|v| v.code() == s)
    }
}

/// Éligibilité au PEA-PME : déclarée ou non par la société sur la liste publique d'Euronext.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatutPme {
    Declaree,
    NonDeclaree,
    Inconnu,
}

impl StatutPme {
    pub fn code(self) -> &'static str {
        match self {
            StatutPme::Declaree => "declaree",
            StatutPme::NonDeclaree => "non_declaree",
            StatutPme::Inconnu => "inconnu",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        [StatutPme::Declaree, StatutPme::NonDeclaree, StatutPme::Inconnu].into_iter().find(|v| v.code() == s)
    }
}

/// Statut forcé à la main par l'utilisateur : il prime sur le calcul et n'est jamais écrasé par une
/// synchronisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forcage {
    Oui,
    Non,
}

impl Forcage {
    pub fn code(self) -> &'static str {
        match self {
            Forcage::Oui => "oui",
            Forcage::Non => "non",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        match s {
            "oui" => Some(Forcage::Oui),
            "non" => Some(Forcage::Non),
            _ => None,
        }
    }
}

/// PEA : `probable` si l'ISIN est valide, d'un pays de l'EEE et absent de la liste des SIIC ; `non` pour une
/// SIIC ou un pays hors EEE ; `inconnu` si l'ISIN est invalide.
pub fn statut_pea(isin: &str, siic: &[String]) -> StatutPea {
    if !isin_valide(isin) {
        return StatutPea::Inconnu;
    }
    if siic.iter().any(|s| s == isin) {
        return StatutPea::Non;
    }
    if embarque::pays_eee().contains(&&isin[..2]) {
        StatutPea::Probable
    } else {
        StatutPea::Non
    }
}

/// PEA-PME : `None` quand la liste des déclarations n'est pas disponible (statut `inconnu`).
pub fn statut_pme(isin: &str, declarees: Option<&[String]>) -> StatutPme {
    match declarees {
        None => StatutPme::Inconnu,
        Some(l) if l.iter().any(|s| s == isin) => StatutPme::Declaree,
        Some(_) => StatutPme::NonDeclaree,
    }
}

/// Éligibilité affichée : `Some(true)` éligible, `Some(false)` non, `None` inconnue ; `manuel` si forcée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retenu {
    pub eligible: Option<bool>,
    pub manuel: bool,
}

fn retenu(calcul: Option<bool>, forcage: Option<Forcage>) -> Retenu {
    match forcage {
        Some(f) => Retenu { eligible: Some(f == Forcage::Oui), manuel: true },
        None => Retenu { eligible: calcul, manuel: false },
    }
}

pub fn pea_retenu(statut: StatutPea, forcage: Option<Forcage>) -> Retenu {
    let calcul = match statut {
        StatutPea::Probable => Some(true),
        StatutPea::Non => Some(false),
        StatutPea::Inconnu => None,
    };
    retenu(calcul, forcage)
}

pub fn pme_retenu(statut: StatutPme, forcage: Option<Forcage>) -> Retenu {
    let calcul = match statut {
        StatutPme::Declaree => Some(true),
        StatutPme::NonDeclaree => Some(false),
        StatutPme::Inconnu => None,
    };
    retenu(calcul, forcage)
}

/// Liste des SIIC (`catalogue/siic.toml`) : lignes `isin = "FR…"` ; tout le reste (commentaires, noms,
/// sources, dates) est ignoré. Un ISIN invalide fait rejeter le fichier entier.
pub fn lire_siic(texte: &str) -> Result<Vec<String>, String> {
    let mut isins = Vec::new();
    for (n, ligne) in texte.lines().enumerate() {
        let l = ligne.trim();
        let Some(reste) = l.strip_prefix("isin") else { continue };
        let Some(valeur) = reste.trim_start().strip_prefix('=') else { continue };
        let v = valeur.split('#').next().unwrap_or("").trim().trim_matches('"');
        if !isin_valide(v) {
            return Err(format!("Liste des SIIC, ligne {} : « {v} » n'est pas un ISIN valide.", n + 1));
        }
        if !isins.iter().any(|i| i == v) {
            isins.push(v.to_string());
        }
    }
    Ok(isins)
}

// ---------- Recherche locale ----------

/// Places de Paris d'abord, puis les autres.
fn rang_place(mic: &str) -> u8 {
    match mic {
        "XPAR" => 0,
        "ALXP" => 1,
        "XMLI" => 2,
        _ => 3,
    }
}

/// Recherche par nom, mnémonique ou ISIN, insensible aux accents et à la casse. Ordre : ISIN exact,
/// mnémonique exact, début du mnémonique, début du nom, début d'un mot du nom, nom contenant la recherche,
/// début de l'ISIN ; à égalité, places de Paris d'abord, puis ordre alphabétique.
pub fn rechercher<'a>(instruments: &'a [Instrument], requete: &str, limite: usize) -> Vec<&'a Instrument> {
    let q = normaliser(requete);
    if q.is_empty() {
        return Vec::new();
    }
    let qmaj = requete.trim().to_ascii_uppercase();
    let mut trouves: Vec<(u8, &Instrument, String)> = instruments
        .iter()
        .filter_map(|i| {
            let nom = normaliser(&i.nom);
            let ticker = normaliser(&i.ticker);
            let rang = if i.isin == qmaj {
                0
            } else if ticker == q {
                1
            } else if ticker.starts_with(&q) {
                2
            } else if nom.starts_with(&q) {
                3
            } else if nom.contains(&format!("_{q}")) {
                4
            } else if nom.contains(&q) {
                5
            } else if qmaj.len() >= 2 && i.isin.starts_with(&qmaj) {
                6
            } else {
                return None;
            };
            Some((rang, i, nom))
        })
        .collect();
    trouves
        .sort_by(|a, b| (a.0, rang_place(&a.1.mic), &a.2, &a.1.mic).cmp(&(b.0, rang_place(&b.1.mic), &b.2, &b.1.mic)));
    trouves.into_iter().take(limite).map(|(_, i, _)| i).collect()
}

// ---------- Synchronisation ----------

/// Compte rendu d'une mise à jour du référentiel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bilan {
    pub ajoutees: usize,
    pub modifiees: usize,
    /// Absentes du nouveau référentiel : marquées disparues, jamais supprimées.
    pub disparues: usize,
    /// Marquées disparues auparavant et de nouveau présentes.
    pub reapparues: usize,
}

/// `existants` : valeurs déjà enregistrées, avec leur état « disparue ».
pub fn bilan(existants: &[(Instrument, bool)], nouveaux: &[Instrument]) -> Bilan {
    let mut b = Bilan::default();
    for n in nouveaux {
        match existants.iter().find(|(e, _)| e.isin == n.isin && e.mic == n.mic) {
            None => b.ajoutees += 1,
            Some((e, disparue)) => {
                if *disparue {
                    b.reapparues += 1;
                } else if e != n {
                    b.modifiees += 1;
                }
            }
        }
    }
    b.disparues = existants
        .iter()
        .filter(|(e, disparue)| !disparue && !nouveaux.iter().any(|n| n.isin == e.isin && n.mic == e.mic))
        .count();
    b
}

// ---------- Séances d'Euronext ----------

fn plus_jours(d: Date, n: i64) -> Date {
    Date::depuis_jours_unix(d.jours_unix() + n)
}

/// Jour de la semaine : 0 = lundi … 6 = dimanche (le 01/01/1970 était un jeudi).
pub fn jour_semaine(d: Date) -> u8 {
    (d.jours_unix() + 3).rem_euclid(7) as u8
}

/// Dimanche de Pâques (calendrier grégorien, algorithme de Meeus).
pub fn paques(annee: i32) -> Date {
    let a = annee % 19;
    let b = annee / 100;
    let c = annee % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mois = (h + l - 7 * m + 114) / 31;
    let jour = (h + l - 7 * m + 114) % 31 + 1;
    Date::ymd(annee, mois as u8, jour as u8)
}

/// Jour de séance d'Euronext : ni week-end, ni jour férié fixe, ni Vendredi saint, ni lundi de Pâques.
pub fn est_seance(d: Date) -> bool {
    if jour_semaine(d) >= 5 || embarque::feries_euronext_fixes().contains(&(d.month(), d.day())) {
        return false;
    }
    let p = paques(d.year());
    d != plus_jours(p, -2) && d != plus_jours(p, 1)
}

/// Dernière séance terminée vue le jour `jour` : la séance du jour n'est pas encore close, on prend donc la
/// dernière séance strictement antérieure.
pub fn derniere_seance_close(jour: Date) -> Date {
    let mut d = plus_jours(jour, -1);
    while !est_seance(d) {
        d = plus_jours(d, -1);
    }
    d
}

/// Première date de l'historique à demander, ou `None` si l'historique est à jour (aucun appel réseau).
/// Sans historique : 5 ans, ou depuis l'achat le plus ancien s'il est antérieur.
pub fn debut_historique(dernier_connu: Option<Date>, plus_ancien_achat: Option<Date>, jour: Date) -> Option<Date> {
    match dernier_connu {
        Some(d) if d >= derniere_seance_close(jour) => None,
        Some(d) => Some(plus_jours(d, 1)),
        None => {
            let cinq_ans = jour.plus_annees(-5);
            Some(plus_ancien_achat.map_or(cinq_ans, |a| a.min(cinq_ans)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    fn inst(isin: &str, mic: &str, ticker: &str, nom: &str) -> Instrument {
        Instrument {
            isin: isin.into(),
            mic: mic.into(),
            ticker: ticker.into(),
            nom: nom.into(),
            marche: String::new(),
            devise: "EUR".into(),
        }
    }

    #[test]
    fn eligibilite_pea() {
        let siic = vec!["FR0010040865".to_string()]; // Gecina
        assert_eq!(statut_pea("FR0000120271", &siic), StatutPea::Probable); // TotalEnergies
        assert_eq!(statut_pea("FR0010040865", &siic), StatutPea::Non);
        assert_eq!(statut_pea("US0378331005", &siic), StatutPea::Non); // Apple
        assert_eq!(statut_pea("NL0000235190", &siic), StatutPea::Probable); // Airbus
        assert_eq!(statut_pea("FR0000120272", &siic), StatutPea::Inconnu); // clé fausse
    }

    #[test]
    fn eligibilite_pme_et_forcage() {
        let l = vec!["FR0004050250".to_string()];
        assert_eq!(statut_pme("FR0004050250", Some(&l)), StatutPme::Declaree);
        assert_eq!(statut_pme("FR0000120271", Some(&l)), StatutPme::NonDeclaree);
        assert_eq!(statut_pme("FR0004050250", None), StatutPme::Inconnu);
        // Le forçage prime sur le calcul, dans les deux sens.
        assert_eq!(pea_retenu(StatutPea::Non, Some(Forcage::Oui)), Retenu { eligible: Some(true), manuel: true });
        assert_eq!(pea_retenu(StatutPea::Probable, Some(Forcage::Non)), Retenu { eligible: Some(false), manuel: true });
        assert_eq!(pea_retenu(StatutPea::Inconnu, None), Retenu { eligible: None, manuel: false });
        assert_eq!(pme_retenu(StatutPme::Declaree, None), Retenu { eligible: Some(true), manuel: false });
        for c in ["probable", "non", "inconnu"] {
            assert_eq!(StatutPea::depuis_code(c).unwrap().code(), c);
        }
        for c in ["declaree", "non_declaree", "inconnu"] {
            assert_eq!(StatutPme::depuis_code(c).unwrap().code(), c);
        }
        assert_eq!(Forcage::depuis_code("oui"), Some(Forcage::Oui));
        assert_eq!(Forcage::depuis_code("peut-être"), None);
    }

    #[test]
    fn liste_des_siic() {
        let t = "# Liste\n[[siic]]\nnom = \"Gecina\"\nisin = \"FR0010040865\"  # vérifié\n\n[[siic]]\nisin=\"FR0000121964\"\n";
        assert_eq!(lire_siic(t).unwrap(), vec!["FR0010040865", "FR0000121964"]);
        assert!(lire_siic("isin = \"FR0010040866\"").unwrap_err().contains("ligne 1"));
        assert!(lire_siic("").unwrap().is_empty());
    }

    #[test]
    fn symboles_yahoo() {
        let i = inst("FR0000120271", "XPAR", "TTE", "TotalEnergies");
        assert_eq!(i.symbole_yahoo().as_deref(), Some("TTE.PA"));
        assert_eq!(i.identifiant_euronext(), "FR0000120271-XPAR");
        assert_eq!(symbole_yahoo("ALCJ", "ALXP").as_deref(), Some("ALCJ.PA"));
        assert_eq!(symbole_yahoo("ASML", "XAMS").as_deref(), Some("ASML.AS"));
        assert_eq!(symbole_yahoo("TTE", "XXXX"), None);
        assert_eq!(symbole_yahoo("T T", "XPAR"), None);
    }

    #[test]
    fn recherche() {
        let l = vec![
            inst("FR0000120271", "XPAR", "TTE", "TotalEnergies"),
            inst("NL0000235190", "XAMS", "AIR", "Airbus"),
            inst("NL0000235190", "XPAR", "AIR", "Airbus"),
            inst("FR0000120073", "XPAR", "AI", "Air Liquide"),
            inst("FR0004050250", "ALXP", "ALNEO", "Neovacs"),
            inst("FR0000130809", "XPAR", "GLE", "Société Générale"),
        ];
        let noms =
            |q: &str| rechercher(&l, q, 10).iter().map(|i| format!("{} {}", i.ticker, i.mic)).collect::<Vec<_>>();
        // Mnémonique exact d'abord, puis début de mnémonique ; Paris avant Amsterdam.
        assert_eq!(noms("ai"), vec!["AI XPAR", "AIR XPAR", "AIR XAMS"]);
        assert_eq!(noms("FR0000120271"), vec!["TTE XPAR"]);
        assert_eq!(noms("fr0000120271"), vec!["TTE XPAR"]);
        // Sans accent ni majuscule, début d'un mot du nom.
        assert_eq!(noms("generale"), vec!["GLE XPAR"]);
        assert_eq!(noms("société gén"), vec!["GLE XPAR"]);
        assert_eq!(noms("liquide"), vec!["AI XPAR"]);
        assert!(noms("  ").is_empty());
        assert_eq!(rechercher(&l, "a", 2).len(), 2);
    }

    #[test]
    fn bilan_de_synchronisation() {
        let tte = inst("FR0000120271", "XPAR", "TTE", "TotalEnergies");
        let air = inst("NL0000235190", "XPAR", "AIR", "Airbus");
        let ai = inst("FR0000120073", "XPAR", "AI", "Air Liquide");
        let neo = inst("FR0004050250", "ALXP", "ALNEO", "Neovacs");
        let mut air2 = air.clone();
        air2.nom = "Airbus SE".into();
        let existants = vec![(tte.clone(), false), (air, false), (ai, false), (neo.clone(), true)];
        // Airbus modifié, Air Liquide disparu, Neovacs réapparu, Airbus Amsterdam ajouté.
        let mut air_ams = air2.clone();
        air_ams.mic = "XAMS".into();
        let b = bilan(&existants, &[tte, air2, neo, air_ams]);
        assert_eq!(b, Bilan { ajoutees: 1, modifiees: 1, disparues: 1, reapparues: 1 });
    }

    #[test]
    fn seances() {
        assert_eq!(jour_semaine(d("2026-12-01")), 1); // mardi
        assert_eq!(paques(2026), d("2026-04-05"));
        assert_eq!(paques(2027), d("2027-03-28"));
        assert_eq!(paques(2024), d("2024-03-31"));
        assert!(!est_seance(d("2026-04-03"))); // Vendredi saint
        assert!(!est_seance(d("2026-04-06"))); // lundi de Pâques
        assert!(!est_seance(d("2026-12-25")) && !est_seance(d("2026-12-26")));
        assert!(!est_seance(d("2026-05-01")) && !est_seance(d("2027-01-01")));
        assert!(!est_seance(d("2026-11-28")) && !est_seance(d("2026-11-29"))); // week-end
        assert!(est_seance(d("2026-11-11")) && est_seance(d("2026-07-14"))); // fériés français, Euronext ouvert
                                                                             // Lundi : dernière séance close le vendredi ; mardi 07/04/2026 (après Pâques) : jeudi 02/04.
        assert_eq!(derniere_seance_close(d("2026-11-30")), d("2026-11-27"));
        assert_eq!(derniere_seance_close(d("2026-04-07")), d("2026-04-02"));
        assert_eq!(derniere_seance_close(d("2026-12-28")), d("2026-12-24"));
    }

    #[test]
    fn historique_incremental() {
        // À jour : aucun appel, en semaine, le week-end, après un jour férié, deux fois le même jour.
        assert_eq!(debut_historique(Some(d("2026-11-30")), None, d("2026-12-01")), None);
        assert_eq!(debut_historique(Some(d("2026-11-27")), None, d("2026-11-29")), None);
        assert_eq!(debut_historique(Some(d("2026-04-02")), None, d("2026-04-07")), None);
        assert_eq!(debut_historique(Some(d("2026-12-01")), None, d("2026-12-01")), None);
        // En retard : on reprend au lendemain du dernier cours connu.
        assert_eq!(debut_historique(Some(d("2026-11-25")), None, d("2026-12-01")), Some(d("2026-11-26")));
        // Sans historique : 5 ans, ou depuis l'achat le plus ancien s'il est antérieur.
        assert_eq!(debut_historique(None, None, d("2026-12-01")), Some(d("2021-12-01")));
        assert_eq!(debut_historique(None, Some(d("2019-03-04")), d("2026-12-01")), Some(d("2019-03-04")));
        assert_eq!(debut_historique(None, Some(d("2024-03-04")), d("2026-12-01")), Some(d("2021-12-01")));
    }
}

#[cfg(test)]
mod tests_catalogue {
    /// Le catalogue livré avec le dépôt doit toujours être lisible (ISIN valides).
    #[test]
    fn catalogue_siic_lisible() {
        let t = include_str!("../../../catalogue/siic.toml");
        let l = super::lire_siic(t).unwrap();
        assert!(l.len() >= 9);
    }
}
