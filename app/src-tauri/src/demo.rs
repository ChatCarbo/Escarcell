//! Mode démo (0.6.5) : une base séparée, `escarcell-demo.db`, remplie de données fictives générées par le
//! cœur (`escarcell_core::demo`).
//!
//! * La base réelle est **fermée** pendant la démo : elle n'est jamais ouverte, donc jamais écrite.
//! * La base de démo est recréée à chaque entrée : ce qui y est modifié est perdu à la sortie.
//! * Aucun accès réseau (`Etat::reseau` refuse), aucune sauvegarde ni restauration, aucune copie de sécurité.
//! * Les cours historiques sont régénérés à la demande à partir de la graine : rien n'est téléchargé.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use escarcell_core::demo::{self as donnees, Demo};
use escarcell_core::Date;
use tauri::State;

use crate::store::{Compte, Critere, LigneReferentiel, Operation, Position, ProfilSociete, Store};
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Message des fonctions coupées en démo.
pub const INDISPONIBLE: &str = "Indisponible en mode démo.";
const GRAINE: &str = "demo.graine";
const FIN: &str = "demo.fin";

/// Fichier de la base de démo, à côté de la base réelle.
pub fn chemin_demo(chemin_reel: &Path) -> PathBuf {
    chemin_reel.parent().map(Path::to_path_buf).unwrap_or_default().join("escarcell-demo.db")
}

/// Horodatage de 17 h 35 (clôture) le jour `d`, en secondes Unix.
fn cloture(d: Date) -> i64 {
    d.jours_unix() * 86_400 + 16 * 3_600 + 35 * 60
}

