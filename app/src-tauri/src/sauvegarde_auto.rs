//! Sauvegarde chiffrée automatique (0.7), faite à la fermeture d'€scarcell.
//!
//! * Même format et même chiffrement que la sauvegarde chiffrée manuelle (`.escarcell`, §7.2 de la spécification).
//! * Dossier choisi par l'utilisateur ; mot de passe confié au coffre du système (`coffre.rs`), jamais écrit.
//! * Fichiers `escarcell-auto-AAAA-MM-JJ-HHMMSS.escarcell` (heure locale) ; les 10 plus récents sont gardés.
//!   Aucun autre fichier du dossier n'est jamais touché.
//! * Pas de sauvegarde en mode démo, ni si aucune donnée n'a changé depuis la précédente.
//! * Écriture sûre : fichier temporaire, relecture et déchiffrement de contrôle, puis renommage.
//! * Un échec ne bloque jamais la fermeture : il est enregistré et signalé au lancement suivant.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;
use zeroize::Zeroizing;

use crate::chiffrement::{self, Metadonnees};
use crate::coffre::Coffre;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Nombre de sauvegardes automatiques gardées (points de restauration), non réglable.
pub const GARDEES: usize = 10;
const PREFIXE: &str = "escarcell-auto-";
const EXTENSION: &str = ".escarcell";
const TEMPORAIRE: &str = ".escarcell-tmp";

const DOSSIER: &str = "sauvegarde.auto.dossier";
const EMPREINTE: &str = "sauvegarde.auto.empreinte";
const DERNIERE: &str = "sauvegarde.auto.derniere";
const ERREUR: &str = "sauvegarde.auto.erreur";
const A_SIGNALER: &str = "sauvegarde.auto.a_signaler";
/// Réglages conservés lors d'une restauration ou d'un effacement : ils décrivent la sauvegarde, pas les données.
const REGLAGES: [&str; 5] = [DOSSIER, EMPREINTE, DERNIERE, ERREUR, A_SIGNALER];

/// Nom d'une sauvegarde automatique : `escarcell-auto-AAAA-MM-JJ-HHMMSS.escarcell`, avec un suffixe `-2` à `-9`
/// si deux sauvegardes tombent dans la même seconde. Seuls ces fichiers sont listés et supprimés.
fn nom_valide(nom: &str) -> bool {
    let Some(milieu) = nom.strip_prefix(PREFIXE).and_then(|r| r.strip_suffix(EXTENSION)) else { return false };
    if milieu.len() < 17 || !milieu.is_char_boundary(17) {
        return false;
    }
    let (horo, suffixe) = milieu.split_at(17);
    let b = horo.as_bytes();
    let forme =
        b.iter().enumerate().all(|(i, c)| if matches!(i, 4 | 7 | 10) { *c == b'-' } else { c.is_ascii_digit() });
    let suffixe_ok = suffixe.is_empty()
        || (suffixe.len() == 2 && suffixe.starts_with('-') && matches!(suffixe.as_bytes()[1], b'2'..=b'9'));
    forme && suffixe_ok
}

/// Sauvegardes automatiques du dossier, de la plus récente à la plus ancienne.
fn fichiers(dossier: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dossier)
        .map(|it| {
            it.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file() && p.file_name().and_then(|n| n.to_str()).is_some_and(nom_valide))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.reverse();
    v
}

