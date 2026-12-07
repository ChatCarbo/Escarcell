//! Tests de compatibilité (0.7) : une base laissée par chaque version publiée d'€scarcell s'ouvre dans la
//! version courante, sans perte, et donne les mêmes résultats qu'une base neuve contenant les mêmes données
//! (règle 7 de la charte : base toujours compatible). Une ancienne sauvegarde se restaure de même.
//!
//! Pour une nouvelle version qui change le schéma, ajouter une ligne à `VERSIONS` (et, si besoin, des données
//! propres aux nouvelles tables dans `donnees`).

use std::path::{Path, PathBuf};

use escarcell_core::Date;

use crate::enveloppe::Enveloppe;
use crate::store::Store;

/// Versions publiées et version de schéma qu'elles laissent (nombre de migrations).
/// La dernière ligne est la version en cours de développement.
const VERSIONS: [(&str, usize); 8] =
    [("0.3", 7), ("0.4", 13), ("0.5", 14), ("0.6", 19), ("0.6.5", 19), ("0.7", 19), ("0.7.5", 21), ("0.8", 21)];

fn jour() -> Date {
    Date::new(2026, 12, 1).unwrap()
}

/// Données écrites avec les colonnes qui existent au schéma `version`.
fn donnees(version: usize) -> String {
    // Commun à toutes les versions depuis la 0.3 (schéma 7).
    let mut sql = String::from(
        "INSERT INTO comptes (id, nom, type, etablissement, ouverture) VALUES
           (1, 'Livret A', 'LIVRET_A', 'Banque', '2021-01-01'),
           (2, 'LDDS', 'LDDS', 'Banque', '2022-03-01');
         INSERT INTO operations (compte_id, date, type, montant_cents, frais_cents, cree_le) VALUES
           (1, '2021-01-14', 'VERSEMENT', 1000000, 0, '2026-01-01'),
           (1, '2023-06-14', 'VERSEMENT', 200000, 0, '2026-01-01'),
           (1, '2024-02-16', 'RETRAIT', 50000, 0, '2026-01-01'),
           (2, '2022-03-14', 'VERSEMENT', 500000, 0, '2026-01-01');
         INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro, cree_le, pays, devise) VALUES
           ('PEA', 'FR0000120073', 'AI.PA', 'Air Liquide', 10000000, 150000000, '2026-01-01', 'FR', 'EUR'),
           ('PEA', 'FR0000121014', 'MC.PA', 'LVMH', 2000000, 600000000, '2026-01-01', 'FR', 'EUR');
         INSERT INTO cours (isin, date, cours_micro, source) VALUES
           ('AI.PA', '2026-11-28', 170000000, 'Yahoo Finance'),
           ('MC.PA', '2026-11-28', 650000000, 'Yahoo Finance');
         INSERT INTO dividendes (symbole, date, montant_micro) VALUES ('AI.PA', '2026-05-20', 3300000);
         INSERT INTO parametres (cle, valeur) VALUES ('retenue.DE', '263750');",
    );
    // 0.4 (schéma 13) : intérêts relevés sur les relevés de la banque, versements du PEA.
    if version >= 13 {
        sql.push_str(
            "INSERT INTO interets_releves (compte_id, annee, montant_cents) VALUES (1, 2022, 9876);
             INSERT INTO parametres (cle, valeur) VALUES ('pea.versements_cents', '300000'), ('pea.ouverture', '2020-05-01'),
               ('repartition.frais_fixes_cents', '199'), ('repartition.frais_micro', '5000');",
        );
    }
    // 0.5 (schéma 14) : valeurs de fin de mois du PEA.
    if version >= 14 {
        sql.push_str(
            "INSERT INTO valorisations (date, enveloppe, valeur_cents, origine) VALUES
               ('2026-09-30', 'PEA', 280000, 'auto'), ('2026-10-31', 'PEA', 290000, 'saisie');",
        );
    }
    // 0.6 (schéma 19) : référentiel, liste de surveillance, critère.
    if version >= 19 {
        sql.push_str(
            "INSERT INTO instruments (isin, mic, mnemonique, symbole_yahoo, nom, marche, devise, statut_pea, statut_pme, maj)
               VALUES ('FR0000120271', 'XPAR', 'TTE', 'TTE.PA', 'TotalEnergies', 'Euronext Paris', 'EUR', 'probable', 'non_declaree', '2026-12-01');
             INSERT INTO surveillance (isin, mic, ajoutee_le) VALUES ('FR0000120271', 'XPAR', '2026-12-01');
             INSERT INTO criteres (nom, portee, mesure, operateur, seuil, enveloppe, actif, cree_le)
               VALUES ('PER raisonnable', 'valeur', 'per', 'le', '20000000', 'TOUS', 1, '2026-12-01');",
        );
    }
    // 0.7.5 (schéma 20) : clôture de la séance précédente, lue avec le cours (variation du jour).
    if version >= 20 {
        sql.push_str(
            "UPDATE cours SET horodatage = 1795887000, cloture_precedente_micro = 168000000 WHERE isin = 'AI.PA';
             UPDATE cours SET horodatage = 1795887000, cloture_precedente_micro = 640000000 WHERE isin = 'MC.PA';",
        );
    }
    // 0.7.5 (schéma 21) : indice des prix et repères gardés hors ligne.
    if version >= 21 {
        sql.push_str(
            "INSERT INTO ipc (mois, valeur_micro) VALUES ('2026-09', 122000000), ('2026-10', 122610000);
             INSERT INTO reperes (code, date, cloture_micro) VALUES ('cac40', '2026-11-27', 8000000000);",
        );
    }
    sql
}

