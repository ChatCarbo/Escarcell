//! Mode démo (0.6.5) : données fictives, générées de façon déterministe.
//!
//! `generer_demo(graine)` rend toujours le même jeu de données pour une version donnée (date de fin fixe :
//! tests et captures d'écran). L'application appelle `generer_demo_au(graine, aujourd_hui)` pour que les
//! cours s'arrêtent au jour de la démo : même graine et même date, même jeu de données.
//!
//! Tout est inventé : sociétés et fonds au nom visiblement fictif (« Démo … »), mnémoniques `DEMO1`…,
//! ISIN au préfixe réservé `ZZDEMO` (avec une clé de contrôle valide), refusés hors de la base de démo.
//! Les données respectent les règles du cœur : plafonds et quinzaines des livrets, plafonds du PEA et du
//! PEA-PME, cours toujours positifs.

use crate::analyse::Bougie;
use crate::identifiants::isin_valide;
use crate::livret::{controler, Mouvement};
use crate::params::embarque;
use crate::price::Price;
use crate::ratios::Exercice;
use crate::{Date, Money};

/// Préfixe des ISIN de démo : ZZ n'est attribué à aucun pays (code réservé à un usage privé).
pub const PREFIXE_ISIN: &str = "ZZDEMO";
/// Graine utilisée par l'application.
pub const GRAINE: u64 = 2026;
/// Date de fin du jeu de données de référence (`generer_demo`) : 27 novembre 2026.
pub fn fin_reference() -> Date {
    Date::ymd(2026, 11, 27)
}
/// Nombre de valeurs du mini-référentiel.
pub const NB_VALEURS: usize = 30;
/// Années de cours générés.
const ANNEES_COURS: i32 = 5;

/// ISIN de démo réservé ?
pub fn est_isin_demo(isin: &str) -> bool {
    isin.starts_with(PREFIXE_ISIN)
}

/// ISIN de la valeur de démo n° `numero` (1 à 99 999), clé de contrôle comprise.
pub fn isin_demo(numero: usize) -> String {
    let corps = format!("{PREFIXE_ISIN}{numero:05}");
    (0..10).map(|c| format!("{corps}{c}")).find(|i| isin_valide(i)).expect("une clé de contrôle existe toujours")
}

/// Mnémonique et symbole de cotation de la valeur n° `numero`.
pub fn mnemonique_demo(numero: usize) -> String {
    format!("DEMO{numero}")
}
pub fn symbole_demo(numero: usize) -> String {
    format!("DEMO{numero}.PA")
}
/// Numéro d'une valeur de démo d'après son symbole (`DEMO7.PA` → 7).
pub fn numero_du_symbole(symbole: &str) -> Option<usize> {
    let n: usize = symbole.strip_prefix("DEMO")?.strip_suffix(".PA")?.parse().ok()?;
    (1..=NB_VALEURS).contains(&n).then_some(n)
}

// ---------- Générateur pseudo-aléatoire déterministe (SplitMix64) ----------

struct Alea(u64);

impl Alea {
    fn new(graine: u64) -> Self {
        Alea(graine)
    }
    fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Entier dans [min, max].
    fn entre(&mut self, min: i64, max: i64) -> i64 {
        min + (self.suivant() % (max - min + 1) as u64) as i64
    }
}

// ---------- Valeurs fictives ----------

/// Description d'une valeur de démo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValeurDemo {
    pub numero: usize,
    pub isin: String,
    pub mnemonique: String,
    pub symbole: String,
    pub nom: String,
    pub etf: bool,
    pub secteur: Option<&'static str>,
    pub industrie: Option<&'static str>,
    /// Place : XPAR (Euronext Paris) ou ALXP (Euronext Growth).
    pub mic: &'static str,
    /// Déclarée éligible au PEA-PME.
    pub pme: bool,
    /// Rendement visé du dividende, en millionièmes (0 : pas de dividende).
    rendement_micro: i64,
    /// Volatilité quotidienne, en millionièmes.
    volatilite_micro: i64,
    depart_micro: i64,
}

/// (nom, ETF, secteur, industrie, place, PEA-PME, cours de départ en centimes, rendement en dix-millièmes)
type Fiche = (&'static str, bool, Option<&'static str>, Option<&'static str>, &'static str, bool, i64, i64);

