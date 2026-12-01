//! Critères personnels (0.6, lot 4). €scarcell ne fournit **aucun critère par défaut** : l'utilisateur crée
//! les siens, et l'application se contente de les évaluer. Trois résultats : respecté, non respecté, non
//! évaluable. Une donnée manquante n'est **jamais** comptée comme un critère respecté.
//!
//! Seuils et valeurs numériques en millionièmes (5 % = 50 000 ; un PER de 15 = 15 000 000 ; 10 lignes =
//! 10 000 000). Seuils textuels (secteur, pays) et booléens (« oui », « non ») pour l'éligibilité.

/// Opérateur de comparaison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operateur {
    Inferieur,
    InferieurOuEgal,
    Superieur,
    SuperieurOuEgal,
    Egal,
    Different,
}

impl Operateur {
    pub const TOUS: [Operateur; 6] = [
        Operateur::Inferieur,
        Operateur::InferieurOuEgal,
        Operateur::Superieur,
        Operateur::SuperieurOuEgal,
        Operateur::Egal,
        Operateur::Different,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Operateur::Inferieur => "lt",
            Operateur::InferieurOuEgal => "le",
            Operateur::Superieur => "gt",
            Operateur::SuperieurOuEgal => "ge",
            Operateur::Egal => "eq",
            Operateur::Different => "ne",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|o| o.code() == s)
    }

    fn ordre(self) -> bool {
        !matches!(self, Operateur::Egal | Operateur::Different)
    }
}

/// Nature d'une mesure : elle décide des opérateurs permis et de la forme du seuil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nature {
    /// Pourcentage, saisi en % (5 % = 50 000).
    Pourcentage,
    /// Nombre sans unité (PER, multiple), saisi tel quel (15 = 15 000 000).
    Nombre,
    /// Montant en euros par action (cours), saisi tel quel.
    Montant,
    /// Entier (nombre de lignes, d'exercices).
    Entier,
    /// Texte comparé sans tenir compte des majuscules : « est » ou « n'est pas ».
    Texte,
    /// Oui ou non : « est » ou « n'est pas ».
    Booleen,
}

impl Nature {
    pub fn code(self) -> &'static str {
        match self {
            Nature::Pourcentage => "pourcentage",
            Nature::Nombre => "nombre",
            Nature::Montant => "montant",
            Nature::Entier => "entier",
            Nature::Texte => "texte",
            Nature::Booleen => "booleen",
        }
    }

    pub fn accepte(self, op: Operateur) -> bool {
        match self {
            Nature::Texte | Nature::Booleen => !op.ordre(),
            _ => true,
        }
    }
}

/// Portée d'un critère.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portee {
    /// Évalué pour chaque valeur suivie ou détenue.
    Valeur,
    /// Évalué sur le portefeuille (chaque ligne, secteur ou pays, et l'ensemble).
    Portefeuille,
}

impl Portee {
    pub fn code(self) -> &'static str {
        match self {
            Portee::Valeur => "valeur",
            Portee::Portefeuille => "portefeuille",
        }
    }

    pub fn depuis_code(s: &str) -> Option<Self> {
        match s {
            "valeur" => Some(Portee::Valeur),
            "portefeuille" => Some(Portee::Portefeuille),
            _ => None,
        }
    }
}

/// Mesure du catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mesure {
    pub cle: &'static str,
    pub libelle: &'static str,
    pub portee: Portee,
    pub nature: Nature,
}

const fn m(cle: &'static str, libelle: &'static str, portee: Portee, nature: Nature) -> Mesure {
    Mesure { cle, libelle, portee, nature }
}

