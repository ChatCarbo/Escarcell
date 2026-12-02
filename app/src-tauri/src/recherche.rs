//! Recherche globale (Ctrl + K, 0.6.5) : uniquement locale, jamais d'appel réseau.
//! Les règles (normalisation, ordre, limites) sont dans `escarcell_core::recherche`. Ici : construction de
//! l'index à partir de la base (lignes détenues, livrets, référentiel déjà téléchargé) et des entrées fixes
//! fournies par l'interface (pages du menu et actions rapides).
//!
//! L'index est construit au premier appel puis gardé ; il est reconstruit quand la base a changé (compteur de
//! modifications de SQLite) ou quand les entrées fixes changent, et vidé après une restauration.

use std::sync::Mutex;

use escarcell_core::recherche::{Categorie, Entree, Index};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Page du menu ou action rapide, décrite par l'interface.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct EntreeFixe {
    /// « page » ou « action ».
    pub categorie: String,
    pub id: String,
    pub libelle: String,
    #[serde(default)]
    pub synonymes: Vec<String>,
}

/// Ce qu'ouvre un résultat.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Cible {
    /// Fiche d'une valeur ; `analyse` : ouverte depuis la page Analyse des actions.
    Fiche {
        isin: String,
        analyse: bool,
    },
    Page {
        id: String,
    },
    Livret {
        livret: String,
    },
    Action {
        id: String,
    },
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ResultatDto {
    /// « lignes », « pages », « livrets », « valeurs » ou « actions ».
    pub categorie: &'static str,
    pub libelle: String,
    /// Précision affichée sous le libellé (enveloppe, mnémonique, ISIN…).
    pub detail: String,
    pub cible: Cible,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct RechercheDto {
    pub resultats: Vec<ResultatDto>,
    /// Le référentiel contient d'autres valeurs : lien « Voir tout dans Analyse des actions ».
    pub autres_valeurs: bool,
}

/// Index gardé entre deux frappes.
pub struct Cache {
    modifications: i64,
    fixes: Vec<EntreeFixe>,
    index: Index,
    /// Pour chaque entrée de l'index : détail affiché et cible.
    cibles: Vec<(String, Cible)>,
}

pub type CacheRecherche = Mutex<Option<Cache>>;

const fn nom_categorie(c: Categorie) -> &'static str {
    match c {
        Categorie::MesLignes => "lignes",
        Categorie::Pages => "pages",
        Categorie::MesLivrets => "livrets",
        Categorie::Valeurs => "valeurs",
        Categorie::Actions => "actions",
    }
}

const LIVRETS: [(&str, &str, &[&str]); 3] = [
    ("LIVRET_A", "Livret A", &["livret bleu"]),
    ("LDDS", "LDDS", &["livret de développement durable et solidaire", "LDD"]),
    ("LEP", "LEP", &["livret d'épargne populaire"]),
];

/// Places de Paris d'abord, puis les autres.
fn rang_place(mic: &str) -> u8 {
    match mic {
        "XPAR" => 0,
        "ALXP" => 1,
        "XMLI" => 2,
        _ => 3,
    }
}

fn construire(db: &Store, fixes: &[EntreeFixe]) -> Resultat<(Index, Vec<(String, Cible)>)> {
    let mut entrees = Vec::new();
    let mut cibles = Vec::new();
    let mut detenues: Vec<String> = Vec::new();

    // Mes lignes : PEA et PEA-PME.
    for p in db.toutes_positions().map_err(err)?.into_iter().filter(|p| p.quantite_micro > 0) {
        let env = if p.enveloppe == "PEA_PME" { "PEA-PME" } else { "PEA" };
        // Mnémonique : le symbole Yahoo sans le suffixe de la place (AI.PA → AI).
        let mnemonique = p.symbole.split('.').next().unwrap_or_default().to_string();
        let mut codes = vec![p.symbole.clone(), mnemonique];
        if let Some(isin) = &p.isin {
            codes.push(isin.clone());
            detenues.push(isin.clone());
        }
        entrees.push(Entree { categorie: Categorie::MesLignes, libelle: p.nom.clone(), codes, mots: vec![] });
        let cible = match p.isin {
            Some(isin) => Cible::Fiche { isin, analyse: false },
            None => Cible::Page { id: if env == "PEA" { "pea".into() } else { "pea-pme".into() } },
        };
        cibles.push((format!("{env} · {}", p.symbole), cible));
    }

    // Pages du menu.
    for f in fixes.iter().filter(|f| f.categorie == "page") {
        entrees.push(Entree {
            categorie: Categorie::Pages,
            libelle: f.libelle.clone(),
            codes: vec![],
            mots: f.synonymes.clone(),
        });
        cibles.push(("Page".into(), Cible::Page { id: f.id.clone() }));
    }

    // Mes livrets : ceux qui sont ouverts.
    let comptes = db.comptes().map_err(err)?;
    for (type_, nom, synonymes) in LIVRETS {
        if comptes.iter().any(|c| c.type_ == type_) {
            entrees.push(Entree {
                categorie: Categorie::MesLivrets,
                libelle: nom.into(),
                codes: vec![],
                mots: synonymes.iter().map(|s| s.to_string()).collect(),
            });
            cibles.push(("Livret".into(), Cible::Livret { livret: type_.into() }));
        }
    }

    // Valeurs du référentiel : une par ISIN (cotation encore présente, Paris d'abord), hors valeurs détenues.
    let mut lignes = db.referentiel().map_err(err)?;
    lignes.sort_by_key(|l| (l.isin.clone(), l.disparue_le.is_some(), rang_place(&l.mic)));
    lignes.dedup_by(|b, a| a.isin == b.isin);
    lignes.sort_by(|a, b| a.nom.cmp(&b.nom));
    for l in lignes.into_iter().filter(|l| !detenues.contains(&l.isin)) {
        entrees.push(Entree {
            categorie: Categorie::Valeurs,
            libelle: l.nom.clone(),
            codes: vec![l.isin.clone(), l.mnemonique.clone()],
            mots: vec![],
        });
        cibles.push((format!("{} · {}", l.mnemonique, l.isin), Cible::Fiche { isin: l.isin, analyse: true }));
    }

    // Actions rapides.
    for f in fixes.iter().filter(|f| f.categorie == "action") {
        entrees.push(Entree {
            categorie: Categorie::Actions,
            libelle: f.libelle.clone(),
            codes: vec![],
            mots: f.synonymes.clone(),
        });
        cibles.push(("Action".into(), Cible::Action { id: f.id.clone() }));
    }

    Ok((Index::new(entrees), cibles))
}

