//! Référentiel des valeurs cotées sur Euronext (0.6, lot 1) : import de la liste des actions d'Euronext,
//! recherche locale, éligibilité indicative au PEA et au PEA-PME, statuts forcés par l'utilisateur.

use escarcell_core::referentiel::{
    bilan, lire_referentiel_csv, lire_siic, pea_retenu, pme_retenu, rechercher, statut_pea, statut_pme, Forcage,
    Instrument, Retenu, StatutPea, StatutPme,
};
use escarcell_core::Date;
use serde::Serialize;
use tauri::State;

use crate::commands::aujourd_hui;
use crate::store::{LigneReferentiel, Store};
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Liste des SIIC maintenue à la main, compilée dans l'application.
const SIIC: &str = include_str!("../../../catalogue/siic.toml");

const CLE_DATE_FICHIER: &str = "referentiel.date_fichier";
const CLE_IMPORTE_LE: &str = "referentiel.importe_le";
/// Liste Euronext des sociétés déclarées éligibles au PEA-PME : ISIN séparés par des virgules, et date d'import.
const CLE_PME_LISTE: &str = "pea_pme.isins";
const CLE_PME_DATE: &str = "pea_pme.importee_le";
/// Au-delà, une mise à jour est suggérée (jamais lancée automatiquement).
const JOURS_AVANT_SUGGESTION: i64 = 30;