const VALEURS: [Fiche; NB_VALEURS] = [
    // PEA (lignes 1 à 8)
    ("Démo Industrie SA", false, Some("Industrie"), Some("Machines industrielles"), "XPAR", false, 8_500, 320),
    ("Démo Énergie SA", false, Some("Énergie"), Some("Énergies intégrées"), "XPAR", false, 5_200, 520),
    ("Démo Santé SA", false, Some("Santé"), Some("Laboratoires"), "XPAR", false, 9_800, 240),
    ("Démo Luxe SA", false, Some("Consommation cyclique"), Some("Maroquinerie"), "XPAR", false, 42_000, 180),
    ("Démo Banque SA", false, Some("Services financiers"), Some("Banques"), "XPAR", false, 6_100, 610),
    (
        "Démo Télécom SA",
        false,
        Some("Services de communication"),
        Some("Télécommunications"),
        "XPAR",
        false,
        1_450,
        450,
    ),
    ("Démo Monde ETF", true, None, None, "XPAR", false, 38_000, 0),
    ("Démo Europe ETF", true, None, None, "XPAR", false, 2_400, 0),
    // PEA-PME (lignes 9 à 11)
    ("Démo Robotique PME", false, Some("Industrie"), Some("Automatismes"), "ALXP", true, 1_250, 0),
    ("Démo Biotech PME", false, Some("Santé"), Some("Biotechnologies"), "ALXP", true, 860, 0),
    ("Démo Logiciels PME", false, Some("Technologie"), Some("Logiciels"), "ALXP", true, 2_300, 150),
    // Liste de surveillance (12 à 14), puis le reste du référentiel
    ("Démo Chimie SA", false, Some("Matériaux de base"), Some("Chimie de spécialité"), "XPAR", false, 7_400, 290),
    ("Démo Transports SA", false, Some("Industrie"), Some("Transport ferroviaire"), "XPAR", false, 3_100, 340),
    ("Démo Eau SA", false, Some("Services aux collectivités"), Some("Eau et environnement"), "XPAR", false, 2_800, 420),
    ("Démo Assurances SA", false, Some("Services financiers"), Some("Assurance"), "XPAR", false, 3_600, 580),
    ("Démo Ciment SA", false, Some("Matériaux de base"), Some("Matériaux de construction"), "XPAR", false, 9_100, 360),
    (
        "Démo Distribution SA",
        false,
        Some("Consommation de base"),
        Some("Grande distribution"),
        "XPAR",
        false,
        1_900,
        470,
    ),
    ("Démo Aéro SA", false, Some("Industrie"), Some("Aéronautique"), "XPAR", false, 15_300, 140),
    ("Démo Médias SA", false, Some("Services de communication"), Some("Médias"), "XPAR", false, 1_100, 390),
    ("Démo Immobilier SA", false, Some("Immobilier"), Some("Bureaux"), "XPAR", false, 4_700, 640),
    ("Démo Semi-conducteurs SA", false, Some("Technologie"), Some("Semi-conducteurs"), "XPAR", false, 11_800, 60),
    (
        "Démo Agroalimentaire SA",
        false,
        Some("Consommation de base"),
        Some("Produits laitiers"),
        "XPAR",
        false,
        6_400,
        300,
    ),
    ("Démo Automobile SA", false, Some("Consommation cyclique"), Some("Constructeurs"), "XPAR", false, 2_700, 550),
    ("Démo Services PME", false, Some("Industrie"), Some("Services aux entreprises"), "ALXP", true, 1_700, 200),
    ("Démo Hydrogène PME", false, Some("Énergie"), Some("Énergies nouvelles"), "ALXP", true, 540, 0),
    ("Démo Jeux PME", false, Some("Services de communication"), Some("Jeux vidéo"), "ALXP", true, 980, 0),
    ("Démo Dividendes ETF", true, None, None, "XPAR", false, 2_150, 0),
    ("Démo Émergents ETF", true, None, None, "XPAR", false, 2_900, 0),
    ("Démo Hôtellerie SA", false, Some("Consommation cyclique"), Some("Hôtels"), "XPAR", false, 4_300, 260),
    ("Démo Défense SA", false, Some("Industrie"), Some("Défense"), "XPAR", false, 18_900, 120),
];

