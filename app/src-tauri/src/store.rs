//! Stockage local SQLite (un seul fichier `escarcell.db`).
//! Montants en centimes, quantités et cours en millionièmes : aucun flottant.

use std::collections::BTreeMap;
use std::path::Path;

use escarcell_core::price::Price;
use escarcell_core::ratios::Exercice;
use escarcell_core::Money;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("base de données : {0}")]
    Sql(#[from] rusqlite::Error),
}

const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE comptes (
    id            INTEGER PRIMARY KEY,
    nom           TEXT NOT NULL,
    type          TEXT NOT NULL CHECK (type IN ('LIVRET_A','LDDS','LEP','PEA','PEA_PME','PER')),
    etablissement TEXT NOT NULL,
    produit       TEXT,
    ouverture     TEXT NOT NULL,
    cloture       TEXT
);

CREATE TABLE operations (
    id                INTEGER PRIMARY KEY,
    compte_id         INTEGER NOT NULL REFERENCES comptes(id) ON DELETE CASCADE,
    date              TEXT NOT NULL,
    type              TEXT NOT NULL CHECK (type IN
                        ('VERSEMENT','RETRAIT','ACHAT','VENTE','DIVIDENDE','FRAIS','VALORISATION')),
    montant_cents     INTEGER,
    isin              TEXT,
    quantite_micro    INTEGER,
    cours_micro       INTEGER,
    frais_cents       INTEGER NOT NULL DEFAULT 0,
    valeur_plan_cents INTEGER,
    libelle           TEXT,
    cree_le           TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX operations_par_compte ON operations(compte_id, date);

CREATE TABLE cours (
    isin        TEXT NOT NULL,
    date        TEXT NOT NULL,
    cours_micro INTEGER NOT NULL,
    source      TEXT NOT NULL,
    PRIMARY KEY (isin, date)
);

CREATE TABLE parametres (
    cle    TEXT PRIMARY KEY,
    valeur TEXT NOT NULL
);
"#,
    r#"
-- V1 du PEA : suivi de lignes (quantité, PRU), sans journal d'opérations.
CREATE TABLE positions (
    id             INTEGER PRIMARY KEY,
    enveloppe      TEXT NOT NULL DEFAULT 'PEA',
    isin           TEXT,
    symbole        TEXT NOT NULL,
    nom            TEXT NOT NULL,
    quantite_micro INTEGER NOT NULL CHECK (quantite_micro > 0),
    pru_micro      INTEGER NOT NULL CHECK (pru_micro >= 0),
    cree_le        TEXT NOT NULL DEFAULT (datetime('now'))
);
ALTER TABLE cours ADD COLUMN horodatage INTEGER;
"#,
    r#"
-- CTO, dividendes, alertes.
ALTER TABLE positions ADD COLUMN pays TEXT;
CREATE TABLE dividendes (
    symbole       TEXT NOT NULL,
    date          TEXT NOT NULL,
    montant_micro INTEGER NOT NULL,
    PRIMARY KEY (symbole, date)
);
CREATE TABLE infos_titres (
    symbole           TEXT PRIMARY KEY,
    cours_un_an_micro INTEGER,
    maj               INTEGER NOT NULL
);
CREATE TABLE evenements (
    id      INTEGER PRIMARY KEY,
    symbole TEXT NOT NULL,
    type    TEXT NOT NULL CHECK (type IN ('AG', 'AUTRE')),
    date    TEXT NOT NULL,
    note    TEXT
);
"#,
    r#"
-- Devise de cotation des lignes (CTO : dollar, franc suisse, livre…). Le PRU reste en euros.
ALTER TABLE positions ADD COLUMN devise TEXT NOT NULL DEFAULT 'EUR';
"#,
    r#"
-- Liste Euronext des sociétés éligibles au PEA-PME.
CREATE TABLE pea_pme (
    isin  TEXT PRIMARY KEY,
    nom   TEXT NOT NULL,
    mnemo TEXT
);
"#,
    r#"
-- Version 0.3 : le compte-titres et le PEA-PME sont supprimés. Seul le PEA est suivi.
DELETE FROM positions WHERE enveloppe <> 'PEA';
DROP TABLE IF EXISTS pea_pme;
DELETE FROM parametres WHERE cle = 'pea_pme.maj';
DELETE FROM parametres WHERE cle IN
    ('retenue.US', 'retenue.CH', 'retenue.GB', 'retenue.CA', 'retenue.JP', 'retenue.HK', 'retenue.AU');
-- Taux de change (EURUSD=X…) devenus inutiles.
DELETE FROM cours WHERE isin LIKE 'EUR%=X';
DELETE FROM evenements WHERE symbole NOT IN (SELECT symbole FROM positions);
DELETE FROM dividendes WHERE symbole NOT IN (SELECT symbole FROM positions);
DELETE FROM infos_titres WHERE symbole NOT IN (SELECT symbole FROM positions);
"#,
    r#"
-- Version 0.3 : le cours d'il y a un an est désormais pris sur l'historique journalier (et non mensuel).
-- On oublie les valeurs déjà enregistrées pour qu'elles soient recalculées à la prochaine actualisation.
DELETE FROM infos_titres;
"#,
    r#"
-- Version 0.4 : import CSV des opérations. Chaque opération importée garde le numéro de son import,
-- ce qui permet d'annuler un import en bloc.
CREATE TABLE imports (
    id            INTEGER PRIMARY KEY,
    date          TEXT NOT NULL DEFAULT (datetime('now')),
    fichier       TEXT NOT NULL,
    lignes        INTEGER NOT NULL,
    -- Comptes ouverts par l'import (identifiants séparés par des virgules), refermés s'il est annulé.
    comptes_crees TEXT NOT NULL DEFAULT ''
);
-- Lignes du PEA saisies à la main remplacées par le calcul du journal, restaurées si l'import est annulé.
CREATE TABLE imports_positions (
    import_id      INTEGER NOT NULL REFERENCES imports(id) ON DELETE CASCADE,
    isin           TEXT,
    symbole        TEXT NOT NULL,
    nom            TEXT NOT NULL,
    quantite_micro INTEGER NOT NULL,
    pru_micro      INTEGER NOT NULL,
    pays           TEXT
);
ALTER TABLE operations ADD COLUMN import_id INTEGER REFERENCES imports(id);
CREATE INDEX operations_par_import ON operations(import_id);
-- 1 : quantité et PRU calculés à partir des achats et ventes du journal (non modifiables à la main).
ALTER TABLE positions ADD COLUMN journal INTEGER NOT NULL DEFAULT 0;
"#,
    r#"
-- Version 0.4 : import d'une photo du portefeuille (export Moning, BoursoBank, tableur…). Pour annuler, on
-- garde dans imports_positions les lignes remplacées ou supprimées, et une marque (quantité 0) pour chaque
-- ligne écrite.
ALTER TABLE imports ADD COLUMN genre TEXT NOT NULL DEFAULT 'OPERATIONS';
"#,
    r#"
-- Version 0.4 : l'annulation des imports est retirée (une copie de sécurité est faite avant chaque import et se
-- restaure dans Paramètres). Les lignes mises de côté pour l'annuler ne servent plus. La table imports reste :
-- elle date les imports d'opérations (colonne import_id des opérations).
DROP TABLE IF EXISTS imports_positions;
"#,
    r#"
-- Version 0.4 : calendrier des dividendes. Un dividende enregistré depuis le calendrier garde le symbole de
-- cotation de la ligne (une ligne saisie par son nom n'a pas toujours d'ISIN) ; un détachement que l'utilisateur
-- choisit de ne pas enregistrer n'est plus proposé.
ALTER TABLE operations ADD COLUMN symbole TEXT;
CREATE TABLE dividendes_ignores (
    symbole TEXT NOT NULL,
    date    TEXT NOT NULL,
    PRIMARY KEY (symbole, date)
);
"#,
    r#"
-- Version 0.4 : synthèse « Mon épargne ». Profil d'un titre (type et secteur, d'après la source de cours) et
-- corrections de l'utilisateur, jamais écrasées par une mise à jour du profil.
CREATE TABLE profils_titres (
    symbole          TEXT PRIMARY KEY,
    type             TEXT CHECK (type IN ('ETF', 'Action')),
    secteur          TEXT,
    maj              INTEGER NOT NULL DEFAULT 0,
    secteur_manuel   TEXT,
    etf_large_manuel INTEGER CHECK (etf_large_manuel IN (0, 1))
);
"#,
    r#"
-- Version 0.4 : intérêts d'un livret relevés sur un relevé de la banque (montant réellement crédité). Ils
-- remplacent le calcul d'€scarcell pour leur année ; le calcul reste affiché pour comparaison.
CREATE TABLE interets_releves (
    compte_id     INTEGER NOT NULL REFERENCES comptes(id) ON DELETE CASCADE,
    annee         INTEGER NOT NULL,
    montant_cents INTEGER NOT NULL CHECK (montant_cents >= 0),
    PRIMARY KEY (compte_id, annee)
);
"#,
    r#"
-- Version 0.5 : relevés de valeur du PEA et du PEA-PME (évolution du patrimoine). « auto » : enregistré à
-- l'actualisation des cours ; « saisie » : valeur passée saisie par l'utilisateur, jamais remplacée par « auto ».
CREATE TABLE valorisations (
    date         TEXT NOT NULL,
    enveloppe    TEXT NOT NULL CHECK (enveloppe IN ('PEA', 'PEA_PME')),
    valeur_cents INTEGER NOT NULL CHECK (valeur_cents >= 0),
    origine      TEXT NOT NULL CHECK (origine IN ('auto', 'saisie')),
    PRIMARY KEY (date, enveloppe)
);
"#,
    r#"