/// Ne garde que les `GARDEES` plus récentes, et retire les fichiers temporaires d'une écriture interrompue.
fn rotation(dossier: &Path) {
    for p in fichiers(dossier).into_iter().skip(GARDEES) {
        let _ = std::fs::remove_file(p);
    }
    if let Ok(it) = std::fs::read_dir(dossier) {
        for p in it.filter_map(|e| e.ok().map(|e| e.path())) {
            let nom = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if nom.strip_suffix(TEMPORAIRE).is_some_and(nom_valide) {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
}

/// Le dossier est-il celui des données d'€scarcell (ou un de ses sous-dossiers) ? Déconseillé : une sauvegarde
/// à côté de la base ne protège ni d'une panne de disque ni d'un vol.
fn deconseille(dossier: &Path, chemin_db: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let donnees = chemin_db.parent().map(canon);
    donnees.is_some_and(|d| canon(dossier).starts_with(d))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Issue {
    Desactivee,
    Demo,
    Inchangee,
    Faite(PathBuf),
}

/// Fait la sauvegarde automatique. `forcer` : même si les données n'ont pas changé (activation, changement de
/// mot de passe). Les réglages de la sauvegarde sont mis à jour en cas de réussite.
pub fn sauvegarder(db: &Store, chemin_db: &Path, coffre: &dyn Coffre, forcer: bool) -> Resultat<Issue> {
    if db.est_demo() {
        return Ok(Issue::Demo);
    }
    let Some(dossier) = db.parametre(DOSSIER).map_err(err)? else { return Ok(Issue::Desactivee) };
    let dossier = PathBuf::from(dossier);
    if !dossier.is_dir() {
        return Err(format!(
            "Dossier de sauvegarde introuvable : {} (disque ou clé USB débranché ?)",
            dossier.display()
        ));
    }
    let empreinte = db.empreinte_donnees().map_err(err)?.to_string();
    if !forcer && db.parametre(EMPREINTE).map_err(err)?.as_deref() == Some(&empreinte) && !fichiers(&dossier).is_empty()
    {
        return Ok(Issue::Inchangee);
    }
    let mdp = Zeroizing::new(coffre.lire()?.ok_or(
        "Le mot de passe de la sauvegarde automatique n'est plus dans le coffre du système : réactivez la sauvegarde automatique.",
    )?);

    // Copie cohérente de la base, dans le dossier de données (jamais en clair dans le dossier de sauvegarde).
    let copie = chemin_db.with_file_name(format!("escarcell-auto-{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&copie);
    let base = db.sauvegarder(&copie).map_err(err).and_then(|_| std::fs::read(&copie).map_err(err));
    let _ = std::fs::remove_file(&copie);
    let base = Zeroizing::new(base?);

    let meta = Metadonnees {
        cree_le: crate::reglages::horodatage().0,
        version_escarcelle: env!("CARGO_PKG_VERSION").into(),
        version_schema: db.version_schema().map_err(err)?,
        appareil: std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default(),
    };
    let fichier = chiffrement::chiffrer(&base, &meta, &mdp)?;

    let horo = db.horodatage_local().map_err(err)?;
    let mut chemin = dossier.join(format!("{PREFIXE}{horo}{EXTENSION}"));
    let mut n = 1;
    while chemin.exists() && n < 9 {
        n += 1;
        chemin = dossier.join(format!("{PREFIXE}{horo}-{n}{EXTENSION}"));
    }
    let tmp = PathBuf::from(format!("{}{TEMPORAIRE}", chemin.display()));
    let ecrire = || -> Resultat<()> {
        std::fs::write(&tmp, &fichier).map_err(|e| format!("Écriture impossible dans {} : {e}", dossier.display()))?;
        // Relecture et déchiffrement de contrôle avant de donner au fichier son nom de sauvegarde.
        let relu = std::fs::read(&tmp).map_err(err)?;
        let (_, controle) = chiffrement::dechiffrer(&relu, &mdp)?;
        if *controle != **base {
            return Err("La sauvegarde relue ne correspond pas aux données : elle n'a pas été gardée.".into());
        }
        std::fs::rename(&tmp, &chemin).map_err(err)
    };
    if let Err(e) = ecrire() {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    rotation(&dossier);
    db.definir_parametre(EMPREINTE, &empreinte).map_err(err)?;
    db.definir_parametre(DERNIERE, &horo).map_err(err)?;
    db.supprimer_parametre(ERREUR).map_err(err)?;
    db.supprimer_parametre(A_SIGNALER).map_err(err)?;
    Ok(Issue::Faite(chemin))
}

/// À la fermeture : un échec est enregistré pour être signalé au lancement suivant, sans rien bloquer.
pub fn a_la_fermeture(db: &Store, chemin_db: &Path, coffre: &dyn Coffre) {
    if let Err(e) = sauvegarder(db, chemin_db, coffre, false) {
        let _ = db.definir_parametre(ERREUR, &e);
        let _ = db.definir_parametre(A_SIGNALER, "1");
    }
}

/// Réglages de la sauvegarde automatique, à remettre après une restauration ou un effacement.
pub fn lire_reglages(db: &Store) -> Resultat<Vec<(&'static str, Option<String>)>> {
    REGLAGES.iter().map(|k| Ok((*k, db.parametre(k).map_err(err)?))).collect()
}

pub fn remettre_reglages(db: &Store, reglages: &[(&'static str, Option<String>)]) -> Resultat<()> {
    for (k, v) in reglages {
        match v {
            Some(v) => db.definir_parametre(k, v).map_err(err)?,
            None => db.supprimer_parametre(k).map_err(err)?,
        }
    }
    Ok(())
}

// ---------- Commandes ----------

#[derive(Serialize, Debug)]
pub struct Point {
    /// Nom du fichier (sert d'identifiant pour la restauration).
    pub fichier: String,
    /// « AAAA-MM-JJ-HHMMSS », heure locale de la sauvegarde.
    pub horodatage: String,
    pub taille: u64,
}

#[derive(Serialize, Debug)]
pub struct EtatAuto {
    pub active: bool,
    pub dossier: Option<String>,
    pub dossier_deconseille: bool,
    /// Dernière sauvegarde réussie, « AAAA-MM-JJ-HHMMSS ».
    pub derniere: Option<String>,
    /// Message du dernier échec, effacé à la réussite suivante.
    pub erreur: Option<String>,
    /// Échec pas encore vu par l'utilisateur : bandeau au lancement.
    pub a_signaler: bool,
    pub points: Vec<Point>,
    pub gardees: usize,
}

fn etat_auto(db: &Store, chemin_db: &Path) -> Resultat<EtatAuto> {
    let dossier = db.parametre(DOSSIER).map_err(err)?;
    let points = dossier
        .as_deref()
        .map(|d| {
            fichiers(Path::new(d))
                .into_iter()
                .filter_map(|p| {
                    let fichier = p.file_name()?.to_str()?.to_string();
                    let horodatage = fichier.strip_prefix(PREFIXE)?.get(..17)?.to_string();
                    Some(Point { fichier, horodatage, taille: std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(EtatAuto {
        active: dossier.is_some(),
        dossier_deconseille: dossier.as_deref().is_some_and(|d| deconseille(Path::new(d), chemin_db)),
        dossier,
        derniere: db.parametre(DERNIERE).map_err(err)?,
        erreur: db.parametre(ERREUR).map_err(err)?,
        a_signaler: db.parametre(A_SIGNALER).map_err(err)?.as_deref() == Some("1"),
        points,
        gardees: GARDEES,
    })
}

fn refuser_en_demo(etat: &Etat) -> Resultat<()> {
    if etat.en_demo() {
        return Err(format!("Sauvegarde automatique : {}", crate::demo::INDISPONIBLE.to_lowercase()));
    }
    Ok(())
}

#[tauri::command]
pub fn etat_sauvegarde_auto(etat: State<'_, Etat>) -> Resultat<EtatAuto> {
    etat_auto(&etat.db(), &etat.chemin_db)
}

/// Avant activation : le dossier est-il utilisable, et déconseillé ?
#[tauri::command]
pub fn verifier_dossier_auto(etat: State<'_, Etat>, dossier: String) -> Resultat<bool> {
    let d = PathBuf::from(&dossier);
    if !d.is_dir() {
        return Err(format!("Dossier introuvable : {dossier}"));
    }
    Ok(deconseille(&d, &etat.chemin_db))
}

fn activer(db: &Store, chemin_db: &Path, coffre: &dyn Coffre, dossier: &str, mot_de_passe: &str) -> Resultat<()> {
    chiffrement::verifier_mot_de_passe(mot_de_passe)?;
    if !Path::new(dossier).is_dir() {
        return Err(format!("Dossier introuvable : {dossier}"));
    }
    let avant = lire_reglages(db)?;
    coffre.ecrire(mot_de_passe)?;
    db.definir_parametre(DOSSIER, dossier).map_err(err)?;
    // Sauvegarde immédiate : elle vérifie que le dossier, le coffre et le chiffrement fonctionnent.
    if let Err(e) = sauvegarder(db, chemin_db, coffre, true) {
        let _ = coffre.effacer();
        let _ = remettre_reglages(db, &avant);
        return Err(e);
    }
    Ok(())
}

/// Active la sauvegarde automatique : mot de passe confié au coffre, puis une première sauvegarde.
#[tauri::command]
pub fn activer_sauvegarde_auto(etat: State<'_, Etat>, dossier: String, mot_de_passe: String) -> Resultat<EtatAuto> {
    refuser_en_demo(&etat)?;
    let mdp = Zeroizing::new(mot_de_passe);
    let db = etat.db();
    activer(&db, &etat.chemin_db, etat.coffre.as_ref(), &dossier, &mdp)?;
    etat_auto(&db, &etat.chemin_db)
}

/// Remplace le mot de passe ; les sauvegardes déjà écrites gardent l'ancien.
#[tauri::command]
pub fn changer_mot_de_passe_auto(etat: State<'_, Etat>, mot_de_passe: String) -> Resultat<EtatAuto> {
    refuser_en_demo(&etat)?;
    let mdp = Zeroizing::new(mot_de_passe);
    chiffrement::verifier_mot_de_passe(&mdp)?;
    let db = etat.db();
    if db.parametre(DOSSIER).map_err(err)?.is_none() {
        return Err("La sauvegarde automatique n'est pas activée.".into());
    }
    etat.coffre.ecrire(&mdp)?;
    sauvegarder(&db, &etat.chemin_db, etat.coffre.as_ref(), true)?;
    etat_auto(&db, &etat.chemin_db)
}

fn desactiver(db: &Store, coffre: &dyn Coffre) -> Resultat<()> {
    coffre.effacer()?;
    remettre_reglages(db, &REGLAGES.map(|k| (k, None)))
}

/// Désactive : le mot de passe est effacé du coffre ; les fichiers déjà écrits restent.
#[tauri::command]
pub fn desactiver_sauvegarde_auto(etat: State<'_, Etat>) -> Resultat<EtatAuto> {
    let db = etat.db();
    desactiver(&db, etat.coffre.as_ref())?;
    etat_auto(&db, &etat.chemin_db)
}

/// L'échec signalé au lancement a été vu.
#[tauri::command]
pub fn acquitter_sauvegarde_auto(etat: State<'_, Etat>) -> Resultat<()> {
    etat.db().supprimer_parametre(A_SIGNALER).map_err(err)
}

/// Restaure un point de restauration du dossier. Mot de passe : celui du coffre, sauf s'il est indiqué (sauvegarde
/// antérieure à un changement de mot de passe).
#[tauri::command]
pub fn restaurer_point_auto(etat: State<'_, Etat>, fichier: String, mot_de_passe: Option<String>) -> Resultat<()> {
    refuser_en_demo(&etat)?;
    if !nom_valide(&fichier) {
        return Err("Ce fichier n'est pas une sauvegarde automatique d'€scarcell.".into());
    }
    let dossier = etat.db().parametre(DOSSIER).map_err(err)?.ok_or("La sauvegarde automatique n'est pas activée.")?;
    let chemin = Path::new(&dossier).join(&fichier);
    let mdp = match mot_de_passe {
        Some(m) => Zeroizing::new(m),
        None => Zeroizing::new(etat.coffre.lire()?.ok_or("Mot de passe absent du coffre : indiquez-le.")?),
    };
    crate::reglages::restaurer_fichier(&etat, &chemin, Some(&mdp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coffre::CoffreMemoire;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("escarcell-test-auto-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn base(d: &Path) -> (Store, PathBuf) {
        let chemin = d.join("donnees").join("escarcell.db");
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        (Store::ouvrir(&chemin).unwrap(), chemin)
    }

    #[test]
    fn noms_reconnus() {
        assert!(nom_valide("escarcell-auto-2026-12-03-071500.escarcell"));
        assert!(nom_valide("escarcell-auto-2026-12-03-071500-2.escarcell"));
        assert!(!nom_valide("escarcell-auto-2026-12-03-0715.escarcell"));
        assert!(!nom_valide("escarcell-auto-2026-12-03-071500.escarcell-tmp"));
        assert!(!nom_valide("ma-sauvegarde.escarcell"));
        assert!(!nom_valide("escarcell-auto-2026-12-03-071500-10.escarcell"));
        assert!(!nom_valide("escarcell-auto-../../x-071500.escarcell"));
    }

    #[test]
    fn rotation_a_dix_sans_toucher_aux_autres_fichiers() {
        let d = dossier("rotation");
        for i in 0..14 {
            std::fs::write(d.join(format!("escarcell-auto-2026-01-{:02}-120000.escarcell", i + 1)), b"x").unwrap();
        }
        std::fs::write(d.join("escarcell-auto-2026-01-20-120000.escarcell.escarcell-tmp"), b"x").unwrap();
        std::fs::write(d.join("ma-sauvegarde.escarcell"), b"x").unwrap();
        std::fs::write(d.join("notes.txt"), b"x").unwrap();
        rotation(&d);
        let restants = fichiers(&d);
        assert_eq!(restants.len(), GARDEES);
        assert!(restants[0].ends_with("escarcell-auto-2026-01-14-120000.escarcell"));
        assert!(!d.join("escarcell-auto-2026-01-04-120000.escarcell").exists());
        assert!(!d.join("escarcell-auto-2026-01-20-120000.escarcell.escarcell-tmp").exists());
        assert!(d.join("ma-sauvegarde.escarcell").exists() && d.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn desactivee_ou_demo_ne_fait_rien() {
        let d = dossier("rien");
        let (db, chemin) = base(&d);
        let coffre = CoffreMemoire::default();
        assert_eq!(sauvegarder(&db, &chemin, &coffre, false).unwrap(), Issue::Desactivee);
        let demo = Store::en_memoire_demo().unwrap();
        demo.definir_parametre(DOSSIER, d.to_str().unwrap()).unwrap();
        assert_eq!(sauvegarder(&demo, &chemin, &coffre, true).unwrap(), Issue::Demo);
        assert!(fichiers(&d).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn echecs_enregistres_sans_bloquer() {
        let d = dossier("echecs");
        let (db, chemin) = base(&d);
        let cible = d.join("cle-usb");
        // Dossier absent (clé USB retirée).
        db.definir_parametre(DOSSIER, cible.to_str().unwrap()).unwrap();
        a_la_fermeture(&db, &chemin, &CoffreMemoire::default());
        let e = etat_auto(&db, &chemin).unwrap();
        assert!(e.erreur.unwrap().contains("introuvable") && e.a_signaler);
        // Coffre vide.
        std::fs::create_dir_all(&cible).unwrap();
        a_la_fermeture(&db, &chemin, &CoffreMemoire::default());
        assert!(etat_auto(&db, &chemin).unwrap().erreur.unwrap().contains("coffre"));
        assert!(fichiers(&cible).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn activation_impossible_sans_coffre_ou_avec_un_mot_de_passe_faible() {
        let d = dossier("activation");
        let (db, chemin) = base(&d);
        let absent = CoffreMemoire { absent: true, ..Default::default() };
        assert!(activer(&db, &chemin, &absent, d.to_str().unwrap(), "un mot de passe solide").is_err());
        assert!(db.parametre(DOSSIER).unwrap().is_none(), "rien d'activé après un échec");
        let coffre = CoffreMemoire::default();
        assert!(activer(&db, &chemin, &coffre, d.to_str().unwrap(), "court").is_err());
        assert!(coffre.lire().unwrap().is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dossier_des_donnees_deconseille() {
        let d = dossier("deconseille");
        let (_db, chemin) = base(&d);
        assert!(deconseille(chemin.parent().unwrap(), &chemin));
        assert!(!deconseille(&d.join("ailleurs"), &chemin));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn empreinte_ignore_l_affichage() {
        let db = Store::en_memoire().unwrap();
        let e0 = db.empreinte_donnees().unwrap();
        db.definir_parametre("interface.theme", "sombre").unwrap();
        db.definir_parametre("affichage.masquer_montants", "1").unwrap();
        db.definir_parametre(DERNIERE, "2026-12-03-071500").unwrap();
        assert_eq!(db.empreinte_donnees().unwrap(), e0);
        db.definir_parametre("pea.versements_cents", "100000").unwrap();
        assert_ne!(db.empreinte_donnees().unwrap(), e0);
    }

    #[test]
    fn reglages_conserves() {
        let mut db = Store::en_memoire().unwrap();
        db.definir_parametre(DOSSIER, "/sauvegardes").unwrap();
        let r = lire_reglages(&db).unwrap();
        db.effacer_tout().unwrap();
        remettre_reglages(&db, &r).unwrap();
        assert_eq!(db.parametre(DOSSIER).unwrap().as_deref(), Some("/sauvegardes"));
        desactiver(&db, &CoffreMemoire::default()).unwrap();
        assert!(db.parametre(DOSSIER).unwrap().is_none());
    }

    /// Aller-retour complet : demande le vrai chiffrement (échoue avec les bibliothèques factices du harnais).
    #[test]
    fn aller_retour_inchangee_et_restaurable() {
        let d = dossier("aller-retour");
        let (db, chemin) = base(&d);
        let cible = d.join("sauvegardes");
        std::fs::create_dir_all(&cible).unwrap();
        let coffre = CoffreMemoire::default();
        db.definir_parametre("essai", "1").unwrap();
        activer(&db, &chemin, &coffre, cible.to_str().unwrap(), "un mot de passe solide").unwrap();
        assert_eq!(fichiers(&cible).len(), 1);
        // Rien n'a changé : pas de nouvelle sauvegarde, même après un changement de thème.
        db.definir_parametre("interface.theme", "sombre").unwrap();
        assert_eq!(sauvegarder(&db, &chemin, &coffre, false).unwrap(), Issue::Inchangee);
        // Une donnée change : nouvelle sauvegarde, déchiffrable avec le mot de passe du coffre.
        db.definir_parametre("essai", "2").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let Issue::Faite(p) = sauvegarder(&db, &chemin, &coffre, false).unwrap() else { panic!("pas de sauvegarde") };
        let (_, octets) = chiffrement::dechiffrer(&std::fs::read(&p).unwrap(), "un mot de passe solide").unwrap();
        assert!(!octets.is_empty());
        assert_eq!(fichiers(&cible).len(), 2);
        assert!(std::fs::read_dir(&cible).unwrap().all(|e| !e.unwrap().path().to_string_lossy().ends_with(TEMPORAIRE)));
        let _ = std::fs::remove_dir_all(&d);
    }
}
