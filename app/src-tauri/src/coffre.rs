//! Coffre du système (0.7) : garde le mot de passe de la sauvegarde automatique.
//! Windows : Gestionnaire d'identification ; Linux : Secret Service (GNOME Keyring, KWallet). Android : aucun coffre
//! (décision du 06/12/2026 : pas de sauvegarde automatique, seulement la sauvegarde chiffrée à la demande).
//! €scarcell n'écrit jamais ce mot de passe dans un fichier : sans coffre, la sauvegarde automatique ne peut
//! pas être activée (aucun repli en clair).

/// Accès au mot de passe de la sauvegarde automatique.
pub trait Coffre: Send + Sync {
    /// Mot de passe enregistré, s'il y en a un.
    fn lire(&self) -> Result<Option<String>, String>;
    fn ecrire(&self, mot_de_passe: &str) -> Result<(), String>;
    /// Efface le mot de passe ; sans effet s'il n'y en a pas.
    fn effacer(&self) -> Result<(), String>;
}

const SERVICE: &str = "fr.chatcarbo.escarcell";
const NOM: &str = "sauvegarde-automatique";

/// Coffre du système d'exploitation.
pub struct CoffreSysteme;

/// Précision ajoutée aux erreurs du coffre : sous Linux, le coffre est un service à part, parfois absent.
#[cfg(target_os = "linux")]
const AIDE: &str = " (sous Linux, il faut un trousseau Secret Service ouvert : GNOME Keyring ou KWallet)";
#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "ios")))]
const AIDE: &str = "";

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn entree() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, NOM).map_err(|e| format!("Coffre du système indisponible : {e}{AIDE}"))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Coffre for CoffreSysteme {
    fn lire(&self) -> Result<Option<String>, String> {
        match entree()?.get_password() {
            Ok(m) => Ok(Some(m)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("Coffre du système illisible : {e}{AIDE}")),
        }
    }

    fn ecrire(&self, mot_de_passe: &str) -> Result<(), String> {
        entree()?
            .set_password(mot_de_passe)
            .map_err(|e| format!("Le coffre du système a refusé le mot de passe : {e}{AIDE}"))
    }

    fn effacer(&self) -> Result<(), String> {
        match entree()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Impossible d'effacer le mot de passe du coffre : {e}")),
        }
    }
}

/// Sur mobile, pas de coffre : la sauvegarde automatique ne peut pas être activée.
#[cfg(any(target_os = "android", target_os = "ios"))]
impl Coffre for CoffreSysteme {
    fn lire(&self) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn ecrire(&self, _mot_de_passe: &str) -> Result<(), String> {
        Err("Pas de sauvegarde automatique sur Android : faites une sauvegarde chiffrée à la demande.".into())
    }

    fn effacer(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Coffre en mémoire, pour les tests : il peut aussi simuler un coffre absent.
#[cfg(test)]
#[derive(Default)]
pub struct CoffreMemoire {
    pub mot_de_passe: std::sync::Mutex<Option<String>>,
    pub absent: bool,
}

#[cfg(test)]
impl Coffre for CoffreMemoire {
    fn lire(&self) -> Result<Option<String>, String> {
        if self.absent {
            return Err("Coffre du système indisponible".into());
        }
        Ok(self.mot_de_passe.lock().unwrap().clone())
    }
    fn ecrire(&self, m: &str) -> Result<(), String> {
        if self.absent {
            return Err("Coffre du système indisponible".into());
        }
        *self.mot_de_passe.lock().unwrap() = Some(m.into());
        Ok(())
    }
    fn effacer(&self) -> Result<(), String> {
        *self.mot_de_passe.lock().unwrap() = None;
        Ok(())
    }
}