fn siic() -> Vec<String> {
    lire_siic(SIIC).unwrap_or_default()
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EtatReferentielDto {
    pub nombre: usize,
    /// Date de la liste d'Euronext (AAAA-MM-JJ), si elle est connue.
    pub date_fichier: Option<String>,
    pub importe_le: Option<String>,
    pub a_mettre_a_jour: bool,
    /// Nombre de sociétés de la liste PEA-PME importée, et date de l'import.
    pub pme_nombre: Option<usize>,
    pub pme_importee_le: Option<String>,
}

fn liste_pme(db: &Store) -> Resultat<Option<Vec<String>>> {
    Ok(db
        .parametre(CLE_PME_LISTE)
        .map_err(err)?
        .map(|t| t.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()))
}

fn etat(db: &Store, jour: Date) -> Resultat<EtatReferentielDto> {
    let nombre = db.referentiel().map_err(err)?.iter().filter(|l| l.disparue_le.is_none()).count();
    let importe_le = db.parametre(CLE_IMPORTE_LE).map_err(err)?;
    let a_mettre_a_jour = match importe_le.as_deref().and_then(|d| d.parse::<Date>().ok()) {
        Some(d) => jour.jours_unix() - d.jours_unix() > JOURS_AVANT_SUGGESTION,
        None => false,
    };
    Ok(EtatReferentielDto {
        nombre,
        date_fichier: db.parametre(CLE_DATE_FICHIER).map_err(err)?,
        importe_le,
        a_mettre_a_jour,
        pme_nombre: liste_pme(db)?.map(|l| l.len()),
        pme_importee_le: db.parametre(CLE_PME_DATE).map_err(err)?,
    })
}

#[tauri::command]
pub fn etat_referentiel(etat_app: State<'_, Etat>) -> Resultat<EtatReferentielDto> {
    etat(&etat_app.db(), aujourd_hui())
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct BilanDto {
    pub ajoutees: usize,
    pub modifiees: usize,
    pub disparues: usize,
    pub reapparues: usize,
    pub isin_invalides: usize,
    pub hors_euro: usize,
    pub hors_perimetre: usize,
    pub etat: EtatReferentielDto,
}

fn ligne(i: &Instrument, siic: &[String], pme: Option<&[String]>) -> LigneReferentiel {
    LigneReferentiel {
        isin: i.isin.clone(),
        mic: i.mic.clone(),
        mnemonique: i.ticker.clone(),
        symbole_yahoo: i.symbole_yahoo(),
        nom: i.nom.clone(),
        marche: i.marche.clone(),
        devise: i.devise.clone(),
        statut_pea: statut_pea(&i.isin, siic).code().into(),
        // Statut inconnu tant que la liste PEA-PME d'Euronext n'a pas été importée.
        statut_pme: statut_pme(&i.isin, pme).code().into(),
        forcage_pea: None,
        forcage_pme: None,
        disparue_le: None,
    }
}

fn instrument(l: &LigneReferentiel) -> Instrument {
    Instrument {
        isin: l.isin.clone(),
        mic: l.mic.clone(),
        ticker: l.mnemonique.clone(),
        nom: l.nom.clone(),
        marche: l.marche.clone(),
        devise: l.devise.clone(),
    }
}

/// Importe le texte de la liste des actions d'Euronext. Sans copie de sécurité préalable (`avant`), rien
/// n'est écrit.
fn importer(db: &mut Store, texte: &str, jour: Date, avant: impl FnOnce(&Store) -> Resultat<()>) -> Resultat<BilanDto> {
    let lecture = lire_referentiel_csv(texte)?;
    let siic = siic();
    let existants: Vec<(Instrument, bool)> =
        db.referentiel().map_err(err)?.iter().map(|l| (instrument(l), l.disparue_le.is_some())).collect();
    let b = bilan(&existants, &lecture.instruments);
    let pme = liste_pme(db)?;
    let lignes: Vec<LigneReferentiel> = lecture.instruments.iter().map(|i| ligne(i, &siic, pme.as_deref())).collect();
    avant(db)?;
    db.remplacer_referentiel(&lignes, &jour.to_string()).map_err(err)?;
    if let Some(d) = lecture.date {
        db.definir_parametre(CLE_DATE_FICHIER, &d.to_string()).map_err(err)?;
    }
    db.definir_parametre(CLE_IMPORTE_LE, &jour.to_string()).map_err(err)?;
    Ok(BilanDto {
        ajoutees: b.ajoutees,
        modifiees: b.modifiees,
        disparues: b.disparues,
        reapparues: b.reapparues,
        isin_invalides: lecture.isin_invalides,
        hors_euro: lecture.hors_euro,
        hors_perimetre: lecture.hors_perimetre,
        etat: etat(db, jour)?,
    })
}

/// Import de la liste des actions téléchargée sur live.euronext.com (fichier CSV).
#[tauri::command]
pub fn importer_referentiel(etat_app: State<'_, Etat>, chemin: String) -> Resultat<BilanDto> {
    let octets = crate::import::lire_fichier(&chemin)?;
    let (texte, _) = escarcell_core::import_csv::decoder(&octets);
    let mut db = etat_app.db();
    importer(&mut db, &texte, aujourd_hui(), |db| {
        crate::reglages::copie_de_securite(db, &etat_app.chemin_db, "avant-referentiel").map(|_| ())
    })
}

// ---------- Téléchargement depuis Euronext ----------

/// Export CSV de la liste des actions (adresse vérifiée le 01/12/2026 : même fichier que le bouton de
/// téléchargement du site).
const URL_LISTE: &str = "https://live.euronext.com/pd_es/data/stocks/download?mics=dm_all_stock";
/// Paramètres du formulaire, déjà encodés : `args[fe_type]=csv`, `args[fe_decimal]=.`, `args[fe_date_format]=d/m/Y`.
const CORPS_LISTE: &str = "args%5Bfe_type%5D=csv&args%5Bfe_decimal%5D=.&args%5Bfe_date_format%5D=d%2Fm%2FY";
/// L'application s'identifie honnêtement auprès d'Euronext ; elle ne se fait jamais passer pour un navigateur.
const AGENT_EURONEXT: &str = crate::cours::USER_AGENT;
const REFUS: &str = "Euronext a refusé l'accès, réessayez plus tard. Vous pouvez aussi télécharger la liste sur \
                     live.euronext.com et l'importer.";

/// Suite à donner à une réponse d'Euronext.
#[derive(Debug, PartialEq, Eq)]
enum Suite {
    Lire,
    /// 403 ou 429 : arrêt immédiat, aucun nouvel essai.
    Refus,
    /// 5xx : un seul nouvel essai, 5 secondes plus tard.
    Reessayer,
    Echec(u16),
}

fn suite(code: u16) -> Suite {
    match code {
        200..=299 => Suite::Lire,
        403 | 429 => Suite::Refus,
        500..=599 => Suite::Reessayer,
        c => Suite::Echec(c),
    }
}

async fn attendre_5_secondes() {
    let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_secs(5))).await;
}

