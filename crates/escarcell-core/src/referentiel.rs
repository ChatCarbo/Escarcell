//! Référentiel des valeurs cotées sur Euronext (0.6) : identification par (ISIN, MIC), éligibilité
//! **indicative** au PEA et au PEA-PME, recherche locale, bilan d'une synchronisation, séances d'Euronext et
//! début de l'historique à télécharger. Sans réseau : la lecture des fichiers d'Euronext est faite à part.

use crate::date::Date;
use crate::identifiants::isin_valide;
use crate::import_csv::normaliser;
use crate::params::{embarque, PlaceEuronext};
use crate::price::Price;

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

/// Lit la liste Euronext des sociétés qui déclarent leur éligibilité au PEA-PME (classeur ou CSV, déjà
/// découpé en cellules). Les intitulés de colonnes pouvant changer, on retient toute cellule qui est un ISIN
/// valide. Moins de 10 ISIN : ce n'est pas la liste attendue, elle est rejetée.
pub fn lire_liste_pea_pme(cellules: &[Vec<String>]) -> Result<Vec<String>, String> {
    let mut isins: Vec<String> = Vec::new();
    for c in cellules.iter().flatten() {
        let v = c.trim().to_ascii_uppercase();
        if isin_valide(&v) && !isins.contains(&v) {
            isins.push(v);
        }
    }
    if isins.len() < 10 {
        return Err("Ce fichier ne ressemble pas à la liste PEA-PME d'Euronext (moins de 10 codes ISIN).".into());
    }
    isins.sort();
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

// ---------- Lecture des fichiers d'Euronext ----------

/// Résultat de la lecture de la liste des actions d'Euronext.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LectureReferentiel {
    pub instruments: Vec<Instrument>,
    /// Date du fichier (ligne « 01 Dec 2026 » sous l'en-tête), si elle est lisible.
    pub date: Option<Date>,
    /// Lignes ignorées : ISIN invalide.
    pub isin_invalides: usize,
    /// Lignes ignorées : cotation dans une autre devise que l'euro. Choix de périmètre d'€scarcell, qui ne
    /// gère pas les devises : ces titres peuvent pourtant être éligibles au PEA (siège dans l'EEE).
    pub hors_euro: usize,
    /// Lignes ignorées : marché non repris (cotations secondaires : Euronext Global Equity Market,
    /// EuroTLX, Trading After Hours…).
    pub hors_perimetre: usize,
}

const COLONNES_REFERENTIEL: [&str; 5] = ["Name", "ISIN", "Symbol", "Market", "Currency"];

fn place_du_marche(nom: &str) -> Option<&'static PlaceEuronext> {
    embarque::places_euronext().iter().find(|p| p.marche.eq_ignore_ascii_case(nom.trim()))
}

/// Marchés d'une ligne : « Euronext Paris, Brussels » désigne Euronext Paris et Euronext Brussels ;
/// « Euronext Growth Paris, Brussels », Euronext Growth Paris et Euronext Growth Brussels.
fn marches(champ: &str) -> Vec<String> {
    let mut parts = champ.split(',').map(str::trim).filter(|p| !p.is_empty());
    let Some(premier) = parts.next() else { return Vec::new() };
    let prefixe = premier.rsplit_once(' ').map_or("", |(debut, _)| debut);
    let mut res = vec![premier.to_string()];
    for p in parts {
        if p.contains(' ') || prefixe.is_empty() {
            res.push(p.to_string());
        } else {
            res.push(format!("{prefixe} {p}"));
        }
    }
    res
}

/// Date « 01 Dec 2026 ».
fn date_anglaise(s: &str) -> Option<Date> {
    let mut it = s.split_whitespace();
    let (j, m, a) = (it.next()?, it.next()?, it.next()?);
    let mois = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"]
        .iter()
        .position(|x| m.to_ascii_lowercase().starts_with(x))? as u8
        + 1;
    Date::new(a.parse().ok()?, mois, j.parse().ok()?).ok()
}