/// Les 30 valeurs du mini-référentiel.
pub fn valeurs() -> Vec<ValeurDemo> {
    VALEURS
        .iter()
        .enumerate()
        .map(|(i, &(nom, etf, secteur, industrie, mic, pme, cents, rdt))| {
            let numero = i + 1;
            ValeurDemo {
                numero,
                isin: isin_demo(numero),
                mnemonique: mnemonique_demo(numero),
                symbole: symbole_demo(numero),
                nom: nom.to_string(),
                etf,
                secteur,
                industrie,
                mic,
                pme,
                rendement_micro: rdt * 100,
                volatilite_micro: if etf {
                    8_000
                } else if mic == "ALXP" {
                    22_000
                } else {
                    14_000
                },
                depart_micro: cents * 10_000,
            }
        })
        .collect()
}

// ---------- Cours ----------

/// Séances (jours ouvrés, du lundi au vendredi) des `ANNEES_COURS` années qui finissent à `fin`.
fn seances(fin: Date) -> Vec<Date> {
    let debut = fin.plus_annees(-ANNEES_COURS).jours_unix();
    (debut..=fin.jours_unix())
        .filter(|j| (j + 3).rem_euclid(7) < 5) // le 1er janvier 1970 était un jeudi
        .map(Date::depuis_jours_unix)
        .collect()
}

/// Arrondi au centime (10 000 millionièmes).
fn au_centime(micro: i64) -> i64 {
    (micro + 5_000).div_euclid(10_000) * 10_000
}

/// Cours journaliers (en millionièmes d'euro, arrondis au centime) : marche aléatoire déterministe, bornée
/// entre le cinquième et le quintuple du cours de départ, jamais négative.
/// Rend (date, ouverture, haut, bas, clôture, volume).
fn cours_journaliers(graine: u64, fin: Date, v: &ValeurDemo) -> Vec<(Date, i64, i64, i64, i64, i64)> {
    let mut a = Alea::new(graine ^ (v.numero as u64).wrapping_mul(0xA24B_AED4_963E_E407));
    let (min, max) = (v.depart_micro / 5, v.depart_micro * 5);
    let derive = a.entre(-100, 450); // tendance propre à chaque valeur, en millionièmes par séance
    let mut cloture = v.depart_micro;
    seances(fin)
        .into_iter()
        .map(|d| {
            let ouverture = au_centime(cloture + cloture * a.entre(-3_000, 3_000) / 1_000_000).clamp(min, max);
            let r = a.entre(-v.volatilite_micro, v.volatilite_micro) + derive;
            cloture = au_centime(ouverture + (ouverture as i128 * r as i128 / 1_000_000) as i64).clamp(min, max);
            let haut = au_centime(ouverture.max(cloture) * (1_000_000 + a.entre(0, 8_000)) / 1_000_000);
            let bas = au_centime(ouverture.min(cloture) * (1_000_000 - a.entre(0, 8_000)) / 1_000_000).max(10_000);
            let volume = a.entre(20_000, 400_000) * if v.mic == "ALXP" { 1 } else { 10 };
            (d, ouverture, haut.max(ouverture).max(cloture), bas.min(ouverture).min(cloture), cloture, volume)
        })
        .collect()
}

/// Bougies d'une valeur de démo, pour la courbe et l'analyse technique (aucun appel réseau).
pub fn bougies(graine: u64, fin: Date, numero: usize) -> Vec<Bougie> {
    let Some(v) = valeurs().into_iter().find(|v| v.numero == numero) else { return Vec::new() };
    cours_journaliers(graine, fin, &v)
        .into_iter()
        .map(|(d, o, h, b, c, vol)| Bougie {
            t: d.jours_unix() * 86_400 + 9 * 3_600,
            ouverture: o as f64 / 1e6,
            haut: h as f64 / 1e6,
            bas: b as f64 / 1e6,
            cloture: c as f64 / 1e6,
            volume: vol as f64,
        })
        .collect()
}

/// Dernière clôture à la date `d` ou avant.
fn cloture_au(cours: &[(Date, i64, i64, i64, i64, i64)], d: Date) -> Option<i64> {
    cours.iter().take_while(|c| c.0 <= d).last().map(|c| c.4)
}

// ---------- Jeu de données ----------