/// Catalogue des mesures. Une clé absente du catalogue (après une évolution) rend le critère non évaluable,
/// sans erreur bloquante.
pub const CATALOGUE: [Mesure; 21] = [
    m("per", "PER (cours / bénéfice par action)", Portee::Valeur, Nature::Nombre),
    m("rendement", "Rendement du dividende", Portee::Valeur, Nature::Pourcentage),
    m("taux_distribution", "Taux de distribution", Portee::Valeur, Nature::Pourcentage),
    m("marge_operationnelle", "Marge opérationnelle", Portee::Valeur, Nature::Pourcentage),
    m("marge_nette", "Marge nette", Portee::Valeur, Nature::Pourcentage),
    m("dette_nette_ebitda", "Dette nette / EBITDA", Portee::Valeur, Nature::Nombre),
    m("gearing", "Gearing (dette nette / capitaux propres)", Portee::Valeur, Nature::Pourcentage),
    m("roe", "ROE (rentabilité des capitaux propres)", Portee::Valeur, Nature::Pourcentage),
    m("croissance_ca_5", "Croissance annualisée du chiffre d'affaires sur 5 ans", Portee::Valeur, Nature::Pourcentage),
    m(
        "croissance_bpa_5",
        "Croissance annualisée du bénéfice par action sur 5 ans",
        Portee::Valeur,
        Nature::Pourcentage,
    ),
    m("croissance_dpa_5", "Croissance annualisée du dividende sur 5 ans", Portee::Valeur, Nature::Pourcentage),
    m("annees_dividende", "Exercices de dividende stable ou en hausse", Portee::Valeur, Nature::Entier),
    m("cours", "Cours", Portee::Valeur, Nature::Montant),
    m("eligible_pea", "Éligible au PEA (indicatif)", Portee::Valeur, Nature::Booleen),
    m("eligible_pea_pme", "Éligible au PEA-PME (indicatif)", Portee::Valeur, Nature::Booleen),
    m("secteur", "Secteur", Portee::Valeur, Nature::Texte),
    m("pays_siege", "Pays du siège social", Portee::Valeur, Nature::Texte),
    m("ligne.poids", "Poids de chaque ligne", Portee::Portefeuille, Nature::Pourcentage),
    m("portefeuille.nombre_lignes", "Nombre de lignes", Portee::Portefeuille, Nature::Entier),
    m("secteur.poids", "Poids de chaque secteur", Portee::Portefeuille, Nature::Pourcentage),
    m("pays.poids", "Poids de chaque pays", Portee::Portefeuille, Nature::Pourcentage),
];

pub fn mesure(cle: &str) -> Option<&'static Mesure> {
    CATALOGUE.iter().find(|m| m.cle == cle)
}

/// Valeur d'une mesure pour une valeur ou une ligne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValeurMesure {
    /// Millionièmes.
    Nombre(i64),
    Texte(String),
    Booleen(bool),
    /// Donnée manquante (ou ratio non significatif) : critère non évaluable.
    Absente,
}

/// Résultat de l'évaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Etat {
    Respecte,
    NonRespecte,
    NonEvaluable,
}

impl Etat {
    pub fn code(self) -> &'static str {
        match self {
            Etat::Respecte => "respecte",
            Etat::NonRespecte => "non_respecte",
            Etat::NonEvaluable => "non_evaluable",
        }
    }

    fn de(b: bool) -> Etat {
        if b {
            Etat::Respecte
        } else {
            Etat::NonRespecte
        }
    }
}

/// Seuil d'un critère, lu selon la nature de la mesure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seuil {
    Nombre(i64),
    Texte(String),
    Booleen(bool),
}

/// Lit le seuil stocké (texte) selon la nature : millionièmes pour les nombres, « oui » ou « non » pour les
/// booléens, texte libre (non vide) sinon.
pub fn lire_seuil(nature: Nature, s: &str) -> Option<Seuil> {
    let s = s.trim();
    match nature {
        Nature::Texte => (!s.is_empty()).then(|| Seuil::Texte(s.to_string())),
        Nature::Booleen => match s {
            "oui" => Some(Seuil::Booleen(true)),
            "non" => Some(Seuil::Booleen(false)),
            _ => None,
        },
        _ => s.parse::<i64>().ok().map(Seuil::Nombre),
    }
}

fn comparer_ordre<T: Ord>(op: Operateur, a: T, b: T) -> bool {
    match op {
        Operateur::Inferieur => a < b,
        Operateur::InferieurOuEgal => a <= b,
        Operateur::Superieur => a > b,
        Operateur::SuperieurOuEgal => a >= b,
        Operateur::Egal => a == b,
        Operateur::Different => a != b,
    }
}

/// Évalue un critère « valeur » : mesure inconnue, opérateur impossible, seuil illisible ou donnée
/// manquante → non évaluable.
pub fn evaluer(cle: &str, op: Operateur, seuil: &str, valeur: &ValeurMesure) -> Etat {
    let Some(m) = mesure(cle) else { return Etat::NonEvaluable };
    if !m.nature.accepte(op) {
        return Etat::NonEvaluable;
    }
    match (lire_seuil(m.nature, seuil), valeur) {
        (Some(Seuil::Nombre(s)), ValeurMesure::Nombre(v)) => Etat::de(comparer_ordre(op, *v, s)),
        (Some(Seuil::Texte(s)), ValeurMesure::Texte(v)) => {
            Etat::de(comparer_ordre(op, v.trim().to_lowercase(), s.to_lowercase()))
        }
        (Some(Seuil::Booleen(s)), ValeurMesure::Booleen(v)) => Etat::de(comparer_ordre(op, *v, s)),
        _ => Etat::NonEvaluable,
    }
}

/// Ligne du portefeuille pour les critères de portée « portefeuille ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LignePortefeuille {
    pub nom: String,
    pub valeur_cents: i64,
    pub secteur: Option<String>,
    pub pays: Option<String>,
}