/// Lit la liste des actions exportée par Euronext (CSV séparé par `;`, en-tête `Name;ISIN;Symbol;Market;
/// Currency;…`, puis trois lignes de titre). Seuls le nom, l'ISIN, le mnémonique, le marché et la devise
/// sont lus ; les cours du fichier ne sont pas utilisés. Un en-tête inattendu fait rejeter tout le fichier.
/// Une ligne cotée sur plusieurs places donne une valeur par place ; une même (ISIN, MIC) n'est gardée
/// qu'une fois.
pub fn lire_referentiel_csv(texte: &str) -> Result<LectureReferentiel, String> {
    let texte = texte.strip_prefix('\u{feff}').unwrap_or(texte);
    let enr = crate::import_csv::lire_csv(texte, ';');
    let Some(entete) = enr.first() else { return Err("Le fichier est vide.".into()) };
    let pos: Vec<usize> = COLONNES_REFERENTIEL
        .iter()
        .map(|c| entete.champs.iter().position(|e| e.trim().eq_ignore_ascii_case(c)))
        .collect::<Option<_>>()
        .ok_or_else(|| {
            format!(
                "Ce fichier n'est pas la liste des actions d'Euronext : colonnes {} attendues en première ligne. \
                 Le référentiel actuel est conservé.",
                COLONNES_REFERENTIEL.join(", ")
            )
        })?;
    let mut lecture = LectureReferentiel::default();
    let minimum = pos.iter().max().copied().unwrap_or(0) + 1;
    for e in &enr[1..] {
        if e.champs.len() < minimum {
            // Lignes de titre : « European Equities », date, avertissement.
            if lecture.date.is_none() {
                lecture.date = e.champs.first().and_then(|c| date_anglaise(c));
            }
            continue;
        }
        let champ = |i: usize| e.champs[pos[i]].trim();
        let isin = champ(1).to_ascii_uppercase();
        if !isin_valide(&isin) {
            lecture.isin_invalides += 1;
            continue;
        }
        if !champ(4).eq_ignore_ascii_case("EUR") {
            lecture.hors_euro += 1;
            continue;
        }
        let places: Vec<&PlaceEuronext> = marches(champ(3)).iter().filter_map(|m| place_du_marche(m)).collect();
        if places.is_empty() {
            lecture.hors_perimetre += 1;
            continue;
        }
        for p in places {
            if lecture.instruments.iter().any(|i| i.isin == isin && i.mic == p.mic) {
                continue;
            }
            lecture.instruments.push(Instrument {
                isin: isin.clone(),
                mic: p.mic.to_string(),
                ticker: champ(2).to_string(),
                nom: champ(0).to_string(),
                marche: p.marche.to_string(),
                devise: "EUR".into(),
            });
        }
    }
    if lecture.instruments.is_empty() {
        return Err(
            "Aucune action cotée en euros n'a été trouvée dans ce fichier. Le référentiel actuel est conservé.".into(),
        );
    }
    Ok(lecture)
}

/// Séance de l'historique des cours. Prix en millionièmes, lus sans passer par un nombre à virgule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seance {
    pub date: Date,
    pub ouverture: Option<Price>,
    pub haut: Option<Price>,
    pub bas: Option<Price>,
    pub cloture: Price,
    pub volume: Option<i64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColHisto {
    Date,
    Ouverture,
    Haut,
    Bas,
    Cloture,
    Dernier,
    Volume,
}

fn colonne_historique(entete: &str) -> Option<ColHisto> {
    Some(match normaliser(entete).as_str() {
        "date" => ColHisto::Date,
        "open" | "ouverture" => ColHisto::Ouverture,
        "high" | "haut" | "plus_haut" => ColHisto::Haut,
        "low" | "bas" | "plus_bas" => ColHisto::Bas,
        "close" | "clot" | "cloture" => ColHisto::Cloture,
        "last" | "dernier" => ColHisto::Dernier,
        "volume" | "vol" | "number_of_shares" | "nombre_de_titres" => ColHisto::Volume,
        _ => return None,
    })
}

