//! €scarcell : application Tauri v2 (bureau et Android). `run` est le point d'entrée commun ; `main.rs` l'appelle
//! sur le bureau, l'application Android l'appelle par `mobile_entry_point` (0.8.5).

mod alertes;
mod calendrier;
mod chiffrement;
mod coffre;
mod commands;
#[cfg(test)]
mod compatibilite;
mod cours;
mod courtage;
mod demo;
mod enveloppe;
mod expositions;
mod fiche;
mod fiscalite;
mod import;
mod import_pea;
mod interface;
mod livrets;
mod patrimoine;
mod portefeuille;
mod positions;
mod recherche;
mod referentiel;
mod reglages;
mod repartition;
mod reperes;
mod retrait_pea;
mod sauvegarde_auto;
mod store;
mod suivi;
mod synthese;
mod traces;
mod variation_jour;
#[cfg(test)]
mod verrous;
mod versements;

use std::sync::{Mutex, MutexGuard};

use tauri::Manager;

/// État partagé entre les commandes.
pub struct Etat {
    db: Mutex<store::Store>,
    /// Client HTTP : jamais utilisé directement, mais par `reseau()`, qui refuse en mode démo.
    http: reqwest::Client,
    /// Mode démo (0.6.5) : la base ouverte est la base de démo.
    demo: std::sync::atomic::AtomicBool,
    /// Coffre du système : mot de passe de la sauvegarde automatique (0.7).
    pub coffre: Box<dyn coffre::Coffre>,
    pub chemin_db: std::path::PathBuf,
    /// Index de la recherche globale (Ctrl + K), gardé entre deux frappes.
    pub recherche: recherche::CacheRecherche,
}

impl Etat {
    /// Accès à la base. Si une commande a paniqué en la tenant, le verrou est « empoisonné » :
    /// on le récupère quand même, car chaque écriture est une requête ou une transaction SQLite complète,
    /// et la base reste cohérente. Sans cela, toutes les commandes suivantes échoueraient.
    pub fn db(&self) -> MutexGuard<'_, store::Store> {
        // En test, un second verrou pris par la même commande échoue au lieu de bloquer l'application pour toujours.
        #[cfg(test)]
        return match self.db.try_lock() {
            Ok(g) => g,
            Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => {
                panic!("base déjà verrouillée : une commande la verrouille deux fois (l'application resterait bloquée)")
            }
        };
        #[cfg(not(test))]
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// État complet sur une base en mémoire, pour tester les commandes elles-mêmes (verrous compris).
    #[cfg(test)]
    pub fn pour_test() -> Self {
        Etat {
            db: Mutex::new(store::Store::en_memoire().unwrap()),
            http: reqwest::Client::builder().build().unwrap(),
            demo: std::sync::atomic::AtomicBool::new(false),
            coffre: Box::new(coffre::CoffreMemoire::default()),
            chemin_db: std::path::PathBuf::from("escarcell-test.db"),
            recherche: Mutex::new(None),
        }
    }

    /// Base ouverte (réelle ou de démo), pour l'échanger à l'entrée et à la sortie du mode démo.
    pub fn base(&self) -> &Mutex<store::Store> {
        &self.db
    }