/// Recherche dans l'index, reconstruit seulement si la base ou les entrées fixes ont changé.
pub fn chercher(db: &Store, cache: &CacheRecherche, requete: &str, fixes: Vec<EntreeFixe>) -> Resultat<RechercheDto> {
    let modifications = db.compteur_modifications().map_err(err)?;
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    let a_jour = c.as_ref().is_some_and(|x| x.modifications == modifications && x.fixes == fixes);
    if !a_jour {
        let (index, cibles) = construire(db, &fixes)?;
        *c = Some(Cache { modifications, fixes, index, cibles });
    }
    let c = c.as_ref().expect("index construit ci-dessus");
    let r = c.index.chercher(requete);
    Ok(RechercheDto {
        resultats: r
            .trouves
            .iter()
            .map(|t| ResultatDto {
                categorie: nom_categorie(t.categorie),
                libelle: c.index.entree(t.indice).libelle.clone(),
                detail: c.cibles[t.indice].0.clone(),
                cible: c.cibles[t.indice].1.clone(),
            })
            .collect(),
        autres_valeurs: r.autres_valeurs,
    })
}

/// Vide l'index (après une restauration, qui remplace toute la base).
pub fn invalider(cache: &CacheRecherche) {
    *cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[tauri::command]
pub fn recherche_globale(etat: State<'_, Etat>, requete: String, fixes: Vec<EntreeFixe>) -> Resultat<RechercheDto> {
    let db = etat.db();
    chercher(&db, &etat.recherche, &requete, fixes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixes() -> Vec<EntreeFixe> {
        vec![
            EntreeFixe {
                categorie: "page".into(),
                id: "retrait-pea".into(),
                libelle: "Retrait du PEA".into(),
                synonymes: vec!["impôt".into()],
            },
            EntreeFixe {
                categorie: "action".into(),
                id: "theme".into(),
                libelle: "Basculer le thème".into(),
                synonymes: vec![],
            },
        ]
    }

    fn base() -> Store {
        let db = Store::en_memoire().unwrap();
        db.executer_sql(
            "INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro) VALUES
               ('PEA', 'FR0000120073', 'AI.PA', 'Air Liquide', 10000000, 150000000);
             INSERT INTO comptes (nom, type, etablissement, ouverture) VALUES ('Livret A', 'LIVRET_A', 'Banque', '2020-01-01');",
        )
        .unwrap();
        db
    }

    #[test]
    fn categories_et_cibles() {
        let db = base();
        let cache = CacheRecherche::default();
        let r = chercher(&db, &cache, "ai", fixes()).unwrap();
        assert_eq!(r.resultats[0].libelle, "Air Liquide");
        assert_eq!(r.resultats[0].categorie, "lignes");
        assert_eq!(r.resultats[0].cible, Cible::Fiche { isin: "FR0000120073".into(), analyse: false });
        assert_eq!(r.resultats[0].detail, "PEA · AI.PA");

        let r = chercher(&db, &cache, "impot", fixes()).unwrap();
        assert_eq!(r.resultats[0].cible, Cible::Page { id: "retrait-pea".into() });
        let r = chercher(&db, &cache, "livret bleu", fixes()).unwrap();
        assert_eq!(r.resultats[0].cible, Cible::Livret { livret: "LIVRET_A".into() });
        // LEP non ouvert : absent.
        assert!(chercher(&db, &cache, "LEP", fixes()).unwrap().resultats.is_empty());
        let r = chercher(&db, &cache, "theme", fixes()).unwrap();
        assert_eq!(r.resultats[0].categorie, "actions");
    }

    #[test]
    fn index_reconstruit_apres_une_modification() {
        let db = base();
        let cache = CacheRecherche::default();
        assert!(chercher(&db, &cache, "lvmh", fixes()).unwrap().resultats.is_empty());
        db.executer_sql(
            "INSERT INTO positions (enveloppe, isin, symbole, nom, quantite_micro, pru_micro) VALUES
               ('PEA', 'FR0000121014', 'MC.PA', 'LVMH', 1000000, 700000000);",
        )
        .unwrap();
        let r = chercher(&db, &cache, "lvmh", fixes()).unwrap();
        assert_eq!(r.resultats.len(), 1);
        invalider(&cache);
        assert!(cache.lock().unwrap().is_none());
    }
}