/// Séparateur décimal d'une valeur : point (CSV d'Euronext demandé avec `decimal_separator=.`), ou virgule
/// pour une valeur qui n'a qu'une virgule (cellule de classeur convertie en texte par l'application).
fn decimale(v: &str) -> crate::import_csv::Decimale {
    if v.contains(',') && !v.contains('.') {
        crate::import_csv::Decimale::Virgule
    } else {
        crate::import_csv::Decimale::Point
    }
}

/// Lit un historique de cours d'Euronext, déjà découpé en cellules (CSV de téléchargement complet :
/// `Date;Open;High;Low;Last;Close;Number of Shares;Turnover`, ou tableau de la page d'une valeur :
/// `Date, Ouverture, Haut, Bas, Clot., Vol.`). Les lignes de titre avant l'en-tête sont ignorées. Dates
/// `JJ/MM/AAAA`, point décimal (virgule acceptée pour une cellule de classeur). Sans en-tête reconnu (date et clôture), toute la réponse est rejetée ;
/// une ligne illisible aussi, pour ne jamais enregistrer un historique faux. Rendu trié par date, sans doublon.
pub fn lire_historique(cellules: &[Vec<String>]) -> Result<Vec<Seance>, String> {
    let rejet = |m: String| format!("Historique Euronext rejeté : {m}");
    let (debut, cols) = cellules
        .iter()
        .enumerate()
        .take(20)
        .find_map(|(n, l)| {
            let cols: Vec<Option<ColHisto>> = l.iter().map(|c| colonne_historique(c)).collect();
            let a = |c: ColHisto| cols.contains(&Some(c));
            (a(ColHisto::Date) && (a(ColHisto::Cloture) || a(ColHisto::Dernier))).then_some((n + 1, cols))
        })
        .ok_or_else(|| rejet("en-tête inattendu (colonnes Date et Close attendues).".into()))?;
    let idx = |c: ColHisto| cols.iter().position(|x| *x == Some(c));
    let i_cloture = idx(ColHisto::Cloture).or(idx(ColHisto::Dernier)).unwrap_or(0);
    let prix = |l: &Vec<String>, i: Option<usize>, n: usize| -> Result<Option<Price>, String> {
        let Some(i) = i else { return Ok(None) };
        let brut = l.get(i).map_or("", |s| s.trim());
        match crate::import_csv::lire_nombre(brut, decimale(brut), 6) {
            Ok(Some(v)) if v > 0 => Ok(Some(Price::from_micro(v))),
            Ok(_) => Ok(None),
            Err(e) => Err(rejet(format!("ligne {n} : {e}."))),
        }
    };
    let mut res: Vec<Seance> = Vec::new();
    for (k, l) in cellules.iter().enumerate().skip(debut) {
        let n = k + 1;
        let date_txt = idx(ColHisto::Date).and_then(|i| l.get(i)).map_or("", |s| s.trim());
        if date_txt.is_empty() && l.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let date = crate::import_csv::lire_date(date_txt)
            .ok_or_else(|| rejet(format!("ligne {n} : date « {date_txt} » illisible.")))?;
        let cloture = prix(l, Some(i_cloture), n)?
            .ok_or_else(|| rejet(format!("ligne {n} : cours de clôture manquant ou nul.")))?;
        let volume = match idx(ColHisto::Volume).and_then(|i| l.get(i)).map(|s| s.trim()) {
            None | Some("") => None,
            Some(v) => Some(
                crate::import_csv::lire_nombre(v, decimale(v), 0)
                    .map_err(|e| rejet(format!("ligne {n} : {e}.")))?
                    .unwrap_or(0),
            ),
        };
        res.push(Seance {
            date,
            ouverture: prix(l, idx(ColHisto::Ouverture), n)?,
            haut: prix(l, idx(ColHisto::Haut), n)?,
            bas: prix(l, idx(ColHisto::Bas), n)?,
            cloture,
            volume,
        });
    }
    res.sort_by_key(|s| s.date);
    res.dedup_by_key(|s| s.date);
    Ok(res)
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

    // Fichier d'exemple écrit à la main, au format de la liste d'Euronext (aucune donnée réelle reprise).
    const LISTE: &str = "\u{feff}Name;ISIN;Symbol;Market;Currency;\"Open Price\";\"High Price\";\"low Price\";\"last Price\";\"last Trade MIC Time\";\"Time Zone\";Volume;Turnover;\"Closing Price\";\"Closing Price DateTime\"\n\"European Equities\"\n\"01 Dec 2026\"\n\"All datapoints provided as of end of last active trading day.\"\nALPHA;FR0000120271;ALP;\"Euronext Paris, Brussels\";EUR;1;1;1;1;\"01/12/2026 17:35\";CET;1;1;1;01/12/2026\nALPHA;FR0000120271;2ALP;\"Trading After Hours\";EUR;1;1;1;1;x;CET;1;1;1;01/12/2026\nBETA;FR0004050250;ALBET;\"Euronext Growth Paris\";EUR;1;1;1;1;x;CET;1;1;1;01/12/2026\nGAMMA;NO0010955917;GAM;\"Oslo Børs\";NOK;1;1;1;1;x;CET;1;1;1;01/12/2026\nDELTA;FR0000120272;DEL;\"Euronext Paris\";EUR;1;1;1;1;x;CET;1;1;1;01/12/2026\nEPSILON;IT0005395071;EPS;\"Euronext Milan\";EUR;1;1;1;1;x;CET;1;1;1;01/12/2026\nALPHA;FR0000120271;ALP;\"Euronext Paris\";EUR;1;1;1;1;x;CET;1;1;1;01/12/2026\n";

    #[test]
    fn lecture_de_la_liste() {
        let l = lire_referentiel_csv(LISTE).unwrap();
        let cles: Vec<String> = l.instruments.iter().map(|i| format!("{} {} {}", i.ticker, i.mic, i.isin)).collect();
        // Une ligne cotée à Paris et à Bruxelles donne deux valeurs ; pas de doublon (ISIN, MIC).
        assert_eq!(
            cles,
            vec!["ALP XPAR FR0000120271", "ALP XBRU FR0000120271", "ALBET ALXP FR0004050250", "EPS MTAA IT0005395071"]
        );
        assert_eq!(l.date, Some(d("2026-12-01")));
        assert_eq!((l.isin_invalides, l.hors_euro, l.hors_perimetre), (1, 1, 1));
        assert_eq!(l.instruments[2].symbole_yahoo().as_deref(), Some("ALBET.PA"));
        assert_eq!(l.instruments[3].symbole_yahoo().as_deref(), Some("EPS.MI"));
    }

    #[test]
    fn liste_rejetee() {
        assert!(lire_referentiel_csv("Nom;ISIN;Symbole\nA;FR0000120271;A\n").unwrap_err().contains("conservé"));
        assert!(lire_referentiel_csv("").is_err());
        let sans_euro = "Name;ISIN;Symbol;Market;Currency\nG;NO0010955917;G;Oslo Børs;NOK\n";
        assert!(lire_referentiel_csv(sans_euro).is_err());
    }

    #[test]
    fn marches_multiples() {
        assert_eq!(
            marches("Euronext Paris, Amsterdam, Brussels"),
            vec!["Euronext Paris", "Euronext Amsterdam", "Euronext Brussels"]
        );
        assert_eq!(
            marches("Euronext Growth Paris, Brussels"),
            vec!["Euronext Growth Paris", "Euronext Growth Brussels"]
        );
        assert_eq!(marches("Oslo Børs"), vec!["Oslo Børs"]);
        assert!(marches("").is_empty());
    }

    fn cellules(t: &str, sep: char) -> Vec<Vec<String>> {
        t.lines().map(|l| l.split(sep).map(str::to_string).collect()).collect()
    }

    #[test]
    fn historique_csv_complet() {
        let t = "\"Historical Data\"\nFR0004050250\n\nDate;Open;High;Low;Last;Close;Number of Shares;Turnover\n02/12/2026;39.85;40.05;39.5;39.75;39.7512;3678;146000.5\n01/12/2026;40.4;40.85;39.55;39.85;39.85;6322;251000\n";
        let h = lire_historique(&cellules(t, ';')).unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].date, d("2026-12-01")); // trié par date
                                                // Prix à 4 décimales lus sans perte ; la clôture est préférée au dernier cours.
        assert_eq!(h[1].cloture, Price::from_micro(39_751_200));
        assert_eq!(h[1].ouverture, Some(Price::from_micro(39_850_000)));
        assert_eq!(h[1].volume, Some(3678));
    }

    #[test]
    fn historique_tableau_de_la_page() {
        // Tableau de la page d'une valeur, en français (feuille Excel convertie en texte par l'application).
        let t = "X Historical price,,,,,\nDate,Ouverture,Haut,Bas,Clot.,Vol.\n01/12/2026,39.85,40.05,39.5,39.75,3678\n30/11/2026,40.4,40.85,39.55,39.85,6322\n,,,,,\n";
        let h = lire_historique(&cellules(t, ',')).unwrap();
        assert_eq!(h.iter().map(|s| s.date).collect::<Vec<_>>(), vec![d("2026-11-30"), d("2026-12-01")]);
        assert_eq!(h[1].bas, Some(Price::from_micro(39_500_000)));
        // Cellules d'un classeur converties en texte avec une virgule décimale.
        let t = "Date;Ouverture;Haut;Bas;Clot.;Vol.\n01/12/2026;39,85;40,05;39,5;39,75;3678\n";
        assert_eq!(lire_historique(&cellules(t, ';')).unwrap()[0].cloture, Price::from_micro(39_750_000));
    }

    #[test]
    fn historique_rejete() {
        assert!(lire_historique(&cellules("Jour;Prix\n01/12/2026;3\n", ';')).unwrap_err().contains("en-tête"));
        assert!(lire_historique(&cellules("Date;Close\n2026-13-45;3\n", ';')).unwrap_err().contains("ligne 2"));
        assert!(lire_historique(&cellules("Date;Close\n01/12/2026;abc\n", ';')).is_err());
        assert!(lire_historique(&cellules("Date;Close\n01/12/2026;0\n", ';')).unwrap_err().contains("clôture"));
        // Clôture seule (historique incomplet) acceptée, sans OHLC.
        let h = lire_historique(&cellules("Date;Last\n01/12/2026;3.5\n", ';')).unwrap();
        assert_eq!((h[0].cloture, h[0].ouverture), (Price::from_micro(3_500_000), None));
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
    fn liste_pea_pme() {
        let isins = [
            "FR0004050250",
            "FR0013341781",
            "FR0000120271",
            "FR0000120073",
            "NL0000235190",
            "FR0000130809",
            "FR0010040865",
            "FR0000121964",
            "FR0000064578",
            "FR0000035081",
        ];
        let mut l: Vec<Vec<String>> = vec![vec!["Liste des sociétés".into()], vec!["Nom".into(), "Code ISIN".into()]];
        l.extend(isins.iter().map(|i| vec![format!("Société {i}"), format!(" {} ", i.to_lowercase())]));
        l.push(vec!["X".into(), "FR0004050250".into()]); // doublon
        let r = lire_liste_pea_pme(&l).unwrap();
        assert_eq!(r.len(), 10);
        assert!(r.contains(&"FR0004050250".to_string()));
        assert!(lire_liste_pea_pme(&l[..5]).unwrap_err().contains("moins de 10"));
        assert_eq!(statut_pme("FR0004050250", Some(&r)), StatutPme::Declaree);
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
