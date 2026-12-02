//! Préférences d'affichage (0.6.5) : thème et dernière page ouverte.
//! Stockées dans la table `parametres` existante, sous des clés `interface.*` : aucune migration.
//! Seules les clés et les valeurs connues sont acceptées.

use tauri::State;

use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

const THEME: &str = "interface.theme";
const PAGE: &str = "interface.page";
const THEMES: [&str; 3] = ["systeme", "clair", "sombre"];

/// Contrôle une valeur pour une clé ; renvoie la clé complète.
fn controler(cle: &str, valeur: &str) -> Resultat<&'static str> {
    match cle {
        "theme" if THEMES.contains(&valeur) => Ok(THEME),
        "theme" => Err(format!("Thème inconnu : {valeur}")),
        // Identifiant de page du menu : minuscules et tirets, court.
        "page"
            if !valeur.is_empty()
                && valeur.len() <= 32
                && valeur.chars().all(|c| c.is_ascii_lowercase() || c == '-') =>
        {
            Ok(PAGE)
        }
        "page" => Err(format!("Page inconnue : {valeur}")),
        _ => Err(format!("Préférence inconnue : {cle}")),
    }
}

/// Préférences d'affichage : `(thème, dernière page)`. Thème « systeme » par défaut.
fn lire(db: &Store) -> Resultat<(String, Option<String>)> {
    let theme = db
        .parametre(THEME)
        .map_err(|e| e.to_string())?
        .filter(|t| THEMES.contains(&t.as_str()))
        .unwrap_or_else(|| "systeme".into());
    let page = db.parametre(PAGE).map_err(|e| e.to_string())?;
    Ok((theme, page))
}

fn definir(db: &Store, cle: &str, valeur: &str) -> Resultat<()> {
    let complete = controler(cle, valeur)?;
    db.definir_parametre(complete, valeur).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
pub struct PreferencesInterface {
    pub theme: String,
    pub page: Option<String>,
}

#[tauri::command]
pub fn preferences_interface(etat: State<'_, Etat>) -> Resultat<PreferencesInterface> {
    let (theme, page) = lire(&etat.db())?;
    Ok(PreferencesInterface { theme, page })
}

/// `cle` : « theme » (systeme, clair ou sombre) ou « page » (identifiant d'une page du menu).
#[tauri::command]
pub fn definir_preference_interface(etat: State<'_, Etat>, cle: String, valeur: String) -> Resultat<()> {
    definir(&etat.db(), &cle, &valeur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_par_defaut_puis_enregistre() {
        let db = Store::en_memoire().unwrap();
        assert_eq!(lire(&db).unwrap(), ("systeme".to_string(), None));
        definir(&db, "theme", "sombre").unwrap();
        definir(&db, "page", "analyse-actions").unwrap();
        assert_eq!(lire(&db).unwrap(), ("sombre".to_string(), Some("analyse-actions".to_string())));
    }

    #[test]
    fn valeurs_refusees() {
        let db = Store::en_memoire().unwrap();
        assert!(definir(&db, "theme", "rose").is_err());
        assert!(definir(&db, "page", "").is_err());
        assert!(definir(&db, "page", "../etc").is_err());
        assert!(definir(&db, "page", &"a".repeat(33)).is_err());
        assert!(definir(&db, "police", "grande").is_err());
        assert_eq!(lire(&db).unwrap(), ("systeme".to_string(), None));
    }

    #[test]
    fn theme_corrompu_ignore() {
        let db = Store::en_memoire().unwrap();
        db.definir_parametre(THEME, "violet").unwrap();
        assert_eq!(lire(&db).unwrap().0, "systeme");
    }
}