/// Évaluation d'un critère de portefeuille : état d'ensemble (respecté seulement si chaque élément l'est ;
/// non évaluable dès qu'un élément l'est et qu'aucun n'est non respecté) et détail par élément.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluationPortefeuille {
    pub ensemble: Etat,
    /// (ligne, secteur ou pays ; valeur mesurée en millionièmes si connue ; état).
    pub details: Vec<(String, Option<i64>, Etat)>,
}

fn poids(v: i64, total: i64) -> i64 {
    ((v as i128 * 1_000_000 + total as i128 / 2) / total as i128) as i64
}

fn ensemble(details: &[(String, Option<i64>, Etat)]) -> Etat {
    if details.iter().any(|d| d.2 == Etat::NonRespecte) {
        Etat::NonRespecte
    } else if details.is_empty() || details.iter().any(|d| d.2 == Etat::NonEvaluable) {
        Etat::NonEvaluable
    } else {
        Etat::Respecte
    }
}

/// Regroupe les lignes par secteur ou par pays ; une ligne dont le secteur (ou le pays) est inconnu forme
/// le groupe « inconnu », non évaluable.
fn par_groupe(
    lignes: &[LignePortefeuille],
    total: i64,
    cle: impl Fn(&LignePortefeuille) -> Option<&String>,
    op: Operateur,
    seuil: i64,
) -> Vec<(String, Option<i64>, Etat)> {
    let mut groupes: Vec<(Option<String>, i64)> = Vec::new();
    for l in lignes {
        let g = cle(l).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        match groupes.iter_mut().find(|(k, _)| *k == g) {
            Some(x) => x.1 += l.valeur_cents,
            None => groupes.push((g, l.valeur_cents)),
        }
    }
    groupes.sort_by_key(|g| std::cmp::Reverse(g.1));
    groupes
        .into_iter()
        .map(|(g, v)| match g {
            Some(nom) => {
                let p = poids(v, total);
                (nom, Some(p), Etat::de(comparer_ordre(op, p, seuil)))
            }
            None => ("inconnu".to_string(), Some(poids(v, total)), Etat::NonEvaluable),
        })
        .collect()
}