-- Version 0.6 : référentiel des valeurs cotées sur Euronext (liste locale, éligibilité indicative). Une
-- valeur absente du dernier référentiel est marquée disparue, jamais supprimée. Les statuts forcés par
-- l'utilisateur priment et ne sont jamais écrasés par une mise à jour.
CREATE TABLE instruments (
    isin          TEXT NOT NULL,
    mic           TEXT NOT NULL,
    mnemonique    TEXT NOT NULL,
    symbole_yahoo TEXT,
    nom           TEXT NOT NULL,
    marche        TEXT NOT NULL,
    devise        TEXT NOT NULL,
    statut_pea    TEXT NOT NULL DEFAULT 'inconnu' CHECK (statut_pea IN ('probable', 'non', 'inconnu')),
    statut_pme    TEXT NOT NULL DEFAULT 'inconnu' CHECK (statut_pme IN ('declaree', 'non_declaree', 'inconnu')),
    forcage_pea   TEXT CHECK (forcage_pea IN ('oui', 'non')),
    forcage_pme   TEXT CHECK (forcage_pme IN ('oui', 'non')),
    disparue_le   TEXT,
    maj           TEXT NOT NULL,
    PRIMARY KEY (isin, mic)
);
CREATE INDEX instruments_par_mnemonique ON instruments(mnemonique);
CREATE INDEX instruments_par_nom ON instruments(nom);
"#,
    r#"
-- Version 0.6 : données fondamentales des sociétés (chiffres bruts ; les ratios sont calculés par €scarcell),
-- profil de la société et notes de l'utilisateur. Montants en unités de la devise de publication. Une
-- saisie manuelle (« manuel ») l'emporte champ par champ et n'est jamais remplacée par une récupération.
CREATE TABLE fondamentaux (
    isin                        TEXT NOT NULL,
    exercice                    INTEGER NOT NULL,
    source                      TEXT NOT NULL CHECK (source IN ('yahoo', 'manuel')),
    devise                      TEXT NOT NULL,
    chiffre_affaires      INTEGER,
    ebitda                INTEGER,
    resultat_operationnel INTEGER,
    resultat_net          INTEGER,
    dette_brute           INTEGER,
    tresorerie            INTEGER,
    capitaux_propres      INTEGER,
    actions                     INTEGER,
    dpa_micro                   INTEGER,
    recupere_le                 TEXT NOT NULL,
    PRIMARY KEY (isin, exercice, source)
);
CREATE TABLE profils_societes (
    isin       TEXT PRIMARY KEY,
    secteur    TEXT,
    industrie  TEXT,
    pays_siege TEXT,
    site       TEXT,
    source     TEXT NOT NULL CHECK (source IN ('yahoo', 'manuel')),
    maj        TEXT NOT NULL
);
CREATE TABLE notes_recherche (
    isin      TEXT PRIMARY KEY,
    these     TEXT,
    avantages TEXT,
    maj       TEXT NOT NULL
);
"#,
    r#"
-- Version 0.6 : critères personnels (aucun n'est créé par défaut) et liste de surveillance. Seuils numériques
-- en millionièmes ; « enveloppe » : portefeuille évalué pour un critère de portée « portefeuille ».
CREATE TABLE criteres (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    nom       TEXT NOT NULL,
    portee    TEXT NOT NULL CHECK (portee IN ('valeur', 'portefeuille')),
    mesure    TEXT NOT NULL,
    operateur TEXT NOT NULL CHECK (operateur IN ('lt', 'le', 'gt', 'ge', 'eq', 'ne')),
    seuil     TEXT NOT NULL,
    enveloppe TEXT NOT NULL DEFAULT 'TOUS' CHECK (enveloppe IN ('PEA', 'PEA_PME', 'TOUS')),
    actif     INTEGER NOT NULL DEFAULT 1,
    cree_le   TEXT NOT NULL
);
CREATE TABLE surveillance (
    isin       TEXT NOT NULL,
    mic        TEXT NOT NULL,
    note       TEXT,
    ajoutee_le TEXT NOT NULL,
    PRIMARY KEY (isin, mic)
);
"#,
    r#"
-- Version 0.6 : plan de versements. Répartition cible par valeur (poids en millionièmes) et paramètres du
-- plan, par enveloppe. Le plan n'enregistre aucune opération.
CREATE TABLE cibles_versement (
    enveloppe   TEXT NOT NULL CHECK (enveloppe IN ('PEA', 'PEA_PME')),
    isin        TEXT NOT NULL,
    poids_micro INTEGER NOT NULL CHECK (poids_micro > 0),
    PRIMARY KEY (enveloppe, isin)
);
CREATE TABLE plans_versement (
    enveloppe       TEXT PRIMARY KEY CHECK (enveloppe IN ('PEA', 'PEA_PME')),
    montant_cents   INTEGER NOT NULL CHECK (montant_cents > 0),
    frequence       TEXT NOT NULL CHECK (frequence IN ('mensuel', 'trimestriel')),
    ordre_min_cents INTEGER NOT NULL DEFAULT 0 CHECK (ordre_min_cents >= 0),
    tolerance_micro INTEGER NOT NULL DEFAULT 10000 CHECK (tolerance_micro > 0),
    maj             TEXT NOT NULL
);
"#,
    r#"
-- Version 0.6 : tracés sur les graphiques (ligne horizontale, droite, Fibonacci, rectangle). Clé : ISIN de
-- préférence (un mnémonique peut changer), sinon symbole. Points en coordonnées métier (horodatage, prix en
-- texte exact) ; aucune suppression en cascade.
CREATE TABLE traces (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    cle       TEXT NOT NULL,
    outil     TEXT NOT NULL CHECK (outil IN ('hline', 'trendline', 'fib', 'rect')),
    unite     TEXT NOT NULL CHECK (unite IN ('daily', 'weekly', 'monthly')),
    points    TEXT NOT NULL,
    style     TEXT NOT NULL,
    visible   INTEGER NOT NULL DEFAULT 1,
    cree_le   TEXT NOT NULL,
    maj       TEXT NOT NULL
);
CREATE INDEX traces_par_cle ON traces(cle);
"#,
    r#"
-- Version 0.7.5 : clôture de la séance précédente, lue avec le cours dans la même réponse de la source (variation
-- du jour). Vide pour un cours saisi à la main et pour les cours enregistrés avant la 0.7.5.
ALTER TABLE cours ADD COLUMN cloture_precedente_micro INTEGER;
"#,
    r#"
-- Version 0.7.5 : inflation et repères de marché, gardés hors ligne. Indice des prix de l'Insee (mois AAAA-MM,
-- valeur en millionièmes) ; clôtures journalières des repères (code du repère, symbole qui les a fournies).
CREATE TABLE ipc (
    mois         TEXT PRIMARY KEY,
    valeur_micro INTEGER NOT NULL CHECK (valeur_micro > 0)
);
CREATE TABLE reperes (
    code          TEXT NOT NULL,
    date          TEXT NOT NULL,
    cloture_micro INTEGER NOT NULL CHECK (cloture_micro > 0),
    PRIMARY KEY (code, date)
);
"#,
];

/// Tracé enregistré sur un graphique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceEnregistre {
    pub id: i64,
    pub outil: String,
    pub unite: String,
    pub points: String,
    pub style: String,
    pub visible: bool,
}

/// Paramètres du plan de versements d'une enveloppe.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanVersement {
    pub montant_cents: i64,
    /// « mensuel », « trimestriel » ou « unique » (0.8).
    pub frequence: String,
    /// Montant minimal d'un ordre propre au plan (réglages avancés) ; celui du courtier s'applique s'il est plus grand.
    pub ordre_min_cents: i64,
    /// Tolérance autour de la cible pour la projection (millionièmes ; 1 point = 10 000).
    pub tolerance_micro: i64,
}

/// Critère personnel de l'utilisateur.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Critere {
    #[serde(default)]
    pub id: i64,
    pub nom: String,
    /// « valeur » ou « portefeuille ».
    pub portee: String,
    /// Clé du catalogue des mesures.
    pub mesure: String,
    /// lt, le, gt, ge, eq ou ne.
    pub operateur: String,
    /// Millionièmes, « oui » ou « non », ou texte (secteur, pays).
    pub seuil: String,
    /// PEA, PEA_PME ou TOUS (portefeuille évalué).
    pub enveloppe: String,
    pub actif: bool,
}

/// Notes de l'utilisateur : thèse, avantages concurrentiels cochés (séparés par des virgules).
pub type NotesRecherche = (Option<String>, Option<String>);

/// Profil d'une société (récupéré ou saisi à la main).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ProfilSociete {
    pub secteur: Option<String>,
    pub industrie: Option<String>,
    pub pays_siege: Option<String>,
    pub site: Option<String>,
    pub source: String,
    pub maj: String,
}