/// Écrit le jeu de données dans une base de démo, avec les mêmes contrôles qu'une saisie pour les livrets.
pub fn remplir(db: &mut Store, d: &Demo) -> Resultat<()> {
    if !db.est_demo() {
        return Err("Les données de démo ne s'écrivent que dans la base de démo.".into());
    }
    let jour = d.fin.to_string();
    let maj = cloture(d.fin);
    db.definir_parametre(GRAINE, &d.graine.to_string()).map_err(err)?;
    db.definir_parametre(FIN, &jour).map_err(err)?;

    // Livrets : chaque livret est contrôlé comme une saisie (plafond, solde, quinzaines).
    for l in &d.livrets {
        let nom = crate::livrets::TYPES.iter().find(|(t, _)| *t == l.type_).map(|(_, n)| *n).unwrap_or(l.type_);
        let compte = Compte {
            id: 0,
            nom: nom.into(),
            type_: l.type_.into(),
            etablissement: "Banque Démo".into(),
            produit: None,
            ouverture: l.ouverture.to_string(),
        };
        let compte_id = db.ajouter_compte(&compte).map_err(err)?;
        for m in &l.mouvements {
            let type_ = match m.sens {
                escarcell_core::livret::Sens::Depot => "VERSEMENT",
                escarcell_core::livret::Sens::Retrait => "RETRAIT",
                escarcell_core::livret::Sens::Depart => "VALORISATION",
            };
            db.ajouter_operation(&Operation {
                id: 0,
                compte_id,
                date: m.date.to_string(),
                type_: type_.into(),
                montant_cents: Some(m.montant.cents()),
                isin: None,
                quantite_micro: None,
                cours_micro: None,
                frais_cents: 0,
                valeur_plan_cents: None,
                libelle: Some("Opération fictive (démo)".into()),
            })
            .map_err(err)?;
        }
        let ops = db.operations(compte_id).map_err(err)?;
        let releves = db.interets_releves(compte_id).map_err(err)?;
        if !crate::livrets::anomalies(l.type_, &ops, &releves)?.is_empty() {
            return Err(format!("Données de démo incohérentes ({}).", l.type_));
        }
    }

    // Référentiel, cours, dividendes et profils des 30 valeurs fictives.
    let lignes_ref: Vec<LigneReferentiel> = d
        .valeurs
        .iter()
        .map(|v| LigneReferentiel {
            isin: v.isin.clone(),
            mic: v.mic.into(),
            mnemonique: v.mnemonique.clone(),
            symbole_yahoo: Some(v.symbole.clone()),
            nom: v.nom.clone(),
            marche: if v.mic == "ALXP" { "Euronext Growth Paris" } else { "Euronext Paris" }.into(),
            devise: "EUR".into(),
            statut_pea: "probable".into(),
            statut_pme: if v.pme { "declaree" } else { "non_declaree" }.into(),
            forcage_pea: None,
            forcage_pme: None,
            disparue_le: None,
        })
        .collect();
    db.remplacer_referentiel(&lignes_ref, &jour).map_err(err)?;
    for (v, c) in d.valeurs.iter().zip(&d.cours) {
        db.enregistrer_cotation_complete(
            &v.symbole,
            c.dernier_micro,
            Some(c.precedent_micro),
            cloture(c.date),
            "Démo (cours fictifs)",
        )
        .map_err(err)?;
        let divs: Vec<(String, i64)> = c.dividendes.iter().map(|(dt, m)| (dt.to_string(), *m)).collect();
        db.remplacer_dividendes(&v.symbole, &divs).map_err(err)?;
        db.definir_infos_titre(&v.symbole, c.un_an_micro, maj).map_err(err)?;
        db.enregistrer_profil(&v.symbole, if v.etf { "ETF" } else { "Action" }, v.secteur, maj).map_err(err)?;
    }

    // Lignes du PEA et du PEA-PME, versements et ouverture des plans.
    for l in &d.lignes {
        let v = &d.valeurs[l.numero - 1];
        db.ajouter_position(&Position {
            id: 0,
            enveloppe: l.enveloppe.into(),
            isin: Some(v.isin.clone()),
            symbole: v.symbole.clone(),
            nom: v.nom.clone(),
            quantite_micro: l.quantite_micro,
            pru_micro: l.pru_micro,
            pays: Some("FR".into()),
            journal: false,
        })
        .map_err(err)?;
    }
    use crate::synthese::{OUVERTURE_PEA, OUVERTURE_PME, VERSEMENTS_PEA, VERSEMENTS_PME};
    db.definir_parametre(VERSEMENTS_PEA, &d.versements_pea.cents().to_string()).map_err(err)?;
    db.definir_parametre(OUVERTURE_PEA, &d.ouverture_pea.to_string()).map_err(err)?;
    db.definir_parametre(VERSEMENTS_PME, &d.versements_pme.cents().to_string()).map_err(err)?;
    db.definir_parametre(OUVERTURE_PME, &d.ouverture_pme.to_string()).map_err(err)?;
    for (date, env, valeur) in &d.valorisations {
        db.enregistrer_valorisation(&date.to_string(), env, valeur.cents(), "auto").map_err(err)?;
    }

    // Analyse des actions : fondamentaux et profil de deux sociétés, critères d'exemple, liste de surveillance.
    for (numero, exercices) in &d.fondamentaux {
        let v = &d.valeurs[numero - 1];
        for e in exercices {
            db.enregistrer_exercice(&v.isin, "manuel", e, &jour).map_err(err)?;
        }
        db.enregistrer_profil_societe(
            &v.isin,
            &ProfilSociete {
                secteur: v.secteur.map(Into::into),
                industrie: v.industrie.map(Into::into),
                pays_siege: Some("FR".into()),
                site: None,
                source: "manuel".into(),
                maj: jour.clone(),
            },
        )
        .map_err(err)?;
    }
    for c in &d.criteres {
        db.ajouter_critere(
            &Critere {
                id: 0,
                nom: c.nom.into(),
                portee: c.portee.into(),
                mesure: c.mesure.into(),
                operateur: c.operateur.into(),
                seuil: c.seuil.into(),
                enveloppe: "TOUS".into(),
                actif: true,
            },
            &jour,
        )
        .map_err(err)?;
    }
    for numero in &d.surveillance {
        let v = &d.valeurs[numero - 1];
        db.ajouter_surveillance(&v.isin, v.mic, None, &jour).map_err(err)?;
    }
    Ok(())
}