pub fn evaluer_portefeuille(
    cle: &str,
    op: Operateur,
    seuil: &str,
    lignes: &[LignePortefeuille],
) -> EvaluationPortefeuille {
    let non_evaluable = EvaluationPortefeuille { ensemble: Etat::NonEvaluable, details: Vec::new() };
    let Some(m) = mesure(cle).filter(|m| m.portee == Portee::Portefeuille) else { return non_evaluable };
    let Some(Seuil::Nombre(s)) = lire_seuil(m.nature, seuil) else { return non_evaluable };
    let lignes: Vec<&LignePortefeuille> = lignes.iter().filter(|l| l.valeur_cents > 0).collect();
    let total: i64 = lignes.iter().map(|l| l.valeur_cents).sum();
    let possedees: Vec<LignePortefeuille> = lignes.iter().map(|l| (*l).clone()).collect();
    let details = match cle {
        "portefeuille.nombre_lignes" => {
            let n = lignes.len() as i64 * 1_000_000;
            vec![("Portefeuille".to_string(), Some(n), Etat::de(comparer_ordre(op, n, s)))]
        }
        _ if total <= 0 => Vec::new(),
        "ligne.poids" => lignes
            .iter()
            .map(|l| {
                let p = poids(l.valeur_cents, total);
                (l.nom.clone(), Some(p), Etat::de(comparer_ordre(op, p, s)))
            })
            .collect(),
        "secteur.poids" => par_groupe(&possedees, total, |l| l.secteur.as_ref(), op, s),
        "pays.poids" => par_groupe(&possedees, total, |l| l.pays.as_ref(), op, s),
        _ => Vec::new(),
    };
    EvaluationPortefeuille { ensemble: ensemble(&details), details }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Operateur::*;

    #[test]
    fn operateurs_aux_bornes() {
        let v = ValeurMesure::Nombre(15_000_000);
        assert_eq!(evaluer("per", Inferieur, "15000000", &v), Etat::NonRespecte);
        assert_eq!(evaluer("per", InferieurOuEgal, "15000000", &v), Etat::Respecte);
        assert_eq!(evaluer("per", Superieur, "15000000", &v), Etat::NonRespecte);
        assert_eq!(evaluer("per", SuperieurOuEgal, "15000000", &v), Etat::Respecte);
        assert_eq!(evaluer("per", Egal, "15000000", &v), Etat::Respecte);
        assert_eq!(evaluer("per", Different, "15000000", &v), Etat::NonRespecte);
        for o in Operateur::TOUS {
            assert_eq!(Operateur::depuis_code(o.code()), Some(o));
        }
    }

    #[test]
    fn donnee_manquante_et_mesure_inconnue_non_evaluables() {
        // Une donnée manquante n'est jamais un critère respecté, même avec « différent de ».
        assert_eq!(evaluer("per", Different, "15000000", &ValeurMesure::Absente), Etat::NonEvaluable);
        assert_eq!(evaluer("mesure_disparue", Inferieur, "1", &ValeurMesure::Nombre(0)), Etat::NonEvaluable);
        assert_eq!(evaluer("per", Inferieur, "quinze", &ValeurMesure::Nombre(0)), Etat::NonEvaluable);
        // Texte : seulement « est » et « n'est pas ».
        let s = ValeurMesure::Texte("Technologie".into());
        assert_eq!(evaluer("secteur", Egal, "technologie", &s), Etat::Respecte);
        assert_eq!(evaluer("secteur", Different, "Énergie", &s), Etat::Respecte);
        assert_eq!(evaluer("secteur", Inferieur, "Énergie", &s), Etat::NonEvaluable);
        assert_eq!(evaluer("eligible_pea", Egal, "oui", &ValeurMesure::Booleen(true)), Etat::Respecte);
        assert_eq!(evaluer("eligible_pea", Egal, "oui", &ValeurMesure::Booleen(false)), Etat::NonRespecte);
        assert_eq!(evaluer("eligible_pea", Egal, "peut-être", &ValeurMesure::Booleen(true)), Etat::NonEvaluable);
    }

    fn ligne(nom: &str, v: i64, secteur: Option<&str>, pays: &str) -> LignePortefeuille {
        LignePortefeuille {
            nom: nom.into(),
            valeur_cents: v,
            secteur: secteur.map(str::to_string),
            pays: Some(pays.into()),
        }
    }

    #[test]
    fn mesures_de_portefeuille() {
        let l = vec![
            ligne("A", 50_000, Some("Énergie"), "FR"),
            ligne("B", 30_000, Some("Technologie"), "FR"),
            ligne("C", 20_000, Some("Énergie"), "NL"),
            ligne("Vendue", 0, None, "FR"),
        ];
        // Poids d'une ligne ≤ 40 % : A (50 %) ne le respecte pas.
        let e = evaluer_portefeuille("ligne.poids", InferieurOuEgal, "400000", &l);
        assert_eq!(e.ensemble, Etat::NonRespecte);
        assert_eq!(e.details[0], ("A".to_string(), Some(500_000), Etat::NonRespecte));
        assert_eq!(e.details.len(), 3); // ligne vendue ignorée
                                        // Nombre de lignes ≥ 3.
        let n = evaluer_portefeuille("portefeuille.nombre_lignes", SuperieurOuEgal, "3000000", &l);
        assert_eq!(n.ensemble, Etat::Respecte);
        // Poids d'un secteur ≤ 70 % : Énergie 70 %, Technologie 30 %.
        let s = evaluer_portefeuille("secteur.poids", InferieurOuEgal, "700000", &l);
        assert_eq!(s.ensemble, Etat::Respecte);
        assert_eq!(s.details[0], ("Énergie".to_string(), Some(700_000), Etat::Respecte));
        // Poids d'un pays < 80 % : FR 80 % non respecté.
        let p = evaluer_portefeuille("pays.poids", Inferieur, "800000", &l);
        assert_eq!(p.ensemble, Etat::NonRespecte);
        // Secteur inconnu : non évaluable, sauf si un autre secteur ne respecte pas le critère.
        let inconnu = vec![ligne("A", 50_000, Some("Énergie"), "FR"), ligne("X", 50_000, None, "FR")];
        assert_eq!(
            evaluer_portefeuille("secteur.poids", InferieurOuEgal, "600000", &inconnu).ensemble,
            Etat::NonEvaluable
        );
        assert_eq!(
            evaluer_portefeuille("secteur.poids", InferieurOuEgal, "400000", &inconnu).ensemble,
            Etat::NonRespecte
        );
        // Portefeuille vide, mesure de portée « valeur » : non évaluable.
        assert_eq!(evaluer_portefeuille("ligne.poids", Inferieur, "1", &[]).ensemble, Etat::NonEvaluable);
        assert_eq!(evaluer_portefeuille("per", Inferieur, "1", &l).ensemble, Etat::NonEvaluable);
    }

    #[test]
    fn catalogue_coherent() {
        for (i, m) in CATALOGUE.iter().enumerate() {
            assert!(CATALOGUE[i + 1..].iter().all(|n| n.cle != m.cle), "{}", m.cle);
        }
        assert!(!Nature::Texte.accepte(Inferieur) && Nature::Texte.accepte(Different));
        assert_eq!(lire_seuil(Nature::Pourcentage, " 50000 "), Some(Seuil::Nombre(50_000)));
        assert_eq!(lire_seuil(Nature::Texte, "  "), None);
    }
}