fn dossier(nom: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("escarcell-test-compat-{nom}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Base neuve, au schéma courant, avec les mêmes données.
fn reference(d: &Path, nom: &str, version: usize) -> Store {
    let s = Store::ouvrir(&d.join(format!("neuve-{nom}.db"))).unwrap();
    s.executer_sql(&donnees(version)).unwrap();
    s
}

/// Résultats comparés : soldes et intérêts des livrets, PEA, évolution du patrimoine, contenus.
#[derive(Debug, PartialEq)]
struct Resultats {
    livrets: Vec<(String, i64, i64)>,
    pea: (i64, i64, i64, usize),
    variation_jour: Option<i64>,
    ipc: usize,
    reperes: usize,
    evolution: Vec<Option<i64>>,
    valorisations: usize,
    parametres: Vec<Option<String>>,
    referentiel: usize,
    surveillance: usize,
    criteres: usize,
    /// Frais d'un ordre de 1 000 € et de 100 € sur le PEA : anciens réglages repris par la formule de courtage (0.8).
    frais: (i64, i64),
}

fn resultats(db: &Store) -> Resultats {
    let livrets = db
        .comptes()
        .unwrap()
        .into_iter()
        .map(|c| {
            let ops = db.operations(c.id).unwrap();
            let releves = db.interets_releves(c.id).unwrap();
            let (solde, interets) = crate::livrets::valoriser(&c.type_, &ops, &releves, jour()).unwrap();
            (c.type_, solde.cents(), interets.cents())
        })
        .collect();
    let pf = crate::portefeuille::calculer(db, Enveloppe::Pea, jour()).unwrap();
    let evolution = crate::patrimoine::calculer(db, jour(), None).unwrap();
    Resultats {
        livrets,
        pea: (pf.valeur_cents, pf.investi_cents, pf.div_brut_cents, pf.lignes.len()),
        variation_jour: pf.variation_jour.cents,
        ipc: db.ipc().unwrap().len(),
        reperes: db.repere("cac40").unwrap().len(),
        evolution: evolution.total,
        valorisations: evolution.valorisations.len(),
        parametres: ["retenue.DE", "pea.versements_cents", "pea.ouverture"]
            .iter()
            .map(|k| db.parametre(k).unwrap())
            .collect(),
        referentiel: db.referentiel().unwrap().len(),
        surveillance: db.surveillance().unwrap().len(),
        criteres: db.criteres().unwrap().len(),
        frais: {
            let f = crate::courtage::frais(db, Enveloppe::Pea).unwrap().0;
            (
                f.de(escarcell_core::Money::from_euros(1_000)).cents(),
                f.de(escarcell_core::Money::from_euros(100)).cents(),
            )
        },
    }
}

#[test]
fn chaque_version_publiee_s_ouvre_sans_perte() {
    let d = dossier("ouverture");
    for (version_app, schema) in VERSIONS {
        let chemin = d.join(format!("escarcell-{version_app}.db"));
        Store::creer_base_ancienne(&chemin, schema, &donnees(schema)).unwrap();
        let ancienne = Store::ouvrir(&chemin).unwrap();
        assert_eq!(ancienne.version_schema().unwrap(), Store::version_schema_connue(), "{version_app}");
        let r = resultats(&ancienne);
        assert_eq!(r, resultats(&reference(&d, version_app, schema)), "€scarcell {version_app} : résultats différents");
        // Valeurs attendues, indépendamment de la base neuve.
        assert_eq!(r.pea.0, 300_000, "{version_app} : 10 × 170 € + 2 × 650 €");
        assert_eq!(r.pea.1, 270_000, "{version_app} : 10 × 150 € + 2 × 600 €");
        assert_eq!(r.pea.3, 2);
        // Variation du jour : seulement à partir du schéma 20 ; avant, la clôture précédente n'existait pas.
        let attendue = (schema >= 20).then_some(4_000); // 10 × 2 € + 2 × 10 €
        assert_eq!(r.variation_jour, attendue, "{version_app}");
        assert_eq!(r.livrets.len(), 2);
        assert!(r.livrets.iter().all(|(_, solde, _)| *solde > 0));
        assert_eq!(r.parametres[0].as_deref(), Some("263750"));
        // Frais du rééquilibrage (0.4 à 0.7.5 : 1,99 € minimum, 0,5 %) repris en grille personnalisée, avec le plafond
        // légal du PEA (0,50 % : 0,50 € pour 100 €).
        assert_eq!(r.frais, if schema >= 13 { (500, 50) } else { (0, 0) }, "{version_app}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn chaque_ancienne_sauvegarde_se_restaure() {
    let d = dossier("restauration");
    for (version_app, schema) in VERSIONS {
        // Sauvegarde non chiffrée (.db) faite par cette version ; une sauvegarde chiffrée contient la même base
        // (son déchiffrement est couvert par le vecteur de référence de `chiffrement`).
        let sauvegarde = d.join(format!("sauvegarde-{version_app}.db"));
        Store::creer_base_ancienne(&sauvegarde, schema, &donnees(schema)).unwrap();
        assert!(Store::est_sauvegarde(&sauvegarde), "{version_app}");
        assert_eq!(Store::version_schema_fichier(&sauvegarde), Some(schema as i64));
        let mut actuelle = Store::ouvrir(&d.join(format!("actuelle-{version_app}.db"))).unwrap();
        actuelle.definir_parametre("a_remplacer", "oui").unwrap();
        actuelle.restaurer(&sauvegarde).unwrap();
        assert_eq!(actuelle.version_schema().unwrap(), Store::version_schema_connue(), "{version_app}");
        assert_eq!(actuelle.parametre("a_remplacer").unwrap(), None, "{version_app} : données remplacées");
        assert_eq!(
            resultats(&actuelle),
            resultats(&reference(&d, &format!("r{version_app}"), schema)),
            "{version_app}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn une_sauvegarde_plus_recente_est_refusee() {
    let d = dossier("future");
    let f = d.join("future.db");
    Store::creer_base_ancienne(&f, Store::version_schema_connue() as usize, "").unwrap();
    rusqlite::Connection::open(&f)
        .unwrap()
        .pragma_update(None, "user_version", Store::version_schema_connue() + 1)
        .unwrap();
    let e = crate::reglages::verifier_base(&f).unwrap_err();
    assert!(e.contains("plus récente"), "{e}");
    // Une ancienne passe, avec sa version.
    let a = d.join("ancienne.db");
    Store::creer_base_ancienne(&a, 7, &donnees(7)).unwrap();
    assert_eq!(crate::reglages::verifier_base(&a).unwrap(), 7);
    // Un fichier quelconque est refusé.
    let x = d.join("notes.db");
    std::fs::write(&x, b"pas une base").unwrap();
    assert!(crate::reglages::verifier_base(&x).is_err());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn table_des_versions_a_jour() {
    // La dernière version listée doit laisser le schéma courant : sinon, une migration a été ajoutée sans
    // ajouter sa version ici.
    assert_eq!(VERSIONS.last().unwrap().1 as i64, Store::version_schema_connue());
}