    pub fn en_demo(&self) -> bool {
        self.demo.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn marquer_demo(&self, actif: bool) {
        self.demo.store(actif, std::sync::atomic::Ordering::SeqCst);
    }

    /// Accès au réseau : refusé en mode démo, où tout est local et fictif.
    pub fn reseau(&self) -> Result<&reqwest::Client, String> {
        if self.en_demo() {
            Err(demo::INDISPONIBLE.into())
        } else {
            Ok(&self.http)
        }
    }
}

/// Fermeture en cours : la sauvegarde automatique n'est lancée qu'une fois.
static FERMETURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dossier = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dossier)?;
            let chemin_db = dossier.join("escarcell.db");
            // Première ouverture après le changement de nom : reprise de la base d'Escarcelle (copiée, l'ancienne
            // reste en place).
            reglages::reprendre_ancienne_base(&chemin_db);
            let db = store::Store::ouvrir(&chemin_db)?;
            let http = reqwest::Client::builder()
                .user_agent(cours::USER_AGENT)
                .timeout(std::time::Duration::from_secs(10))
                .build()?;
            app.manage(Etat {
                db: Mutex::new(db),
                http,
                chemin_db,
                recherche: Mutex::new(None),
                demo: std::sync::atomic::AtomicBool::new(false),
                coffre: Box::new(coffre::CoffreSysteme),
            });
            Ok(())
        })
        // Fermeture (0.7) : la fenêtre disparaît tout de suite, la sauvegarde automatique est faite, puis
        // l'application se termine. Au plus 10 s d'attente : un échec ou une lenteur ne bloque jamais la fermeture.
        .on_window_event(|fenetre, evenement| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = evenement {
                if FERMETURE.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    return; // déjà en cours : on laisse fermer
                }
                api.prevent_close();
                let _ = fenetre.hide();
                let app = fenetre.app_handle().clone();
                std::thread::spawn(move || {
                    let (fin, attente) = std::sync::mpsc::channel();
                    let pour_sauvegarde = app.clone();
                    std::thread::spawn(move || {
                        let etat = pour_sauvegarde.state::<Etat>();
                        let db = etat.db();
                        sauvegarde_auto::a_la_fermeture(&db, &etat.chemin_db, etat.coffre.as_ref());
                        let _ = fin.send(());
                    });
                    let _ = attente.recv_timeout(std::time::Duration::from_secs(10));
                    app.exit(0);
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::ajouter_operation,
            commands::supprimer_operation,
            commands::tableau_de_bord,
            portefeuille::positions,
            portefeuille::ajouter_position,
            portefeuille::modifier_position,
            portefeuille::supprimer_position,
            portefeuille::actualiser_cours,
            portefeuille::saisir_cours,
            portefeuille::chercher_titres,
            portefeuille::analyse_titre,
            portefeuille::retenues,
            portefeuille::definir_retenue,
            alertes::evenements,
            alertes::ajouter_evenement,
            alertes::supprimer_evenement,
            alertes::verifier_mise_a_jour,
            alertes::verification_auto,
            reglages::emplacement_donnees,
            reglages::sauvegarder,
            reglages::restaurer,
            reglages::sauvegarder_chiffre,
            reglages::lire_sauvegarde,
            reglages::tout_effacer,
            reglages::enregistrer_export,
            livrets::livrets,
            livrets::ouvrir_livret,
            livrets::supprimer_interets_releve,
            livrets::conseil_livret,
            livrets::repartir_livrets,
            import::champs_import,
            import::analyser_import,
            import::importer,
            import::correspondances,
            import::enregistrer_correspondance,
            import::supprimer_correspondance,
            import::enregistrer_modele,
            import_pea::analyser_fichier,
            calendrier::calendrier_dividendes,
            synthese::synthese_epargne,
            patrimoine::evolution_patrimoine,
            patrimoine::ajouter_valorisation,
            patrimoine::supprimer_valorisation,
            referentiel::etat_referentiel,
            referentiel::importer_referentiel,
            referentiel::telecharger_referentiel,
            referentiel::rechercher_valeurs,
            referentiel::forcer_eligibilite,
            referentiel::importer_liste_pea_pme,
            fiche::fiche_valeur,
            fiche::enregistrer_exercice,
            fiche::supprimer_exercice,
            fiche::enregistrer_notes,
            fiche::enregistrer_profil_societe,
            suivi::catalogue_mesures,
            suivi::criteres,
            suivi::ajouter_critere,
            suivi::activer_critere,
            suivi::supprimer_critere,
            suivi::ajouter_surveillance,
            suivi::retirer_surveillance,
            suivi::tableau_suivi,
            versements::simuler_achat,
            versements::plan_versements,
            versements::apercu_plan_versements,
            versements::enregistrer_mon_plan,
            traces::traces_graphique,
            traces::ajouter_trace,
            traces::modifier_style_trace,
            traces::supprimer_trace,
            traces::aimanter,
            repartition::repartition_pea,
            repartition::repartition_globale,
            positions::positions_tous_plans,
            reperes::reperes,
            reperes::choisir_reperes,
            reperes::actualiser_reperes,
            repartition::definir_reglages_repartition,
            repartition::definir_ventilation,
            expositions::guide_exposition,
            expositions::enregistrer_exposition,
            fiscalite::simuler_per,
            repartition::proposer_reequilibrage,
            courtage::courtage,
            courtage::definir_courtage,
            retrait_pea::donnees_retrait_pea,
            retrait_pea::simuler_retrait_pea,
            synthese::reglages_synthese,
            synthese::definir_reglages_synthese,
            synthese::masquer_montants,
            synthese::definir_masquage,
            interface::preferences_interface,
            interface::definir_preference_interface,
            recherche::recherche_globale,
            demo::etat_demo,
            demo::entrer_demo,
            demo::quitter_demo,
            sauvegarde_auto::etat_sauvegarde_auto,
            sauvegarde_auto::verifier_dossier_auto,
            sauvegarde_auto::activer_sauvegarde_auto,
            sauvegarde_auto::changer_mot_de_passe_auto,
            sauvegarde_auto::desactiver_sauvegarde_auto,
            sauvegarde_auto::acquitter_sauvegarde_auto,
            sauvegarde_auto::restaurer_point_auto,
            synthese::corriger_titre,
            calendrier::enregistrer_dividende,
            calendrier::ignorer_dividende,
            calendrier::supprimer_dividende,
            import_pea::importer_positions,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement d'€scarcell");
}