/// Entre en démo : base de démo neuve et remplie, puis échangée avec la base réelle, qui est fermée.
pub fn entrer(db: &Mutex<Store>, chemin_reel: &Path, d: &Demo) -> Resultat<()> {
    let mut demo = Store::creer_demo(&chemin_demo(chemin_reel)).map_err(err)?;
    remplir(&mut demo, d)?;
    let mut g = db.lock().unwrap_or_else(|e| e.into_inner());
    if g.est_demo() {
        *g = demo; // déjà en démo : la base est simplement recréée
    } else {
        let reelle = std::mem::replace(&mut *g, demo);
        drop(reelle); // la base réelle est fermée pendant toute la démo
    }
    Ok(())
}

/// Quitte la démo : la base réelle est rouverte, la base de démo fermée et supprimée.
pub fn quitter(db: &Mutex<Store>, chemin_reel: &Path) -> Resultat<()> {
    let mut g = db.lock().unwrap_or_else(|e| e.into_inner());
    if !g.est_demo() {
        return Ok(());
    }
    let reelle = Store::ouvrir(chemin_reel).map_err(err)?;
    let demo = std::mem::replace(&mut *g, reelle);
    drop(demo);
    for suffixe in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffixe}", chemin_demo(chemin_reel).display()));
    }
    Ok(())
}

/// Cours historiques d'une valeur de démo, régénérés à partir de la graine (aucun appel réseau).
pub fn bougies(db: &Store, symbole: &str) -> Resultat<Vec<escarcell_core::analyse::Bougie>> {
    let graine = db.parametre(GRAINE).map_err(err)?.and_then(|g| g.parse().ok()).unwrap_or(donnees::GRAINE);
    let fin = db.parametre(FIN).map_err(err)?.and_then(|f| f.parse().ok()).unwrap_or_else(donnees::fin_reference);
    let numero = donnees::numero_du_symbole(symbole).ok_or_else(|| format!("{symbole} : {INDISPONIBLE}"))?;
    Ok(donnees::bougies(graine, fin, numero))
}

/// La base ne contient encore rien : ni livret, ni ligne, ni valeur du référentiel.
fn est_vide(db: &Store) -> Resultat<bool> {
    Ok(db.comptes().map_err(err)?.is_empty()
        && db.toutes_positions().map_err(err)?.is_empty()
        && db.referentiel().map_err(err)?.is_empty())
}

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct EtatDemo {
    pub actif: bool,
    /// Base réelle vide : premier lancement, la démo est proposée.
    pub base_vide: bool,
}

#[tauri::command]
pub fn etat_demo(etat: State<'_, Etat>) -> Resultat<EtatDemo> {
    let actif = etat.en_demo();
    let base_vide = !actif && est_vide(&etat.db())?;
    Ok(EtatDemo { actif, base_vide })
}

#[tauri::command]
pub fn entrer_demo(etat: State<'_, Etat>) -> Resultat<()> {
    let d = donnees::generer_demo_au(donnees::GRAINE, crate::commands::aujourd_hui());
    entrer(etat.base(), &etat.chemin_db, &d)?;
    etat.marquer_demo(true);
    crate::recherche::invalider(&etat.recherche);
    Ok(())
}