/// Valeur du référentiel Euronext, telle qu'enregistrée.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LigneReferentiel {
    pub isin: String,
    pub mic: String,
    pub mnemonique: String,
    pub symbole_yahoo: Option<String>,
    pub nom: String,
    pub marche: String,
    pub devise: String,
    pub statut_pea: String,
    pub statut_pme: String,
    pub forcage_pea: Option<String>,
    pub forcage_pme: Option<String>,
    pub disparue_le: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Compte {
    pub id: i64,
    pub nom: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub etablissement: String,
    pub produit: Option<String>,
    pub ouverture: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Operation {
    #[serde(default)]
    pub id: i64,
    pub compte_id: i64,
    pub date: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub montant_cents: Option<i64>,
    pub isin: Option<String>,
    pub quantite_micro: Option<i64>,
    pub cours_micro: Option<i64>,
    #[serde(default)]
    pub frais_cents: i64,
    pub valeur_plan_cents: Option<i64>,
    pub libelle: Option<String>,
}

fn pea() -> String {
    "PEA".into()
}

/// Ligne du PEA ou du PEA-PME.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub id: i64,
    /// « PEA » ou « PEA_PME ».
    #[serde(default = "pea")]
    pub enveloppe: String,
    pub isin: Option<String>,
    pub symbole: String,
    pub nom: String,
    pub quantite_micro: i64,
    pub pru_micro: i64,
    /// Pays de la société (code ISO), pour la retenue à la source sur les dividendes.
    pub pays: Option<String>,
    /// Ligne calculée à partir du journal des achats et ventes importés.
    #[serde(default)]
    pub journal: bool,
}

/// Profil d'un titre : type et secteur d'après la source, corrections de l'utilisateur.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfilTitre {
    pub type_: Option<String>,
    pub secteur: Option<String>,
    /// Date de la dernière mise à jour (secondes Unix).
    pub maj: i64,
    pub secteur_manuel: Option<String>,
    pub etf_large_manuel: Option<bool>,
}

/// Dividende encaissé dans le PEA (opération de type dividende : montant net crédité).
#[derive(Clone, Debug, Serialize)]
pub struct DividendePercu {
    pub id: i64,
    pub date: String,
    pub isin: Option<String>,
    pub symbole: Option<String>,
    pub montant_cents: i64,
    pub libelle: Option<String>,
}

/// État final d'une ligne du PEA après rejeu du journal (quantité 0 : ligne soldée, supprimée).
#[derive(Clone, Debug)]
pub struct LignePeaCalculee {
    pub isin: String,
    pub quantite_micro: i64,
    pub pru_micro: i64,
    /// Symbole et nom d'une nouvelle ligne (une ligne existante garde les siens).
    pub symbole: String,
    pub nom: String,
}