async fn telecharger_liste(http: &reqwest::Client) -> Resultat<String> {
    for essai in 0..2 {
        let dernier = essai == 1;
        let reponse = http
            .post(URL_LISTE)
            .header("User-Agent", AGENT_EURONEXT)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(CORPS_LISTE)
            .send()
            .await;
        match reponse {
            Ok(r) => match suite(r.status().as_u16()) {
                Suite::Lire => return r.text().await.map_err(|e| format!("Réponse d'Euronext illisible : {e}")),
                Suite::Refus => return Err(REFUS.into()),
                Suite::Reessayer if !dernier => attendre_5_secondes().await,
                Suite::Reessayer => return Err("Euronext ne répond pas correctement, réessayez plus tard.".into()),
                Suite::Echec(c) => return Err(format!("Euronext a répondu par une erreur ({c}).")),
            },
            Err(_) if !dernier => attendre_5_secondes().await,
            Err(e) => return Err(format!("Euronext injoignable : {e}")),
        }
    }
    Err("Euronext injoignable.".into())
}

/// Télécharge la liste des actions sur live.euronext.com puis l'importe (même contrôle qu'un fichier).
/// Lancé seulement à la demande de l'utilisateur ; aucune donnée personnelle n'est transmise.
#[tauri::command]
pub async fn telecharger_referentiel(etat_app: State<'_, Etat>) -> Resultat<BilanDto> {
    let texte = telecharger_liste(etat_app.reseau()?).await?;
    let texte = texte.strip_prefix('\u{feff}').unwrap_or(&texte).to_string();
    let mut db = etat_app.db();
    importer(&mut db, &texte, aujourd_hui(), |db| {
        crate::reglages::copie_de_securite(db, &etat_app.chemin_db, "avant-referentiel").map(|_| ())
    })
}

// ---------- Liste PEA-PME ----------

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ListePmeDto {
    /// Sociétés de la liste.
    pub nombre: usize,
    /// Valeurs du référentiel marquées « déclarée ».
    pub dans_referentiel: usize,
    pub etat: EtatReferentielDto,
}