#[tauri::command]
pub fn quitter_demo(etat: State<'_, Etat>) -> Resultat<()> {
    quitter(etat.base(), &etat.chemin_db)?;
    etat.marquer_demo(false);
    crate::recherche::invalider(&etat.recherche);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use escarcell_core::Money;
    use std::hash::{Hash, Hasher};

    fn empreinte(chemin: &Path) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::fs::read(chemin).unwrap().hash(&mut h);
        h.finish()
    }

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("escarcell-test-demo-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn la_demo_passe_les_controles_de_saisie() {
        let mut db = Store::en_memoire_demo().unwrap();
        let d = donnees::generer_demo(donnees::GRAINE);
        remplir(&mut db, &d).unwrap();
        assert_eq!(db.comptes().unwrap().len(), 3);
        assert_eq!(db.toutes_positions().unwrap().len(), 11);
        assert_eq!(db.referentiel().unwrap().len(), donnees::NB_VALEURS);
        assert_eq!(db.criteres().unwrap().len(), 3);
        assert_eq!(db.surveillance().unwrap().len(), 3);
        // Le portefeuille se calcule comme un vrai : valeurs positives, sous les plafonds.
        let pf = crate::portefeuille::calculer(&db, crate::enveloppe::Enveloppe::Pea, d.fin).unwrap();
        assert!(pf.valeur_cents > 0);
        assert!(Money::from_cents(pf.investi_cents) <= d.versements_pea);
        assert!(bougies(&db, "DEMO1.PA").unwrap().len() > 1_000);
        assert!(bougies(&db, "AI.PA").is_err());
    }

    #[test]
    fn isin_de_demo_refuses_dans_la_base_reelle() {
        let reelle = Store::en_memoire().unwrap();
        let p = Position {
            id: 0,
            enveloppe: "PEA".into(),
            isin: Some(donnees::isin_demo(1)),
            symbole: "DEMO1.PA".into(),
            nom: "Démo Industrie SA".into(),
            quantite_micro: 1_000_000,
            pru_micro: 1_000_000,
            pays: None,
            journal: false,
        };
        // Refusé par un déclencheur de la connexion (message « identifiant réservé au mode démo »).
        assert!(reelle.ajouter_position(&p).is_err());
        assert!(reelle.ajouter_surveillance(&donnees::isin_demo(2), "XPAR", None, "2026-12-01").is_err());
        // Un ISIN ordinaire passe.
        assert!(reelle.ajouter_position(&Position { isin: Some("FR0000120073".into()), ..p.clone() }).is_ok());
        // Dans la base de démo, l'ISIN de démo est accepté ; on ne peut pas y écrire les données de démo ailleurs.
        assert!(Store::en_memoire_demo().unwrap().ajouter_position(&p).is_ok());
        let mut autre = Store::en_memoire().unwrap();
        assert!(remplir(&mut autre, &donnees::generer_demo(1)).is_err());
    }

    #[test]
    fn la_base_reelle_n_est_pas_touchee_pendant_la_demo() {
        let d = dossier("isolation");
        let chemin = d.join("escarcell.db");
        {
            let s = Store::ouvrir(&chemin).unwrap();
            s.definir_parametre("essai", "réel").unwrap();
        }
        let avant = empreinte(&chemin);
        let db = Mutex::new(Store::ouvrir(&chemin).unwrap());
        entrer(&db, &chemin, &donnees::generer_demo(donnees::GRAINE)).unwrap();
        assert!(db.lock().unwrap().est_demo());
        // Session de démo : écritures dans la base de démo seulement.
        db.lock().unwrap().definir_parametre("essai", "démo").unwrap();
        db.lock().unwrap().effacer_tout().unwrap();
        assert_eq!(empreinte(&chemin), avant, "base réelle modifiée pendant la démo");
        // Nouvelle entrée : base de démo recréée, la modification est perdue.
        entrer(&db, &chemin, &donnees::generer_demo(donnees::GRAINE)).unwrap();
        assert_eq!(db.lock().unwrap().comptes().unwrap().len(), 3);
        quitter(&db, &chemin).unwrap();
        assert!(!db.lock().unwrap().est_demo());
        assert_eq!(db.lock().unwrap().parametre("essai").unwrap().as_deref(), Some("réel"));
        assert!(!chemin_demo(&chemin).exists());
        drop(db);
        assert_eq!(empreinte(&chemin), avant);
        let _ = std::fs::remove_dir_all(&d);
    }
}