/// Tout ce qu'un import écrit, préparé et contrôlé à l'avance : il est appliqué en une transaction.
#[derive(Clone, Debug, Default)]
pub struct PlanImport {
    pub fichier: String,
    pub lignes: i64,
    /// Comptes à ouvrir s'ils n'existent pas (type, nom, date d'ouverture).
    pub comptes: Vec<Compte>,
    /// Opérations avec le type de leur compte (le `compte_id` est retrouvé à l'écriture).
    pub operations: Vec<(String, Operation)>,
    /// État final des lignes du PEA touchées par l'import.
    pub lignes_pea: Vec<LignePeaCalculee>,
    /// Intérêts relevés des livrets : (type du compte, année, montant en centimes).
    pub interets: Vec<(String, i32, i64)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evenement {
    pub id: i64,
    pub symbole: String,
    /// "AG" ou "AUTRE"
    #[serde(rename = "type")]
    pub type_: String,
    pub date: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DernierCours {
    pub cours_micro: i64,
    /// Heure du cours (secondes Unix), 0 si inconnue.
    pub horodatage: i64,
    pub source: String,
    /// Clôture de la séance précédente, lue avec ce cours (0.7.5).
    pub cloture_precedente_micro: Option<i64>,
}

/// Source d'un cours saisi par l'utilisateur.
pub const SOURCE_SAISIE: &str = "saisie manuelle";

pub struct Store {
    conn: Connection,
    /// Base du mode démo (0.6.5) : données fictives, jetables.
    demo: bool,
}

/// Hors du mode démo, les identifiants réservés à la démo (ISIN `ZZDEMO…`) sont refusés à l'écriture. Déclencheurs
/// temporaires : propres à la connexion, ils ne modifient pas le fichier (aucune migration).
const REFUS_DEMO: &str = "
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_positions BEFORE INSERT ON main.positions
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_positions_maj BEFORE UPDATE OF isin ON main.positions
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_operations BEFORE INSERT ON main.operations
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_instruments BEFORE INSERT ON main.instruments
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_surveillance BEFORE INSERT ON main.surveillance
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
CREATE TEMP TRIGGER IF NOT EXISTS refus_demo_fondamentaux BEFORE INSERT ON main.fondamentaux
  WHEN NEW.isin LIKE 'ZZDEMO%' BEGIN SELECT RAISE(ABORT, 'identifiant réservé au mode démo'); END;
";

impl Store {
    /// Ouvre la base et applique les migrations en attente. Avant de migrer une base existante, une copie
    /// complète est faite à côté (`escarcell-avant-migration-v<version>-AAAAMMJJ-HHMMSS.db`, 5 dernières
    /// gardées) : sans copie réussie, rien n'est migré.
    pub fn ouvrir(chemin: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(chemin)?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > 0 && version < MIGRATIONS.len() as i64 {
            let dossier = chemin.parent().map(Path::to_path_buf).unwrap_or_default();
            let prefixe = format!("escarcell-avant-migration-v{version}-");
            let horodatage = crate::reglages::horodatage().1;
            let mut copie = dossier.join(format!("{prefixe}{horodatage}.db"));
            let mut n = 1;
            while copie.exists() {
                n += 1;
                copie = dossier.join(format!("{prefixe}{horodatage}-{n}.db"));
            }
            conn.execute("VACUUM INTO ?1", [copie.to_string_lossy().into_owned()])?;
            crate::reglages::garder_les_dernieres(&dossier, "escarcell-avant-migration-");
        }
        Self::initialiser(conn, false)
    }

    /// Crée la base du mode démo, toujours neuve : un fichier précédent (et ses fichiers WAL) est supprimé.
    pub fn creer_demo(chemin: &Path) -> Result<Self, StoreError> {
        for suffixe in ["", "-wal", "-shm"] {
            let f = std::path::PathBuf::from(format!("{}{suffixe}", chemin.display()));
            let _ = std::fs::remove_file(f);
        }
        Self::initialiser(Connection::open(chemin)?, true)
    }

    /// Base du mode démo ?
    pub fn est_demo(&self) -> bool {
        self.demo
    }

    #[cfg(test)]
    pub fn en_memoire() -> Result<Self, StoreError> {
        Self::initialiser(Connection::open_in_memory()?, false)
    }

    #[cfg(test)]
    pub fn en_memoire_demo() -> Result<Self, StoreError> {
        Self::initialiser(Connection::open_in_memory()?, true)
    }

    fn initialiser(conn: Connection, demo: bool) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        let mut s = Self { conn, demo };
        s.migrer()?;
        if !demo {
            s.conn.execute_batch(REFUS_DEMO)?;
        }
        Ok(s)
    }

    fn migrer(&mut self) -> Result<(), StoreError> {
        let version: i64 = self.conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version.max(0) as usize) {
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as i64)?;
            tx.commit()?;
        }
        Ok(())
    }

    /// Copie cohérente de toute la base dans `chemin` (le fichier ne doit pas exister).
    pub fn sauvegarder(&self, chemin: &Path) -> Result<(), StoreError> {
        self.conn.execute("VACUUM INTO ?1", [chemin.to_string_lossy().into_owned()])?;
        Ok(())
    }

    /// Empreinte des données (0.7) : change dès qu'une donnée change, mais pas pour les préférences d'affichage
    /// (thème, dernière page, masquage des montants) ni pour l'état de la sauvegarde automatique elle-même.
    /// Sert à ne pas refaire une sauvegarde automatique d'une base inchangée. Hachage FNV-1a 64 bits, stable
    /// d'une version à l'autre (pas de sécurité en jeu : seulement détecter un changement).
    pub fn empreinte_donnees(&self) -> Result<u64, StoreError> {
        const BASE: u64 = 0xcbf2_9ce4_8422_2325;
        const PREMIER: u64 = 0x0000_0100_0000_01b3;
        let mut h = BASE;
        let mut melanger = |octets: &[u8]| {
            for o in octets.iter().chain(std::iter::once(&0xff)) {
                h ^= u64::from(*o);
                h = h.wrapping_mul(PREMIER);
            }
        };
        let tables: Vec<String> = {
            let mut st = self.conn.prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )?;
            let lignes = st.query_map([], |r| r.get::<_, String>(0))?;
            lignes.collect::<Result<_, _>>()?
        };
        for t in tables {
            let colonnes: Vec<String> = {
                let mut st = self.conn.prepare(&format!("PRAGMA table_info(\"{t}\")"))?;
                let lignes = st.query_map([], |r| r.get::<_, String>(1))?;
                lignes.collect::<Result<_, _>>()?
            };
            if colonnes.is_empty() {
                continue;
            }
            let valeurs = colonnes.iter().map(|c| format!("quote(\"{c}\")")).collect::<Vec<_>>().join(" || '|' || ");
            let filtre = if t == "parametres" {
                " WHERE cle NOT LIKE 'interface.%' AND cle NOT LIKE 'affichage.%' AND cle NOT LIKE 'sauvegarde.auto.%'"
            } else {
                ""
            };
            melanger(t.as_bytes());
            let mut st = self.conn.prepare(&format!("SELECT {valeurs} FROM \"{t}\"{filtre} ORDER BY 1"))?;
            let lignes = st.query_map([], |r| r.get::<_, String>(0))?;
            for l in lignes {
                melanger(l?.as_bytes());
            }
        }
        Ok(h)
    }

    /// Date et heure locales de l'ordinateur, selon SQLite : « AAAA-MM-JJ-HHMMSS ».
    pub fn horodatage_local(&self) -> Result<String, StoreError> {
        Ok(self.conn.query_row("SELECT strftime('%Y-%m-%d-%H%M%S', 'now', 'localtime')", [], |r| r.get(0))?)
    }

    /// Version du schéma que cette version d'€scarcell sait lire (nombre de migrations).
    pub fn version_schema_connue() -> i64 {
        MIGRATIONS.len() as i64
    }

    /// Version du schéma de la base ouverte.
    pub fn version_schema(&self) -> Result<i64, StoreError> {
        Ok(self.conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
    }

    /// Version du schéma d'un fichier de sauvegarde (None si illisible).
    pub fn version_schema_fichier(chemin: &Path) -> Option<i64> {
        let c = Connection::open_with_flags(chemin, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        c.pragma_query_value(None, "user_version", |r| r.get(0)).ok()
    }

    /// Vérifie qu'un fichier est bien une sauvegarde €scarcell.
    pub fn est_sauvegarde(chemin: &Path) -> bool {
        let Ok(c) = Connection::open_with_flags(chemin, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY) else {
            return false;
        };
        c.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('comptes', 'operations', 'cours')",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n == 3)
        .unwrap_or(false)
    }

    /// Remplace toutes les données par celles de la sauvegarde, puis met le schéma à jour.
    pub fn restaurer(&mut self, chemin: &Path) -> Result<(), StoreError> {
        self.conn.restore(rusqlite::DatabaseName::Main, chemin, None::<fn(rusqlite::backup::Progress)>)?;
        self.migrer()
    }

    /// Efface toutes les données (le schéma est conservé).
    pub fn effacer_tout(&mut self) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "DELETE FROM operations; DELETE FROM imports; DELETE FROM positions; \
             DELETE FROM comptes; DELETE FROM cours; DELETE FROM parametres; \
             DELETE FROM dividendes; DELETE FROM dividendes_ignores; DELETE FROM profils_titres; DELETE FROM infos_titres; DELETE FROM evenements; DELETE FROM valorisations; DELETE FROM instruments; DELETE FROM fondamentaux; DELETE FROM profils_societes; DELETE FROM notes_recherche; DELETE FROM criteres; DELETE FROM surveillance; DELETE FROM cibles_versement; DELETE FROM plans_versement; DELETE FROM traces; DELETE FROM ipc; DELETE FROM reperes;",
        )?;
        tx.commit()?;
        self.conn.execute_batch("VACUUM;")?;
        Ok(())
    }

    pub fn comptes(&self) -> Result<Vec<Compte>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT id, nom, type, etablissement, produit, ouverture FROM comptes WHERE cloture IS NULL ORDER BY type, nom",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Compte {
                id: r.get(0)?,
                nom: r.get(1)?,
                type_: r.get(2)?,
                etablissement: r.get(3)?,
                produit: r.get(4)?,
                ouverture: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_compte(&self, c: &Compte) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO comptes (nom, type, etablissement, produit, ouverture) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![c.nom, c.type_, c.etablissement, c.produit, c.ouverture],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn operations(&self, compte_id: i64) -> Result<Vec<Operation>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT id, compte_id, date, type, montant_cents, isin, quantite_micro, cours_micro, frais_cents, valeur_plan_cents, libelle
             FROM operations WHERE compte_id = ?1 ORDER BY date, id",
        )?;
        let rows = st.query_map([compte_id], |r| {
            Ok(Operation {
                id: r.get(0)?,
                compte_id: r.get(1)?,
                date: r.get(2)?,
                type_: r.get(3)?,
                montant_cents: r.get(4)?,
                isin: r.get(5)?,
                quantite_micro: r.get(6)?,
                cours_micro: r.get(7)?,
                frais_cents: r.get(8)?,
                valeur_plan_cents: r.get(9)?,
                libelle: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_operation(&self, o: &Operation) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO operations (compte_id, date, type, montant_cents, isin, quantite_micro, cours_micro, frais_cents, valeur_plan_cents, libelle)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                o.compte_id,
                o.date,
                o.type_,
                o.montant_cents,
                o.isin,
                o.quantite_micro,
                o.cours_micro,
                o.frais_cents,
                o.valeur_plan_cents,
                o.libelle
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn supprimer_operation(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM operations WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Dernier cours connu d'un titre (clé : symbole de cotation, ou ISIN pour les anciennes saisies).
    pub fn dernier_cours(&self, cle: &str) -> Result<Option<DernierCours>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT cours_micro, COALESCE(horodatage, 0), source, cloture_precedente_micro FROM cours WHERE isin = ?1
                 ORDER BY date DESC, COALESCE(horodatage, 0) DESC LIMIT 1",
                [cle],
                |r| {
                    Ok(DernierCours {
                        cours_micro: r.get(0)?,
                        horodatage: r.get(1)?,
                        source: r.get(2)?,
                        cloture_precedente_micro: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    /// Enregistre un cours horodaté, sans clôture précédente (saisie, tests) ; un seul cours par jour et par titre.
    pub fn enregistrer_cotation(
        &self,
        cle: &str,
        cours_micro: i64,
        horodatage: i64,
        source: &str,
    ) -> Result<(), StoreError> {
        self.enregistrer_cotation_complete(cle, cours_micro, None, horodatage, source)
    }

    /// Enregistre un cours et la clôture de la séance précédente lue dans la même réponse. Le cours du jour
    /// remplace le précédent du même jour, clôture comprise (jamais un mélange de deux réponses).
    pub fn enregistrer_cotation_complete(
        &self,
        cle: &str,
        cours_micro: i64,
        cloture_precedente_micro: Option<i64>,
        horodatage: i64,
        source: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO cours (isin, date, cours_micro, source, horodatage, cloture_precedente_micro)
             VALUES (?1, date(?3, 'unixepoch'), ?2, ?4, ?3, ?5)
             ON CONFLICT(isin, date) DO UPDATE SET cours_micro = excluded.cours_micro, source = excluded.source,
                                                   horodatage = excluded.horodatage,
                                                   cloture_precedente_micro = excluded.cloture_precedente_micro",
            params![cle, cours_micro, horodatage, source, cloture_precedente_micro],
        )?;
        Ok(())
    }

    /// Indice des prix de l'Insee : remplacé en entier par une lecture complète (0.7.5).
    pub fn remplacer_ipc(&mut self, valeurs: &[(String, i64)]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM ipc", [])?;
        for (mois, v) in valeurs {
            tx.execute("INSERT INTO ipc (mois, valeur_micro) VALUES (?1, ?2)", params![mois, v])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn ipc(&self) -> Result<Vec<(String, i64)>, StoreError> {
        let mut st = self.conn.prepare("SELECT mois, valeur_micro FROM ipc ORDER BY mois")?;
        let lignes = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Clôtures d'un repère : remplacées en entier par un historique complet (0.7.5).
    pub fn remplacer_repere(&mut self, code: &str, points: &[(String, i64)]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM reperes WHERE code = ?1", [code])?;
        for (date, v) in points {
            tx.execute("INSERT INTO reperes (code, date, cloture_micro) VALUES (?1, ?2, ?3)", params![code, date, v])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn repere(&self, code: &str) -> Result<Vec<(String, i64)>, StoreError> {
        let mut st = self.conn.prepare("SELECT date, cloture_micro FROM reperes WHERE code = ?1 ORDER BY date")?;
        let lignes = st.query_map([code], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Lignes d'une enveloppe (« PEA » ou « PEA_PME »). La colonne `devise` (toujours « EUR ») est conservée
    /// pour la compatibilité des sauvegardes, mais n'est plus lue.
    pub fn positions(&self, enveloppe: &str) -> Result<Vec<Position>, StoreError> {
        Ok(self.toutes_positions()?.into_iter().filter(|p| p.enveloppe == enveloppe).collect())
    }

    /// Lignes du PEA et du PEA-PME.
    pub fn toutes_positions(&self) -> Result<Vec<Position>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT id, enveloppe, isin, symbole, nom, quantite_micro, pru_micro, pays, journal FROM positions
             WHERE enveloppe IN ('PEA', 'PEA_PME') ORDER BY nom, id",
        )?;
        let rows = st.query_map([], |r| {
            Ok(Position {
                id: r.get(0)?,
                enveloppe: r.get(1)?,
                isin: r.get(2)?,
                symbole: r.get(3)?,
                nom: r.get(4)?,
                quantite_micro: r.get(5)?,
                pru_micro: r.get(6)?,
                pays: r.get(7)?,
                journal: r.get::<_, i64>(8)? != 0,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_position(&self, p: &Position) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro, pays, devise, journal)
             VALUES (?8, ?1, ?2, ?3, ?4, ?5, ?6, 'EUR', ?7)",
            params![p.isin, p.symbole, p.nom, p.quantite_micro, p.pru_micro, p.pays, p.journal as i64, p.enveloppe],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn modifier_position(
        &self,
        id: i64,
        quantite_micro: i64,
        pru_micro: i64,
        pays: Option<&str>,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE positions SET quantite_micro = ?2, pru_micro = ?3, pays = ?4 WHERE id = ?1",
            params![id, quantite_micro, pru_micro, pays],
        )?;
        Ok(())
    }

    /// Remplace l'historique des dividendes d'un titre (date ISO, montant par action en millionièmes).
    pub fn remplacer_dividendes(&mut self, symbole: &str, versements: &[(String, i64)]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM dividendes WHERE symbole = ?1", [symbole])?;
        for (date, montant) in versements {
            tx.execute(
                "INSERT OR REPLACE INTO dividendes (symbole, date, montant_micro) VALUES (?1, ?2, ?3)",
                params![symbole, date, montant],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn dividendes(&self, symbole: &str) -> Result<Vec<(String, i64)>, StoreError> {
        let mut st =
            self.conn.prepare("SELECT date, montant_micro FROM dividendes WHERE symbole = ?1 ORDER BY date")?;
        let rows = st.query_map([symbole], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn definir_infos_titre(
        &self,
        symbole: &str,
        cours_un_an_micro: Option<i64>,
        maj: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO infos_titres (symbole, cours_un_an_micro, maj) VALUES (?1, ?2, ?3) \
             ON CONFLICT(symbole) DO UPDATE SET cours_un_an_micro = excluded.cours_un_an_micro, maj = excluded.maj",
            params![symbole, cours_un_an_micro, maj],
        )?;
        Ok(())
    }

    /// Cours d'il y a un an et date de mise à jour des informations du titre.
    pub fn infos_titre(&self, symbole: &str) -> Result<Option<(Option<i64>, i64)>, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT cours_un_an_micro, maj FROM infos_titres WHERE symbole = ?1", [symbole], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?)
    }

    pub fn evenements(&self) -> Result<Vec<Evenement>, StoreError> {
        let mut st = self.conn.prepare("SELECT id, symbole, type, date, note FROM evenements ORDER BY date")?;
        let rows = st.query_map([], |r| {
            Ok(Evenement { id: r.get(0)?, symbole: r.get(1)?, type_: r.get(2)?, date: r.get(3)?, note: r.get(4)? })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_evenement(&self, e: &Evenement) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO evenements (symbole, type, date, note) VALUES (?1, ?2, ?3, ?4)",
            params![e.symbole, e.type_, e.date, e.note],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn supprimer_evenement(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM evenements WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn supprimer_position(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM positions WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Paramètres dont la clé commence par `prefixe`, triés par clé.
    pub fn parametres(&self, prefixe: &str) -> Result<Vec<(String, String)>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT cle, valeur FROM parametres WHERE substr(cle, 1, length(?1)) = ?1 ORDER BY cle")?;
        let rows = st.query_map([prefixe], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn supprimer_parametre(&self, cle: &str) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM parametres WHERE cle = ?1", [cle])?;
        Ok(())
    }

    // ---------- Import CSV ----------

    /// Applique un import en une seule transaction : tout ou rien. Rend le numéro de l'import.
    pub fn importer(&mut self, plan: &PlanImport) -> Result<i64, StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("INSERT INTO imports (fichier, lignes) VALUES (?1, ?2)", params![plan.fichier, plan.lignes])?;
        let import_id = tx.last_insert_rowid();
        for c in &plan.comptes {
            let existe: i64 =
                tx.query_row("SELECT count(*) FROM comptes WHERE type = ?1 AND cloture IS NULL", [&c.type_], |r| {
                    r.get(0)
                })?;
            if existe == 0 {
                tx.execute(
                    "INSERT INTO comptes (nom, type, etablissement, produit, ouverture) VALUES (?1, ?2, '', NULL, ?3)",
                    params![c.nom, c.type_, c.ouverture],
                )?;
            }
        }
        for (type_compte, o) in &plan.operations {
            let compte_id: i64 = tx.query_row(
                "SELECT id FROM comptes WHERE type = ?1 AND cloture IS NULL ORDER BY id LIMIT 1",
                [type_compte],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT INTO operations (compte_id, date, type, montant_cents, isin, quantite_micro, cours_micro, frais_cents, libelle, import_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    compte_id,
                    o.date,
                    o.type_,
                    o.montant_cents,
                    o.isin,
                    o.quantite_micro,
                    o.cours_micro,
                    o.frais_cents,
                    o.libelle,
                    import_id
                ],
            )?;
        }
        for (type_compte, annee, montant) in &plan.interets {
            let compte_id: i64 = tx.query_row(
                "SELECT id FROM comptes WHERE type = ?1 AND cloture IS NULL ORDER BY id LIMIT 1",
                [type_compte],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT INTO interets_releves (compte_id, annee, montant_cents) VALUES (?1, ?2, ?3)
                 ON CONFLICT(compte_id, annee) DO UPDATE SET montant_cents = excluded.montant_cents",
                params![compte_id, i64::from(*annee), montant],
            )?;
        }
        for l in &plan.lignes_pea {
            // Les lignes saisies à la main pour ce titre sont remplacées par la ligne calculée (pays gardé).
            let pays: Option<String> = tx
                .query_row(
                    "SELECT pays FROM positions WHERE isin = ?1 AND pays IS NOT NULL ORDER BY journal DESC, id LIMIT 1",
                    [&l.isin],
                    |r| r.get(0),
                )
                .optional()?;
            let ancien: Option<(String, String)> = tx
                .query_row(
                    "SELECT symbole, nom FROM positions WHERE isin = ?1 ORDER BY journal DESC, id LIMIT 1",
                    [&l.isin],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            ecrire_ligne_journal(&tx, l, ancien, pays)?;
        }
        tx.commit()?;
        Ok(import_id)
    }

    /// Applique l'import d'une photo du portefeuille en une transaction : lignes mises à jour (les anciennes,
    /// identifiées, sont remplacées), nouvelles lignes, lignes supprimées. Seules les lignes saisies à la main
    /// sont touchées.
    pub fn importer_positions(
        &mut self,
        mises_a_jour: &[(Vec<i64>, Position)],
        nouvelles: &[Position],
        supprimees: &[i64],
    ) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        let ecrites = mises_a_jour.iter().map(|(a, p)| (a.as_slice(), p)).chain(nouvelles.iter().map(|p| (&[][..], p)));
        for id in supprimees.iter().chain(mises_a_jour.iter().flat_map(|(a, _)| a)) {
            tx.execute("DELETE FROM positions WHERE id = ?1 AND journal = 0", [id])?;
        }
        for (_, p) in ecrites {
            tx.execute(
                "INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro, pays, devise, journal)
                 VALUES (?7, ?1, ?2, ?3, ?4, ?5, ?6, 'EUR', 0)",
                params![p.isin, p.symbole, p.nom, p.quantite_micro, p.pru_micro, p.pays, p.enveloppe],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    // ---------- Profils des titres ----------

    pub fn profil(&self, symbole: &str) -> Result<Option<ProfilTitre>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT type, secteur, maj, secteur_manuel, etf_large_manuel FROM profils_titres WHERE symbole = ?1",
                [symbole],
                |r| {
                    Ok(ProfilTitre {
                        type_: r.get(0)?,
                        secteur: r.get(1)?,
                        maj: r.get(2)?,
                        secteur_manuel: r.get(3)?,
                        etf_large_manuel: r.get::<_, Option<i64>>(4)?.map(|v| v != 0),
                    })
                },
            )
            .optional()?)
    }

    /// Profil venu de la source : les corrections de l'utilisateur sont gardées.
    pub fn enregistrer_profil(
        &self,
        symbole: &str,
        type_: &str,
        secteur: Option<&str>,
        maj: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO profils_titres (symbole, type, secteur, maj) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(symbole) DO UPDATE SET type = excluded.type, secteur = excluded.secteur, maj = excluded.maj",
            params![symbole, type_, secteur, maj],
        )?;
        Ok(())
    }

    /// Correction de l'utilisateur (`None` : retour à la valeur d'origine).
    pub fn corriger_profil(
        &self,
        symbole: &str,
        secteur: Option<&str>,
        etf_large: Option<bool>,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO profils_titres (symbole, secteur_manuel, etf_large_manuel) VALUES (?1, ?2, ?3)
             ON CONFLICT(symbole) DO UPDATE SET secteur_manuel = excluded.secteur_manuel,
                                                etf_large_manuel = excluded.etf_large_manuel",
            params![symbole, secteur, etf_large.map(|b| b as i64)],
        )?;
        Ok(())
    }

    /// Total des versements enregistrés dans le PEA (opérations de type versement).
    pub fn versements_pea(&self) -> Result<i64, StoreError> {
        self.versements_plan("PEA")
    }

    /// Total des versements bruts enregistrés dans un plan (« PEA » ou « PEA_PME »).
    pub fn versements_plan(&self, type_compte: &str) -> Result<i64, StoreError> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(o.montant_cents), 0) FROM operations o JOIN comptes c ON c.id = o.compte_id
             WHERE c.type = ?1 AND o.type = 'VERSEMENT'",
            [type_compte],
            |r| r.get(0),
        )?)
    }

    // ---------- Dividendes encaissés ----------

    /// Dividendes encaissés dans un plan (« PEA » ou « PEA_PME »), par date.
    pub fn dividendes_percus(&self, type_compte: &str) -> Result<Vec<DividendePercu>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT o.id, o.date, o.isin, o.symbole, o.montant_cents, o.libelle
             FROM operations o JOIN comptes c ON c.id = o.compte_id
             WHERE c.type = ?1 AND o.type = 'DIVIDENDE' AND o.montant_cents IS NOT NULL
             ORDER BY o.date, o.id",
        )?;
        let rows = st.query_map([type_compte], |r| {
            Ok(DividendePercu {
                id: r.get(0)?,
                date: r.get(1)?,
                isin: r.get(2)?,
                symbole: r.get(3)?,
                montant_cents: r.get(4)?,
                libelle: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Enregistre un dividende encaissé (montant net) dans un plan (« PEA » ou « PEA_PME ») ; le compte est
    /// ouvert s'il n'existe pas.
    pub fn ajouter_dividende(
        &mut self,
        type_compte: &str,
        date: &str,
        isin: Option<&str>,
        symbole: &str,
        montant_cents: i64,
        libelle: &str,
    ) -> Result<i64, StoreError> {
        let tx = self.conn.transaction()?;
        let compte: Option<i64> = tx
            .query_row(
                "SELECT id FROM comptes WHERE type = ?1 AND cloture IS NULL ORDER BY id LIMIT 1",
                [type_compte],
                |r| r.get(0),
            )
            .optional()?;
        let compte = match compte {
            Some(id) => id,
            None => {
                let nom = if type_compte == "PEA_PME" { "PEA-PME" } else { "PEA" };
                tx.execute(
                    "INSERT INTO comptes (nom, type, etablissement, produit, ouverture) VALUES (?1, ?2, '', NULL, ?3)",
                    params![nom, type_compte, date],
                )?;
                tx.last_insert_rowid()
            }
        };
        tx.execute(
            "INSERT INTO operations (compte_id, date, type, montant_cents, isin, symbole, frais_cents, libelle)
             VALUES (?1, ?2, 'DIVIDENDE', ?3, ?4, ?5, 0, ?6)",
            params![compte, date, montant_cents, isin, symbole, libelle],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }

    /// Supprime un dividende encaissé (et rien d'autre).
    pub fn supprimer_dividende(&self, id: i64) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM operations WHERE id = ?1 AND type = 'DIVIDENDE'", [id])?;
        Ok(())
    }

    /// Détachement que l'utilisateur ne veut pas enregistrer : il n'est plus proposé.
    pub fn ignorer_dividende(&self, symbole: &str, date: &str) -> Result<(), StoreError> {
        self.conn
            .execute("INSERT OR IGNORE INTO dividendes_ignores (symbole, date) VALUES (?1, ?2)", [symbole, date])?;
        Ok(())
    }

    pub fn dividendes_ignores(&self) -> Result<Vec<(String, String)>, StoreError> {
        let mut st = self.conn.prepare("SELECT symbole, date FROM dividendes_ignores")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Supprime une ligne du PEA calculée par le journal, avec les achats et ventes de ce titre.
    pub fn supprimer_ligne_journal(&mut self, id: i64) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        let isin: Option<String> =
            tx.query_row("SELECT isin FROM positions WHERE id = ?1", [id], |r| r.get(0)).optional()?.flatten();
        if let Some(isin) = isin {
            tx.execute(
                "DELETE FROM operations WHERE isin = ?1 AND type IN ('ACHAT', 'VENTE')
                 AND compte_id IN (SELECT id FROM comptes WHERE type = 'PEA')",
                [&isin],
            )?;
            tx.execute("DELETE FROM positions WHERE isin = ?1 AND journal = 1", [&isin])?;
        }
        tx.execute("DELETE FROM positions WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    /// Enregistre la valeur d'une enveloppe à une date. Une valeur « auto » ne remplace jamais une valeur saisie.
    pub fn enregistrer_valorisation(
        &self,
        date: &str,
        enveloppe: &str,
        valeur_cents: i64,
        origine: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO valorisations (date, enveloppe, valeur_cents, origine) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(date, enveloppe) DO UPDATE SET valeur_cents = excluded.valeur_cents, origine = excluded.origine
             WHERE valorisations.origine = 'auto' OR excluded.origine = 'saisie'",
            params![date, enveloppe, valeur_cents, origine],
        )?;
        Ok(())
    }

    /// Relevés de valeur du PEA et du PEA-PME : (date, enveloppe, valeur en centimes, origine), par date.
    pub fn valorisations(&self) -> Result<Vec<(String, String, i64, String)>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT date, enveloppe, valeur_cents, origine FROM valorisations ORDER BY date, enveloppe")?;
        let lignes = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Remplace le référentiel par une nouvelle liste : valeurs ajoutées ou mises à jour (les statuts forcés
    /// sont gardés), valeurs absentes marquées disparues (jamais supprimées), le tout en une transaction.
    pub fn remplacer_referentiel(&mut self, lignes: &[LigneReferentiel], jour: &str) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("CREATE TEMP TABLE IF NOT EXISTS presents (isin TEXT, mic TEXT, PRIMARY KEY (isin, mic))", [])?;
        tx.execute("DELETE FROM presents", [])?;
        for l in lignes {
            tx.execute(
                "INSERT INTO instruments (isin, mic, mnemonique, symbole_yahoo, nom, marche, devise, statut_pea, statut_pme, maj)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(isin, mic) DO UPDATE SET mnemonique = excluded.mnemonique,
                   symbole_yahoo = excluded.symbole_yahoo, nom = excluded.nom, marche = excluded.marche,
                   devise = excluded.devise, statut_pea = excluded.statut_pea, statut_pme = excluded.statut_pme,
                   disparue_le = NULL, maj = excluded.maj",
                params![l.isin, l.mic, l.mnemonique, l.symbole_yahoo, l.nom, l.marche, l.devise, l.statut_pea, l.statut_pme, jour],
            )?;
            tx.execute("INSERT OR IGNORE INTO presents (isin, mic) VALUES (?1, ?2)", params![l.isin, l.mic])?;
        }
        tx.execute(
            "UPDATE instruments SET disparue_le = ?1
             WHERE disparue_le IS NULL
               AND NOT EXISTS (SELECT 1 FROM presents p WHERE p.isin = instruments.isin AND p.mic = instruments.mic)",
            [jour],
        )?;
        tx.execute("DELETE FROM presents", [])?;
        tx.commit()?;
        Ok(())
    }

    /// Statut PEA-PME d'après la liste Euronext : « declaree » pour les ISIN de la liste, « non_declaree » pour les
    /// autres (les statuts forcés, dans une autre colonne, ne sont pas touchés).
    pub fn appliquer_liste_pea_pme(&mut self, isins: &[String]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE instruments SET statut_pme = 'non_declaree'", [])?;
        for i in isins {
            tx.execute("UPDATE instruments SET statut_pme = 'declaree' WHERE isin = ?1", [i])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Toutes les valeurs du référentiel, disparues comprises.
    pub fn referentiel(&self) -> Result<Vec<LigneReferentiel>, StoreError> {
        self.lignes_referentiel("", "")
    }

    /// Cotations d'un ISIN dans le référentiel.
    pub fn referentiel_isin(&self, isin: &str) -> Result<Vec<LigneReferentiel>, StoreError> {
        self.lignes_referentiel("WHERE isin = ?1", isin)
    }

    fn lignes_referentiel(&self, filtre: &str, isin: &str) -> Result<Vec<LigneReferentiel>, StoreError> {
        let mut st = self.conn.prepare(&format!(
            "SELECT isin, mic, mnemonique, symbole_yahoo, nom, marche, devise, statut_pea, statut_pme, forcage_pea,
                    forcage_pme, disparue_le
             FROM instruments {filtre} ORDER BY nom, mic"
        ))?;
        let conv = |r: &rusqlite::Row<'_>| {
            Ok(LigneReferentiel {
                isin: r.get(0)?,
                mic: r.get(1)?,
                mnemonique: r.get(2)?,
                symbole_yahoo: r.get(3)?,
                nom: r.get(4)?,
                marche: r.get(5)?,
                devise: r.get(6)?,
                statut_pea: r.get(7)?,
                statut_pme: r.get(8)?,
                forcage_pea: r.get(9)?,
                forcage_pme: r.get(10)?,
                disparue_le: r.get(11)?,
            })
        };
        let lignes: Vec<LigneReferentiel> = if filtre.is_empty() {
            st.query_map([], conv)?.collect::<Result<_, _>>()?
        } else {
            st.query_map([isin], conv)?.collect::<Result<_, _>>()?
        };
        Ok(lignes)
    }

    /// Statut forcé par l'utilisateur pour toutes les cotations d'un ISIN (`plan` : « pea » ou « pme » ;
    /// `None` rend la main au calcul).
    pub fn forcer_eligibilite(&self, isin: &str, plan: &str, forcage: Option<&str>) -> Result<usize, StoreError> {
        let sql = match plan {
            "pea" => "UPDATE instruments SET forcage_pea = ?2 WHERE isin = ?1",
            _ => "UPDATE instruments SET forcage_pme = ?2 WHERE isin = ?1",
        };
        Ok(self.conn.execute(sql, params![isin, forcage])?)
    }

    /// Exercices enregistrés pour un ISIN : (source, chiffres, date de récupération), par exercice.
    pub fn exercices(&self, isin: &str) -> Result<Vec<(String, Exercice, String)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT source, exercice, devise, chiffre_affaires, ebitda, resultat_operationnel,
                    resultat_net, dette_brute, tresorerie, capitaux_propres, actions, dpa_micro,
                    recupere_le
             FROM fondamentaux WHERE isin = ?1 ORDER BY exercice, source",
        )?;
        let lignes = st.query_map([isin], |r| {
            Ok((
                r.get::<_, String>(0)?,
                Exercice {
                    annee: r.get::<_, i64>(1)? as i32,
                    devise: r.get(2)?,
                    chiffre_affaires: r.get(3)?,
                    ebitda: r.get(4)?,
                    resultat_operationnel: r.get(5)?,
                    resultat_net: r.get(6)?,
                    dette_brute: r.get(7)?,
                    tresorerie: r.get(8)?,
                    capitaux_propres: r.get(9)?,
                    actions: r.get(10)?,
                    dpa: r.get::<_, Option<i64>>(11)?.map(Price::from_micro),
                },
                r.get::<_, String>(12)?,
            ))
        })?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn enregistrer_exercice(&self, isin: &str, source: &str, e: &Exercice, jour: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO fondamentaux (isin, exercice, source, devise, chiffre_affaires, ebitda,
                 resultat_operationnel, resultat_net, dette_brute, tresorerie,
                 capitaux_propres, actions, dpa_micro, recupere_le)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                isin,
                e.annee as i64,
                source,
                e.devise,
                e.chiffre_affaires,
                e.ebitda,
                e.resultat_operationnel,
                e.resultat_net,
                e.dette_brute,
                e.tresorerie,
                e.capitaux_propres,
                e.actions,
                e.dpa.map(|d| d.micro()),
                jour
            ],
        )?;
        Ok(())
    }

    pub fn supprimer_exercice(&self, isin: &str, annee: i32, source: &str) -> Result<usize, StoreError> {
        Ok(self.conn.execute(
            "DELETE FROM fondamentaux WHERE isin = ?1 AND exercice = ?2 AND source = ?3",
            params![isin, annee as i64, source],
        )?)
    }

    /// Profil de la société : (secteur, industrie, pays du siège, site, source, mise à jour).
    pub fn profil_societe(&self, isin: &str) -> Result<Option<ProfilSociete>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT secteur, industrie, pays_siege, site, source, maj FROM profils_societes WHERE isin = ?1",
                [isin],
                |r| {
                    Ok(ProfilSociete {
                        secteur: r.get(0)?,
                        industrie: r.get(1)?,
                        pays_siege: r.get(2)?,
                        site: r.get(3)?,
                        source: r.get(4)?,
                        maj: r.get(5)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn enregistrer_profil_societe(&self, isin: &str, p: &ProfilSociete) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO profils_societes (isin, secteur, industrie, pays_siege, site, source, maj)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![isin, p.secteur, p.industrie, p.pays_siege, p.site, p.source, p.maj],
        )?;
        Ok(())
    }

    /// Notes de l'utilisateur sur une valeur : (thèse, avantages concurrentiels cochés séparés par des virgules).
    pub fn notes_recherche(&self, isin: &str) -> Result<Option<NotesRecherche>, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT these, avantages FROM notes_recherche WHERE isin = ?1", [isin], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?)
    }

    pub fn enregistrer_notes_recherche(
        &self,
        isin: &str,
        these: Option<&str>,
        avantages: &str,
        jour: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO notes_recherche (isin, these, avantages, maj) VALUES (?1, ?2, ?3, ?4)",
            params![isin, these, avantages, jour],
        )?;
        Ok(())
    }

    pub fn criteres(&self) -> Result<Vec<Critere>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT id, nom, portee, mesure, operateur, seuil, enveloppe, actif FROM criteres ORDER BY portee DESC, id",
        )?;
        let lignes = st.query_map([], |r| {
            Ok(Critere {
                id: r.get(0)?,
                nom: r.get(1)?,
                portee: r.get(2)?,
                mesure: r.get(3)?,
                operateur: r.get(4)?,
                seuil: r.get(5)?,
                enveloppe: r.get(6)?,
                actif: r.get::<_, i64>(7)? != 0,
            })
        })?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_critere(&self, c: &Critere, jour: &str) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO criteres (nom, portee, mesure, operateur, seuil, enveloppe, actif, cree_le)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![c.nom, c.portee, c.mesure, c.operateur, c.seuil, c.enveloppe, c.actif as i64, jour],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn activer_critere(&self, id: i64, actif: bool) -> Result<usize, StoreError> {
        Ok(self.conn.execute("UPDATE criteres SET actif = ?2 WHERE id = ?1", params![id, actif as i64])?)
    }

    pub fn supprimer_critere(&self, id: i64) -> Result<usize, StoreError> {
        Ok(self.conn.execute("DELETE FROM criteres WHERE id = ?1", [id])?)
    }

    /// Liste de surveillance : (isin, mic, note), par date d'ajout.
    pub fn surveillance(&self) -> Result<Vec<(String, String, Option<String>)>, StoreError> {
        let mut st = self.conn.prepare("SELECT isin, mic, note FROM surveillance ORDER BY ajoutee_le, isin")?;
        let lignes = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_surveillance(
        &self,
        isin: &str,
        mic: &str,
        note: Option<&str>,
        jour: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO surveillance (isin, mic, note, ajoutee_le) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(isin, mic) DO UPDATE SET note = excluded.note",
            params![isin, mic, note, jour],
        )?;
        Ok(())
    }

    pub fn retirer_surveillance(&self, isin: &str) -> Result<usize, StoreError> {
        Ok(self.conn.execute("DELETE FROM surveillance WHERE isin = ?1", [isin])?)
    }

    /// Répartition cible d'une enveloppe : (isin, poids en millionièmes).
    pub fn cibles_versement(&self, enveloppe: &str) -> Result<Vec<(String, i64)>, StoreError> {
        let mut st = self.conn.prepare(
            "SELECT isin, poids_micro FROM cibles_versement WHERE enveloppe = ?1 ORDER BY poids_micro DESC, isin",
        )?;
        let lignes = st.query_map([enveloppe], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Remplace la répartition cible d'une enveloppe.
    pub fn remplacer_cibles_versement(&mut self, enveloppe: &str, cibles: &[(String, i64)]) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM cibles_versement WHERE enveloppe = ?1", [enveloppe])?;
        for (isin, poids) in cibles {
            tx.execute(
                "INSERT INTO cibles_versement (enveloppe, isin, poids_micro) VALUES (?1, ?2, ?3)",
                params![enveloppe, isin, poids],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn plan_versement(&self, enveloppe: &str) -> Result<Option<PlanVersement>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT montant_cents, frequence, ordre_min_cents, tolerance_micro FROM plans_versement WHERE enveloppe = ?1",
                [enveloppe],
                |r| {
                    Ok(PlanVersement {
                        montant_cents: r.get(0)?,
                        frequence: r.get(1)?,
                        ordre_min_cents: r.get(2)?,
                        tolerance_micro: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn enregistrer_plan_versement(&self, enveloppe: &str, p: &PlanVersement, jour: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO plans_versement (enveloppe, montant_cents, frequence, ordre_min_cents, tolerance_micro, maj)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![enveloppe, p.montant_cents, p.frequence, p.ordre_min_cents, p.tolerance_micro, jour],
        )?;
        Ok(())
    }

    /// Tracés d'un titre : (id, outil, unité d'origine, points, style, visible).
    pub fn traces(&self, cle: &str) -> Result<Vec<TraceEnregistre>, StoreError> {
        let mut st = self
            .conn
            .prepare("SELECT id, outil, unite, points, style, visible FROM traces WHERE cle = ?1 ORDER BY id")?;
        let lignes = st.query_map([cle], |r| {
            Ok(TraceEnregistre {
                id: r.get(0)?,
                outil: r.get(1)?,
                unite: r.get(2)?,
                points: r.get(3)?,
                style: r.get(4)?,
                visible: r.get::<_, i64>(5)? != 0,
            })
        })?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_trace(
        &self,
        cle: &str,
        outil: &str,
        unite: &str,
        points: &str,
        style: &str,
        jour: &str,
    ) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO traces (cle, outil, unite, points, style, visible, cree_le, maj) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)",
            params![cle, outil, unite, points, style, jour],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn modifier_style_trace(&self, id: i64, style: &str, jour: &str) -> Result<usize, StoreError> {
        Ok(self.conn.execute("UPDATE traces SET style = ?2, maj = ?3 WHERE id = ?1", params![id, style, jour])?)
    }

    pub fn supprimer_trace(&self, id: i64) -> Result<usize, StoreError> {
        Ok(self.conn.execute("DELETE FROM traces WHERE id = ?1", [id])?)
    }

    pub fn supprimer_valorisation(&self, date: &str, enveloppe: &str) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM valorisations WHERE date = ?1 AND enveloppe = ?2", params![date, enveloppe])?;
        Ok(())
    }

    /// Intérêts relevés d'un livret, par année.
    pub fn interets_releves(&self, compte_id: i64) -> Result<BTreeMap<i32, Money>, StoreError> {
        let mut st = self.conn.prepare("SELECT annee, montant_cents FROM interets_releves WHERE compte_id = ?1")?;
        let lignes = st.query_map([compte_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
        let mut res = BTreeMap::new();
        for l in lignes {
            let (annee, montant) = l?;
            if let Ok(a) = i32::try_from(annee) {
                res.insert(a, Money::from_cents(montant));
            }
        }
        Ok(res)
    }

    /// Retire les intérêts relevés d'une année : le calcul d'€scarcell s'applique de nouveau.
    pub fn supprimer_interets_releve(&self, compte_id: i64, annee: i32) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM interets_releves WHERE compte_id = ?1 AND annee = ?2",
            params![compte_id, i64::from(annee)],
        )?;
        Ok(())
    }

    /// Nombre de modifications faites par cette connexion depuis son ouverture (SQLite `total_changes`) :
    /// sert à savoir si l'index de la recherche globale doit être reconstruit.
    pub fn compteur_modifications(&self) -> Result<i64, StoreError> {
        Ok(self.conn.query_row("SELECT total_changes()", [], |r| r.get(0))?)
    }

    /// Base telle qu'une ancienne version l'a laissée (tests de compatibilité) : schéma arrêté à la migration
    /// `version`, puis données de `sql`, écrites avec les colonnes de ce schéma.
    #[cfg(test)]
    pub fn creer_base_ancienne(chemin: &Path, version: usize, sql: &str) -> Result<(), StoreError> {
        let conn = Connection::open(chemin)?;
        for m in &MIGRATIONS[..version] {
            conn.execute_batch(m)?;
        }
        conn.pragma_update(None, "user_version", version as i64)?;
        conn.execute_batch(sql)?;
        Ok(())
    }

    /// Requêtes SQL brutes, pour préparer une base dans les tests des autres modules.
    #[cfg(test)]
    pub fn executer_sql(&self, sql: &str) -> Result<(), StoreError> {
        Ok(self.conn.execute_batch(sql)?)
    }

    pub fn parametre(&self, cle: &str) -> Result<Option<String>, StoreError> {
        Ok(self.conn.query_row("SELECT valeur FROM parametres WHERE cle = ?1", [cle], |r| r.get(0)).optional()?)
    }

    pub fn definir_parametre(&self, cle: &str, valeur: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO parametres (cle, valeur) VALUES (?1, ?2) ON CONFLICT(cle) DO UPDATE SET valeur = excluded.valeur",
            params![cle, valeur],
        )?;
        Ok(())
    }
}

/// Remplace les lignes d'un titre par la ligne calculée (aucune si elle est soldée).
fn ecrire_ligne_journal(
    tx: &rusqlite::Transaction<'_>,
    l: &LignePeaCalculee,
    ancien: Option<(String, String)>,
    pays: Option<String>,
) -> Result<(), StoreError> {
    tx.execute("DELETE FROM positions WHERE isin = ?1", [&l.isin])?;
    if l.quantite_micro > 0 {
        let (symbole, nom) = ancien.unwrap_or_else(|| (l.symbole.clone(), l.nom.clone()));
        tx.execute(
            "INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro, pays, devise, journal)
             VALUES ('PEA', ?1, ?2, ?3, ?4, ?5, ?6, 'EUR', 1)",
            params![l.isin, symbole, nom, l.quantite_micro, l.pru_micro, pays],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let s = Store::en_memoire().unwrap();
        let id = s
            .ajouter_compte(&Compte {
                id: 0,
                nom: "Livret A".into(),
                type_: "LIVRET_A".into(),
                etablissement: "boursobank".into(),
                produit: Some("bourso-livret-a".into()),
                ouverture: "2024-01-10".into(),
            })
            .unwrap();
        s.ajouter_operation(&Operation {
            id: 0,
            compte_id: id,
            date: "2026-03-10".into(),
            type_: "VERSEMENT".into(),
            montant_cents: Some(100_000),
            isin: None,
            quantite_micro: None,
            cours_micro: None,
            frais_cents: 0,
            valeur_plan_cents: None,
            libelle: None,
        })
        .unwrap();
        assert_eq!(s.comptes().unwrap().len(), 1);
        assert_eq!(s.operations(id).unwrap()[0].montant_cents, Some(100_000));
        s.enregistrer_cotation("DCAM.PA", 6_108_000, 1_795_000_000, "Yahoo Finance").unwrap();
        s.enregistrer_cotation("DCAM.PA", 6_120_000, 1_795_000_600, "Yahoo Finance").unwrap();
        assert_eq!(s.dernier_cours("DCAM.PA").unwrap().unwrap().cours_micro, 6_120_000);
        let pid = s
            .ajouter_position(&Position {
                id: 0,
                enveloppe: "PEA".into(),
                isin: Some("FR001400U5Q4".into()),
                symbole: "DCAM.PA".into(),
                nom: "Amundi PEA Monde".into(),
                quantite_micro: 100_000_000,
                pru_micro: 5_500_000,
                pays: None,
                journal: false,
            })
            .unwrap();
        s.modifier_position(pid, 150_000_000, 5_600_000, Some("FR")).unwrap();
        assert_eq!(s.positions("PEA").unwrap()[0].quantite_micro, 150_000_000);
        assert_eq!(s.positions("PEA").unwrap()[0].pays.as_deref(), Some("FR"));
        let mut s = s;
        s.remplacer_dividendes("DCAM.PA", &[("2026-05-20".into(), 1_200_000)]).unwrap();
        assert_eq!(s.dividendes("DCAM.PA").unwrap().len(), 1);
        s.ajouter_evenement(&Evenement {
            id: 0,
            symbole: "DCAM.PA".into(),
            type_: "AG".into(),
            date: "2027-05-12".into(),
            note: None,
        })
        .unwrap();
        assert_eq!(s.evenements().unwrap()[0].type_, "AG");
    }

    /// Une base à migrer est d'abord copiée telle quelle ; une base à jour ou neuve ne l'est pas.
    #[test]
    fn copie_avant_migration() {
        let dossier = std::env::temp_dir().join(format!("escarcell-test-migration-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("escarcell.db");
        {
            let conn = Connection::open(&chemin).unwrap();
            for sql in &MIGRATIONS[..7] {
                conn.execute_batch(sql).unwrap();
            }
            conn.pragma_update(None, "user_version", 7i64).unwrap();
        }
        let s = Store::ouvrir(&chemin).unwrap();
        assert_eq!(s.version_schema().unwrap(), Store::version_schema_connue());
        drop(s);
        let copies: Vec<_> = std::fs::read_dir(&dossier)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("escarcell-avant-migration-v7-"))
            .collect();
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert_eq!(Store::version_schema_fichier(&dossier.join(&copies[0])), Some(7));
        // Rouverte à jour : pas de nouvelle copie.
        drop(Store::ouvrir(&chemin).unwrap());
        // Base neuve : pas de copie.
        drop(Store::ouvrir(&dossier.join("neuve.db")).unwrap());
        let n = std::fs::read_dir(&dossier)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("avant-migration"))
            .count();
        assert_eq!(n, 1);
        let _ = std::fs::remove_dir_all(&dossier);
    }

    /// Base de la version 0.2 avec des lignes de CTO et de PEA-PME : la migration ne garde que le PEA.
    #[test]
    fn migration_suppression_cto_et_pea_pme() {
        let conn = Connection::open_in_memory().unwrap();
        for sql in &MIGRATIONS[..5] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 5i64).unwrap();
        conn.execute_batch(
            "INSERT INTO positions (enveloppe, symbole, nom, quantite_micro, pru_micro, devise) VALUES
                 ('PEA', 'MC.PA', 'LVMH', 1000000, 600000000, 'EUR'),
                 ('CTO', 'NVDA', 'NVIDIA', 1000000, 100000000, 'USD'),
                 ('PEA_PME', 'ALMDT.PA', 'Median', 1000000, 2000000, 'EUR');
             INSERT INTO pea_pme VALUES ('FR0011049824', 'MEDIAN TECHNOLOGIES', 'ALMDT');
             INSERT INTO parametres VALUES ('retenue.US', '150000'), ('retenue.DE', '263750'), ('pea_pme.maj', '2026-11-24');
             INSERT INTO cours (isin, date, cours_micro, source) VALUES ('EURUSD=X', '2026-11-24', 1050000, 'Yahoo Finance');
             INSERT INTO evenements (symbole, type, date) VALUES ('NVDA', 'AG', '2027-06-01'), ('MC.PA', 'AG', '2027-04-17');
             INSERT INTO dividendes VALUES ('NVDA', '2026-09-01', 10000), ('MC.PA', '2026-04-28', 7500000);",
        )
        .unwrap();
        let s = Store::initialiser(conn, false).unwrap();
        let lignes = s.positions("PEA").unwrap();
        assert_eq!(lignes.len(), 1);
        assert_eq!(lignes[0].symbole, "MC.PA");
        assert_eq!(s.parametre("retenue.US").unwrap(), None);
        assert_eq!(s.parametre("retenue.DE").unwrap().as_deref(), Some("263750"));
        assert_eq!(s.parametre("pea_pme.maj").unwrap(), None);
        assert!(s.dernier_cours("EURUSD=X").unwrap().is_none());
        assert_eq!(s.evenements().unwrap().len(), 1);
        assert!(s.dividendes("NVDA").unwrap().is_empty());
        assert_eq!(s.dividendes("MC.PA").unwrap().len(), 1);
        let pea_pme: i64 =
            s.conn.query_row("SELECT count(*) FROM sqlite_master WHERE name = 'pea_pme'", [], |r| r.get(0)).unwrap();
        assert_eq!(pea_pme, 0);
    }

    #[test]
    fn sauvegarde_restauration_effacement() {
        let dossier = std::env::temp_dir().join(format!("escarcell-test-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let sauvegarde = dossier.join("sauvegarde.db");
        let _ = std::fs::remove_file(&sauvegarde);

        let mut s = Store::ouvrir(&dossier.join("escarcell.db")).unwrap();
        s.effacer_tout().unwrap();
        s.enregistrer_cotation("MC.PA", 600_000_000, 1_795_000_000, "test").unwrap();
        s.sauvegarder(&sauvegarde).unwrap();
        assert!(Store::est_sauvegarde(&sauvegarde));

        s.effacer_tout().unwrap();
        assert!(s.dernier_cours("MC.PA").unwrap().is_none());
        s.restaurer(&sauvegarde).unwrap();
        assert_eq!(s.dernier_cours("MC.PA").unwrap().unwrap().cours_micro, 600_000_000);
        let _ = std::fs::remove_dir_all(&dossier);
    }
}