#[derive(Clone, Debug, PartialEq)]
pub struct LivretDemo {
    /// LIVRET_A, LDDS ou LEP.
    pub type_: &'static str,
    pub ouverture: Date,
    pub mouvements: Vec<Mouvement>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LigneDemo {
    pub numero: usize,
    /// PEA ou PEA_PME.
    pub enveloppe: &'static str,
    pub achat: Date,
    pub quantite_micro: i64,
    pub pru_micro: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoursDemo {
    pub numero: usize,
    pub dernier_micro: i64,
    /// Clôture de la séance précédente (variation du jour).
    pub precedent_micro: i64,
    pub date: Date,
    pub un_an_micro: Option<i64>,
    /// Dividendes détachés : (date, montant par action en millionièmes).
    pub dividendes: Vec<(Date, i64)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CritereDemo {
    pub nom: &'static str,
    pub portee: &'static str,
    pub mesure: &'static str,
    pub operateur: &'static str,
    pub seuil: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Demo {
    pub graine: u64,
    pub fin: Date,
    pub livrets: Vec<LivretDemo>,
    pub valeurs: Vec<ValeurDemo>,
    pub lignes: Vec<LigneDemo>,
    pub cours: Vec<CoursDemo>,
    /// Versements bruts et ouverture de chaque plan.
    pub versements_pea: Money,
    pub ouverture_pea: Date,
    pub versements_pme: Money,
    pub ouverture_pme: Date,
    /// Relevés de valeur de fin de mois : (date, PEA ou PEA_PME, valeur).
    pub valorisations: Vec<(Date, &'static str, Money)>,
    /// Données fondamentales de deux valeurs : (numéro, exercices).
    pub fondamentaux: Vec<(usize, Vec<Exercice>)>,
    pub criteres: Vec<CritereDemo>,
    /// Numéros des valeurs de la liste de surveillance.
    pub surveillance: Vec<usize>,
}

/// Jeu de données de référence (date de fin fixe).
pub fn generer_demo(graine: u64) -> Demo {
    generer_demo_au(graine, fin_reference())
}

/// Premier jour ouvré à partir de `d`.
fn ouvre(d: Date) -> Date {
    let mut j = d.jours_unix();
    while (j + 3).rem_euclid(7) >= 5 {
        j += 1;
    }
    Date::depuis_jours_unix(j)
}

/// Livrets : 3 ans d'opérations. Versements avant le 15 ou la fin du mois, retraits le 1er ou le 16 : chaque
/// euro rapporte au plus tôt et ne perd pas de quinzaine. Toute opération qui dépasserait le plafond ou le
/// solde est écartée (contrôle du cœur, comme pour une saisie).
fn livrets(a: &mut Alea, fin: Date) -> Vec<LivretDemo> {
    let debut = fin.plus_annees(-3).max(embarque::debut());
    let premier = Date::ymd(debut.year(), debut.month(), 14);
    let mut res = Vec::new();
    for (type_, initial, mensuel, retrait) in
        [("LIVRET_A", 9_000, 150, 800), ("LDDS", 4_000, 100, 0), ("LEP", 3_000, 120, 0)]
    {
        let p = match type_ {
            "LDDS" => embarque::ldds(),
            "LEP" => embarque::lep(),
            _ => embarque::livret_a(),
        };
        let mut mvts = vec![Mouvement::depot(premier, Money::from_euros(initial))];
        for mois in 1.. {
            let d = premier.plus_mois(mois);
            if d > fin {
                break;
            }
            let mut candidats = vec![Mouvement::depot(d, Money::from_euros(mensuel + a.entre(0, 2) * 50))];
            if retrait > 0 && mois % 7 == 0 {
                // Le 16 : la quinzaine du 1er au 15 est acquise.
                let le16 = Date::ymd(d.year(), d.month(), 16);
                if le16 <= fin {
                    candidats.push(Mouvement::retrait(le16, Money::from_euros(retrait + a.entre(0, 4) * 100)));
                }
            }
            for m in candidats {
                mvts.push(m);
                if !controler(&mvts, &p.taux, p.plafond).unwrap_or_default().is_empty() {
                    mvts.pop();
                }
            }
        }
        res.push(LivretDemo { type_, ouverture: premier, mouvements: mvts });
    }
    res
}

pub fn generer_demo_au(graine: u64, fin: Date) -> Demo {
    let mut a = Alea::new(graine);
    let valeurs = valeurs();
    let livrets = livrets(&mut a, fin);

    // Cours, dividendes et cours d'il y a un an de toutes les valeurs.
    let journaliers: Vec<_> = valeurs.iter().map(|v| cours_journaliers(graine, fin, v)).collect();
    let mut cours = Vec::new();
    for (v, c) in valeurs.iter().zip(&journaliers) {
        let dernier = c.last().expect("cinq ans de séances");
        let un_an = cloture_au(c, fin.plus_annees(-1));
        let mut dividendes = Vec::new();
        if v.rendement_micro > 0 {
            for annee in (fin.year() - ANNEES_COURS + 1)..=fin.year() {
                let d = ouvre(Date::ymd(annee, 5, 18 + (v.numero % 8) as u8));
                if d > fin {
                    continue;
                }
                let base = cloture_au(c, d).unwrap_or(v.depart_micro);
                // Dividende annuel (versé en une fois) : rendement visé sur le cours du jour, au centime.
                dividendes
                    .push((d, au_centime((base as i128 * v.rendement_micro as i128 / 1_000_000) as i64).max(10_000)));
            }
        }
        cours.push(CoursDemo {
            numero: v.numero,
            dernier_micro: dernier.4,
            precedent_micro: c[c.len() - 2].4,
            date: dernier.0,
            un_an_micro: un_an,
            dividendes,
        });
    }

    // Lignes : 8 dans le PEA, 3 dans le PEA-PME, achetées il y a 1 à 3 ans, frais de 0,5 % compris dans le PRU.
    let mut lignes = Vec::new();
    for numero in 1..=11 {
        let enveloppe = if numero <= 8 { "PEA" } else { "PEA_PME" };
        let achat = ouvre(fin.plus_mois(-(a.entre(12, 36) as i32)));
        let prix = cloture_au(&journaliers[numero - 1], achat).unwrap_or(valeurs[numero - 1].depart_micro);
        let cible = if enveloppe == "PEA" { a.entre(3_000, 9_000) } else { a.entre(2_000, 5_000) } * 1_000_000; // euros
        let titres = (cible / prix).max(1); // nombre entier de titres
        lignes.push(LigneDemo {
            numero,
            enveloppe,
            achat,
            quantite_micro: titres * 1_000_000,
            pru_micro: prix + prix * 5_000 / 1_000_000,
        });
    }
    let investi = |env: &str| -> Money {
        lignes
            .iter()
            .filter(|l| l.enveloppe == env)
            .fold(Money::ZERO, |s, l| s + Price::from_micro(l.pru_micro).valeur(l.quantite_micro))
    };
    let ouverture = |env: &str| -> Date {
        lignes.iter().filter(|l| l.enveloppe == env).map(|l| l.achat).min().expect("lignes").plus_mois(-1)
    };
    // Versements bruts : l'investi plus un peu de liquidités.
    let versements_pea = Money::from_euros((investi("PEA").cents() / 100 / 1_000 + 2) * 1_000);
    let versements_pme = Money::from_euros((investi("PEA_PME").cents() / 100 / 1_000 + 1) * 1_000);
    let (ouverture_pea, ouverture_pme) = (ouverture("PEA"), ouverture("PEA_PME"));

    // Relevés de fin de mois : lignes détenues à la date × clôture du jour, depuis l'ouverture de chaque plan.
    let mut valorisations = Vec::new();
    for (env, ouv) in [("PEA", ouverture_pea), ("PEA_PME", ouverture_pme)] {
        let mut m = Date::ymd(ouv.year(), ouv.month(), 1).plus_mois(1);
        while m <= fin {
            let fin_mois = Date::depuis_jours_unix(m.jours_unix() - 1);
            let valeur = lignes
                .iter()
                .filter(|l| l.enveloppe == env && l.achat <= fin_mois)
                .filter_map(|l| {
                    cloture_au(&journaliers[l.numero - 1], fin_mois)
                        .map(|c| Price::from_micro(c).valeur(l.quantite_micro))
                })
                .fold(Money::ZERO, |s, x| s + x);
            if valeur > Money::ZERO {
                valorisations.push((fin_mois, env, valeur));
            }
            m = m.plus_mois(1);
        }
    }

    // Données fondamentales : une valeur détenue (1) et une valeur surveillée (12), 5 exercices.
    let fondamentaux = [1usize, 12]
        .into_iter()
        .map(|numero| {
            let mut ca: i64 = a.entre(800, 3_000) * 1_000_000;
            let actions: i64 = a.entre(40, 160) * 1_000_000;
            let exercices = (fin.year() - 5..fin.year())
                .map(|annee| {
                    ca = ca * (1_000 + a.entre(-20, 90)) / 1_000;
                    let ebitda = ca * a.entre(160, 220) / 1_000;
                    let rop = ca * a.entre(100, 140) / 1_000;
                    let net = rop * a.entre(600, 720) / 1_000;
                    let dpa = au_centime((net as i128 * 450_000 / actions as i128) as i64);
                    Exercice {
                        annee,
                        devise: "EUR".into(),
                        chiffre_affaires: Some(ca),
                        ebitda: Some(ebitda),
                        resultat_operationnel: Some(rop),
                        resultat_net: Some(net),
                        dette_brute: Some(ca * a.entre(250, 450) / 1_000),
                        tresorerie: Some(ca * a.entre(80, 160) / 1_000),
                        capitaux_propres: Some(ca * a.entre(500, 800) / 1_000),
                        actions: Some(actions),
                        dpa: Some(Price::from_micro(dpa)),
                    }
                })
                .collect();
            (numero, exercices)
        })
        .collect();

    let criteres = vec![
        CritereDemo { nom: "PER raisonnable", portee: "valeur", mesure: "per", operateur: "le", seuil: "20000000" },
        CritereDemo {
            nom: "Rendement d'au moins 3 %",
            portee: "valeur",
            mesure: "rendement",
            operateur: "ge",
            seuil: "30000",
        },
        CritereDemo {
            nom: "Aucune ligne au-delà de 25 %",
            portee: "portefeuille",
            mesure: "ligne.poids",
            operateur: "le",
            seuil: "250000",
        },
    ];

    Demo {
        graine,
        fin,
        livrets,
        valeurs,
        lignes,
        cours,
        versements_pea,
        ouverture_pea,
        versements_pme,
        ouverture_pme,
        valorisations,
        fondamentaux,
        criteres,
        surveillance: vec![12, 13, 14],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plafonds_pea;

    #[test]
    fn meme_graine_meme_jeu() {
        assert_eq!(generer_demo(GRAINE), generer_demo(GRAINE));
        assert_eq!(bougies(GRAINE, fin_reference(), 3), bougies(GRAINE, fin_reference(), 3));
        assert_ne!(generer_demo(GRAINE).lignes, generer_demo(GRAINE + 1).lignes);
    }

    #[test]
    fn identifiants_fictifs_et_valides() {
        let v = valeurs();
        assert_eq!(v.len(), NB_VALEURS);
        for x in &v {
            assert!(isin_valide(&x.isin), "{}", x.isin);
            assert!(est_isin_demo(&x.isin));
            assert!(x.nom.starts_with("Démo "));
            assert_eq!(numero_du_symbole(&x.symbole), Some(x.numero));
        }
        assert!(!est_isin_demo("FR0000120073"));
        assert_eq!(numero_du_symbole("AI.PA"), None);
        assert_eq!(numero_du_symbole("DEMO99.PA"), None);
    }

    #[test]
    fn livrets_conformes_aux_plafonds_et_aux_quinzaines() {
        let d = generer_demo(GRAINE);
        assert_eq!(d.livrets.iter().map(|l| l.type_).collect::<Vec<_>>(), ["LIVRET_A", "LDDS", "LEP"]);
        for l in &d.livrets {
            let p = match l.type_ {
                "LDDS" => embarque::ldds(),
                "LEP" => embarque::lep(),
                _ => embarque::livret_a(),
            };
            assert!(l.mouvements.len() > 30, "{} : {} opérations", l.type_, l.mouvements.len());
            assert!(controler(&l.mouvements, &p.taux, p.plafond).unwrap().is_empty(), "{}", l.type_);
            for m in &l.mouvements {
                assert!(m.date <= d.fin && m.date >= embarque::debut());
                match m.sens {
                    crate::livret::Sens::Depot => assert!(m.date.day() == 14, "versement le {}", m.date),
                    _ => assert!(m.date.day() == 16 || m.date.day() == 1, "retrait le {}", m.date),
                }
            }
        }
    }

    #[test]
    fn plans_sous_leurs_plafonds() {
        let d = generer_demo(GRAINE);
        assert_eq!(d.lignes.iter().filter(|l| l.enveloppe == "PEA").count(), 8);
        assert_eq!(d.lignes.iter().filter(|l| l.enveloppe == "PEA_PME").count(), 3);
        let e = plafonds_pea::etat_plafonds(
            d.versements_pea,
            d.versements_pme,
            Money::from_euros(150_000),
            Money::from_euros(225_000),
        );
        // Encore de la place sur les deux plans.
        assert!(plafonds_pea::verifier_versement(plafonds_pea::Plan::Pea, Money::from_euros(1), &e).is_ok());
        assert!(plafonds_pea::verifier_versement(plafonds_pea::Plan::PeaPme, Money::from_euros(1), &e).is_ok());
        for l in &d.lignes {
            assert!(l.quantite_micro > 0 && l.quantite_micro % 1_000_000 == 0);
            assert!(l.pru_micro > 0);
            assert!(l.achat <= d.fin);
        }
    }

    #[test]
    fn cours_positifs_bornes_et_coherents() {
        let d = generer_demo(GRAINE);
        for v in &d.valeurs {
            let b = bougies(GRAINE, d.fin, v.numero);
            assert!(b.len() > 1_250, "{} séances", b.len());
            for x in &b {
                assert!(x.bas > 0.0 && x.bas <= x.ouverture.min(x.cloture) && x.haut >= x.ouverture.max(x.cloture));
                assert!(x.cloture >= v.depart_micro as f64 / 5e6 && x.cloture <= v.depart_micro as f64 * 5e-6);
            }
            let c = d.cours.iter().find(|c| c.numero == v.numero).unwrap();
            assert_eq!(c.dernier_micro as f64 / 1e6, b.last().unwrap().cloture);
            assert_eq!(c.precedent_micro as f64 / 1e6, b[b.len() - 2].cloture);
            assert!(c.dividendes.iter().all(|(date, m)| *m > 0 && *date <= d.fin));
        }
        // Les valeurs à dividende en ont un par an.
        assert!(d.cours[0].dividendes.len() >= 4);
        assert!(d.cours[6].dividendes.is_empty()); // ETF capitalisant
    }

    #[test]
    fn evolution_coherente_avec_les_cours() {
        let d = generer_demo(GRAINE);
        assert!(d.valorisations.len() >= 12);
        for (date, env, v) in &d.valorisations {
            assert!(*date <= d.fin && *v > Money::ZERO, "{date} {env}");
        }
        // Dernier relevé du PEA : lignes × clôture de fin de mois.
        let (date, _, v) = d.valorisations.iter().rfind(|x| x.1 == "PEA").unwrap();
        let attendu = d
            .lignes
            .iter()
            .filter(|l| l.enveloppe == "PEA" && l.achat <= *date)
            .map(|l| {
                let c = cours_journaliers(GRAINE, d.fin, &d.valeurs[l.numero - 1]);
                Price::from_micro(cloture_au(&c, *date).unwrap()).valeur(l.quantite_micro)
            })
            .fold(Money::ZERO, |s, x| s + x);
        assert_eq!(*v, attendu);
    }

    #[test]
    fn fondamentaux_et_criteres() {
        let d = generer_demo(GRAINE);
        assert_eq!(d.fondamentaux.len(), 2);
        for (_, ex) in &d.fondamentaux {
            assert_eq!(ex.len(), 5);
            assert!(ex.iter().all(|e| e.resultat_net.unwrap() > 0 && e.actions.unwrap() > 0));
        }
        for c in &d.criteres {
            assert!(crate::criteres::mesure(c.mesure).is_some(), "{}", c.mesure);
        }
        assert_eq!(d.surveillance, [12, 13, 14]);
    }

    #[test]
    fn fin_au_jour_choisi() {
        let fin = Date::ymd(2027, 3, 3);
        let d = generer_demo_au(GRAINE, fin);
        assert!(d.cours.iter().all(|c| c.date <= fin && c.date >= Date::ymd(2027, 3, 1)));
        assert_eq!(d, generer_demo_au(GRAINE, fin));
    }
}