fn importer_pme(
    db: &mut Store,
    cellules: &[Vec<String>],
    jour: Date,
    avant: impl FnOnce(&Store) -> Resultat<()>,
) -> Resultat<ListePmeDto> {
    let isins = escarcell_core::referentiel::lire_liste_pea_pme(cellules)?;
    avant(db)?;
    db.definir_parametre(CLE_PME_LISTE, &isins.join(",")).map_err(err)?;
    db.definir_parametre(CLE_PME_DATE, &jour.to_string()).map_err(err)?;
    db.appliquer_liste_pea_pme(&isins).map_err(err)?;
    let dans_referentiel = db
        .referentiel()
        .map_err(err)?
        .iter()
        .filter(|l| l.statut_pme == "declaree")
        .map(|l| l.isin.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    Ok(ListePmeDto { nombre: isins.len(), dans_referentiel, etat: etat(db, jour)? })
}

/// Import de la liste Euronext des sociétés qui déclarent leur éligibilité au PEA-PME (classeur Excel
/// téléchargé sur euronext.com/pea-pme). Les statuts forcés à la main restent prioritaires.
#[tauri::command]
pub fn importer_liste_pea_pme(etat_app: State<'_, Etat>, chemin: String) -> Resultat<ListePmeDto> {
    let tableau = crate::import::lire_tableau(&chemin)?;
    let cellules: Vec<Vec<String>> = tableau.lignes.into_iter().map(|e| e.champs).collect();
    let mut db = etat_app.db();
    importer_pme(&mut db, &cellules, aujourd_hui(), |db| {
        crate::reglages::copie_de_securite(db, &etat_app.chemin_db, "avant-liste-pea-pme").map(|_| ())
    })
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EligibiliteDto {
    /// `true` éligible (probable ou déclarée), `false` non, `None` inconnue.
    pub eligible: Option<bool>,
    /// Statut forcé à la main.
    pub manuel: bool,
}

impl From<Retenu> for EligibiliteDto {
    fn from(r: Retenu) -> Self {
        EligibiliteDto { eligible: r.eligible, manuel: r.manuel }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ValeurDto {
    pub isin: String,
    pub mic: String,
    pub mnemonique: String,
    pub nom: String,
    pub place: String,
    pub symbole_yahoo: Option<String>,
    pub pea: EligibiliteDto,
    pub pea_pme: EligibiliteDto,
    pub disparue_le: Option<String>,
    /// Enveloppes où la valeur est détenue (rapprochement par ISIN).
    pub detenue: Vec<String>,
}

fn forcage(s: &Option<String>) -> Option<Forcage> {
    s.as_deref().and_then(Forcage::depuis_code)
}

fn valeur(l: &LigneReferentiel, detenues: &[(String, String)]) -> ValeurDto {
    let place = escarcell_core::referentiel::place(&l.mic).map_or(l.marche.clone(), |p| p.libelle.to_string());
    ValeurDto {
        isin: l.isin.clone(),
        mic: l.mic.clone(),
        mnemonique: l.mnemonique.clone(),
        nom: l.nom.clone(),
        place,
        symbole_yahoo: l.symbole_yahoo.clone(),
        pea: pea_retenu(StatutPea::depuis_code(&l.statut_pea).unwrap_or(StatutPea::Inconnu), forcage(&l.forcage_pea))
            .into(),
        pea_pme: pme_retenu(
            StatutPme::depuis_code(&l.statut_pme).unwrap_or(StatutPme::Inconnu),
            forcage(&l.forcage_pme),
        )
        .into(),
        disparue_le: l.disparue_le.clone(),
        detenue: detenues.iter().filter(|(isin, _)| *isin == l.isin).map(|(_, e)| e.clone()).collect(),
    }
}

const LIMITE: usize = 50;

fn chercher(db: &Store, requete: &str) -> Resultat<Vec<ValeurDto>> {
    let lignes = db.referentiel().map_err(err)?;
    let instruments: Vec<Instrument> = lignes.iter().map(instrument).collect();
    let detenues: Vec<(String, String)> = db
        .toutes_positions()
        .map_err(err)?
        .into_iter()
        .filter(|p| p.quantite_micro > 0)
        .filter_map(|p| p.isin.map(|i| (i, p.enveloppe)))
        .collect();
    Ok(rechercher(&instruments, requete, LIMITE)
        .into_iter()
        .filter_map(|i| lignes.iter().find(|l| l.isin == i.isin && l.mic == i.mic))
        .map(|l| valeur(l, &detenues))
        .collect())
}

/// Recherche locale (hors ligne) par nom, mnémonique ou ISIN.
#[tauri::command]
pub fn rechercher_valeurs(etat_app: State<'_, Etat>, requete: String) -> Resultat<Vec<ValeurDto>> {
    chercher(&etat_app.db(), &requete)
}

/// Valeur du référentiel correspondant à une ligne du PEA ou du PEA-PME (rapprochée par ISIN).
#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct LienDto {
    pub mic: String,
    pub place: String,
    pub pea: EligibiliteDto,
    pub pea_pme: EligibiliteDto,
}

/// Places de Paris d'abord.
fn rang_paris(mic: &str) -> u8 {
    match mic {
        "XPAR" => 0,
        "ALXP" => 1,
        "XMLI" => 2,
        _ => 3,
    }
}

/// Cotation retenue pour une ligne : celle dont le symbole Yahoo est celui de la ligne, sinon une cotation
/// encore présente dans la liste (Paris d'abord), sinon la première.
pub fn lien(db: &Store, isin: Option<&str>, symbole: &str) -> Resultat<Option<LienDto>> {
    let Some(isin) = isin else { return Ok(None) };
    let lignes = db.referentiel_isin(isin).map_err(err)?;
    let choisie = lignes
        .iter()
        .find(|l| l.symbole_yahoo.as_deref() == Some(symbole))
        .or_else(|| lignes.iter().filter(|l| l.disparue_le.is_none()).min_by_key(|l| rang_paris(&l.mic)))
        .or(lignes.first());
    Ok(choisie.map(|l| {
        let v = valeur(l, &[]);
        LienDto { mic: v.mic, place: v.place, pea: v.pea, pea_pme: v.pea_pme }
    }))
}

fn forcer(db: &Store, isin: &str, plan: &str, valeur: Option<&str>) -> Resultat<()> {
    if !["pea", "pme"].contains(&plan) {
        return Err("Enveloppe inconnue.".into());
    }
    if let Some(v) = valeur {
        Forcage::depuis_code(v).ok_or("Statut inconnu : « oui » ou « non » attendu.")?;
    }
    if db.forcer_eligibilite(isin, plan, valeur).map_err(err)? == 0 {
        return Err("Valeur introuvable dans le référentiel.".into());
    }
    Ok(())
}

/// Force l'éligibilité d'une valeur (`plan` : « pea » ou « pme » ; `valeur` : « oui », « non », ou rien pour
/// revenir au calcul). Le statut forcé n'est jamais écrasé par une mise à jour du référentiel.
#[tauri::command]
pub fn forcer_eligibilite(
    etat_app: State<'_, Etat>,
    isin: String,
    plan: String,
    valeur: Option<String>,
) -> Resultat<()> {
    forcer(&etat_app.db(), &isin, &plan, valeur.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTE: &str = "Name;ISIN;Symbol;Market;Currency\n\"European Equities\"\n\"01 Dec 2026\"\nALPHA;FR0000120271;ALP;\"Euronext Paris, Brussels\";EUR\nGECINA;FR0010040865;GFC;Euronext Paris;EUR\nBETA;US0378331005;BET;Euronext Paris;EUR\nNEURONES;FR0004050250;NRO;Euronext Paris;EUR\n";

    fn jour(s: &str) -> Date {
        s.parse().unwrap()
    }

    #[test]
    fn import_recherche_et_eligibilite() {
        let mut db = Store::en_memoire().unwrap();
        let b = importer(&mut db, LISTE, jour("2026-12-01"), |_| Ok(())).unwrap();
        assert_eq!((b.ajoutees, b.modifiees, b.disparues), (5, 0, 0));
        assert_eq!(b.etat.nombre, 5);
        assert_eq!(b.etat.date_fichier.as_deref(), Some("2026-12-01"));
        let r = chercher(&db, "alpha").unwrap();
        assert_eq!(r.iter().map(|v| v.place.as_str()).collect::<Vec<_>>(), vec!["Paris", "Bruxelles"]);
        assert_eq!(r[0].pea, EligibiliteDto { eligible: Some(true), manuel: false });
        assert_eq!(r[0].pea_pme, EligibiliteDto { eligible: None, manuel: false });
        assert_eq!(r[0].symbole_yahoo.as_deref(), Some("ALP.PA"));
        // SIIC de la liste et émetteur américain : non éligibles.
        assert_eq!(chercher(&db, "gecina").unwrap()[0].pea.eligible, Some(false));
        assert_eq!(chercher(&db, "beta").unwrap()[0].pea.eligible, Some(false));
    }

    #[test]
    fn forcage_survit_a_une_mise_a_jour_et_valeur_disparue_gardee() {
        let mut db = Store::en_memoire().unwrap();
        importer(&mut db, LISTE, jour("2026-12-01"), |_| Ok(())).unwrap();
        forcer(&db, "US0378331005", "pea", Some("oui")).unwrap();
        assert!(forcer(&db, "US0378331005", "pea", Some("peut-être")).is_err());
        assert!(forcer(&db, "FR0000000000", "pea", Some("oui")).is_err());
        // Nouvelle liste sans NEURONES : marquée disparue, jamais supprimée ; le forçage est gardé.
        let sans = LISTE.replace("NEURONES;FR0004050250;NRO;Euronext Paris;EUR\n", "");
        let b = importer(&mut db, &sans, jour("2027-01-15"), |_| Ok(())).unwrap();
        assert_eq!((b.ajoutees, b.disparues), (0, 1));
        assert_eq!(b.etat.nombre, 4);
        let beta = &chercher(&db, "beta").unwrap()[0];
        assert_eq!(beta.pea, EligibiliteDto { eligible: Some(true), manuel: true });
        let nro = &chercher(&db, "neurones").unwrap()[0];
        assert_eq!(nro.disparue_le.as_deref(), Some("2027-01-15"));
        // Retour au calcul.
        forcer(&db, "US0378331005", "pea", None).unwrap();
        assert_eq!(chercher(&db, "beta").unwrap()[0].pea, EligibiliteDto { eligible: Some(false), manuel: false });
        // La valeur revient : plus disparue.
        let b = importer(&mut db, LISTE, jour("2027-02-01"), |_| Ok(())).unwrap();
        assert_eq!(b.reapparues, 1);
        assert!(chercher(&db, "neurones").unwrap()[0].disparue_le.is_none());
    }

    #[test]
    fn fichier_refuse_rien_n_est_ecrit_et_suggestion_apres_30_jours() {
        let mut db = Store::en_memoire().unwrap();
        assert!(importer(&mut db, "a;b\n1;2\n", jour("2026-12-01"), |_| Ok(())).is_err());
        // Copie de sécurité impossible : rien n'est écrit.
        assert!(importer(&mut db, LISTE, jour("2026-12-01"), |_| Err("disque plein".into())).is_err());
        assert_eq!(etat(&db, jour("2026-12-01")).unwrap().nombre, 0);
        importer(&mut db, LISTE, jour("2026-12-01"), |_| Ok(())).unwrap();
        assert!(!etat(&db, jour("2026-12-31")).unwrap().a_mettre_a_jour);
        assert!(etat(&db, jour("2027-01-01")).unwrap().a_mettre_a_jour);
    }

    #[test]
    fn liste_pea_pme_importee_puis_reprise_a_la_mise_a_jour() {
        let mut db = Store::en_memoire().unwrap();
        importer(&mut db, LISTE, jour("2026-12-01"), |_| Ok(())).unwrap();
        assert_eq!(chercher(&db, "neurones").unwrap()[0].pea_pme.eligible, None);
        let mut cellules = vec![vec!["Code ISIN".to_string()], vec!["FR0004050250".to_string()]];
        for i in [
            "FR0013341781",
            "FR0000120073",
            "NL0000235190",
            "FR0000130809",
            "FR0000121964",
            "FR0000064578",
            "FR0000035081",
            "FR0010828137",
            "FR0010241638",
        ] {
            cellules.push(vec![i.to_string()]);
        }
        let r = importer_pme(&mut db, &cellules, jour("2026-12-02"), |_| Ok(())).unwrap();
        assert_eq!((r.nombre, r.dans_referentiel), (10, 1));
        assert_eq!(r.etat.pme_nombre, Some(10));
        assert_eq!(
            chercher(&db, "neurones").unwrap()[0].pea_pme,
            EligibiliteDto { eligible: Some(true), manuel: false }
        );
        assert_eq!(chercher(&db, "alpha").unwrap()[0].pea_pme.eligible, Some(false));
        // Le forçage prime ; une mise à jour du référentiel reprend la liste importée.
        forcer(&db, "FR0000120271", "pme", Some("oui")).unwrap();
        importer(&mut db, LISTE, jour("2026-12-03"), |_| Ok(())).unwrap();
        assert_eq!(chercher(&db, "neurones").unwrap()[0].pea_pme.eligible, Some(true));
        assert_eq!(chercher(&db, "alpha").unwrap()[0].pea_pme, EligibiliteDto { eligible: Some(true), manuel: true });
        // Fichier qui n'est pas la liste : rien n'est écrit.
        assert!(importer_pme(&mut db, &cellules[..3], jour("2026-12-04"), |_| Ok(())).is_err());
        assert_eq!(etat(&db, jour("2026-12-04")).unwrap().pme_importee_le.as_deref(), Some("2026-12-02"));
    }

    #[test]
    fn reponses_d_euronext() {
        assert_eq!(suite(200), Suite::Lire);
        assert_eq!(suite(403), Suite::Refus);
        assert_eq!(suite(429), Suite::Refus);
        assert_eq!(suite(503), Suite::Reessayer);
        assert_eq!(suite(404), Suite::Echec(404));
        // Identification honnête : jamais un agent de navigateur.
        assert!(AGENT_EURONEXT.starts_with("escarcell/") && !AGENT_EURONEXT.contains("Mozilla"));
        assert!(CORPS_LISTE.contains("fe_type%5D=csv"));
    }

    #[test]
    fn valeur_detenue_rapprochee_par_isin() {
        let mut db = Store::en_memoire().unwrap();
        importer(&mut db, LISTE, jour("2026-12-01"), |_| Ok(())).unwrap();
        db.ajouter_position(&crate::store::Position {
            id: 0,
            enveloppe: "PEA_PME".into(),
            isin: Some("FR0004050250".into()),
            symbole: "NRO.PA".into(),
            nom: "Neurones".into(),
            quantite_micro: 10_000_000,
            pru_micro: 40_000_000,
            pays: None,
            journal: false,
        })
        .unwrap();
        assert_eq!(chercher(&db, "neurones").unwrap()[0].detenue, vec!["PEA_PME".to_string()]);
        // Lien depuis une ligne : cotation du même symbole Yahoo de préférence.
        let l = lien(&db, Some("FR0000120271"), "ALP.BR").unwrap().unwrap();
        assert_eq!((l.mic.as_str(), l.place.as_str()), ("XBRU", "Bruxelles"));
        assert_eq!(lien(&db, Some("FR0000120271"), "ALP.XX").unwrap().unwrap().mic, "XPAR");
        assert!(lien(&db, Some("FR0000131104"), "BNP.PA").unwrap().is_none());
        assert!(lien(&db, None, "X").unwrap().is_none());
    }
}
