//! Fiche d'une valeur (0.6, lot 3) : aperçu (cours, éligibilité, position détenue), données fondamentales
//! par exercice et ratios calculés par €scarcell, profil de la société, notes de l'utilisateur.
//! Des faits, jamais des recommandations.

use escarcell_core::ratios::{
    annees_dividende_stable_ou_en_hausse, bpa, croissance, dette_nette, dette_nette_sur_ebitda, fusionner, gearing,
    marge_nette, marge_operationnelle, per, rendement, roe, taux_distribution, Exercice, Grandeur, Ratio,
};
use escarcell_core::{Date, Price};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::aujourd_hui;
use crate::referentiel::{lien, LienDto};
use crate::store::{ProfilSociete, Store};
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Avantages concurrentiels que l'utilisateur peut cocher (jamais déduits par l'application).
pub const AVANTAGES: [&str; 6] = ["marque", "couts_de_changement", "effets_de_reseau", "couts", "brevets", "autre"];

#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
pub struct RatioDto {
    pub valeur: Option<i64>,
    /// « valeur », « non_significatif » ou « indisponible ».
    pub statut: &'static str,
    pub raison: Option<&'static str>,
}

impl From<Ratio> for RatioDto {
    fn from(r: Ratio) -> Self {
        match r {
            Ratio::Valeur(v) => RatioDto { valeur: Some(v), statut: "valeur", raison: None },
            Ratio::NonSignificatif(m) => RatioDto { valeur: None, statut: "non_significatif", raison: Some(m) },
            Ratio::Indisponible(m) => RatioDto { valeur: None, statut: "indisponible", raison: Some(m) },
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ExerciceDto {
    pub annee: i32,
    pub devise: String,
    /// « manuel », « yahoo » ou « mixte » (saisie complétée par la récupération automatique).
    pub source: &'static str,
    pub recupere_le: Option<String>,
    pub chiffre_affaires: Option<i64>,
    pub ebitda: Option<i64>,
    pub resultat_operationnel: Option<i64>,
    pub resultat_net: Option<i64>,
    pub dette_brute: Option<i64>,
    pub tresorerie: Option<i64>,
    pub capitaux_propres: Option<i64>,
    pub actions: Option<i64>,
    pub dpa_micro: Option<i64>,
    /// Saisie manuelle de l'exercice, pour la modifier.
    pub saisie: Option<SaisieExercice>,
    pub bpa: RatioDto,
    pub taux_distribution: RatioDto,
    pub marge_operationnelle: RatioDto,
    pub marge_nette: RatioDto,
    pub dette_nette: Option<i64>,
    pub dette_nette_sur_ebitda: RatioDto,
    pub gearing: RatioDto,
    pub roe: RatioDto,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CroissanceDto {
    pub ca_3: RatioDto,
    pub ca_5: RatioDto,
    pub bpa_3: RatioDto,
    pub bpa_5: RatioDto,
    pub dpa_3: RatioDto,
    pub dpa_5: RatioDto,
    pub annees_dividende: u32,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CoursDto {
    pub cours_micro: i64,
    pub devise: String,
    pub horodatage: i64,
    pub source: String,
    /// Clôture précédente lue avec ce cours : enregistrée avec lui, jamais affichée dans la fiche.
    #[serde(skip)]
    pub cloture_precedente_micro: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct PositionDto {
    pub enveloppe: String,
    pub symbole: String,
    pub quantite_micro: i64,
    pub pru_micro: i64,
    pub investi_cents: i64,
    pub valeur_cents: Option<i64>,
    pub pv_cents: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct NotesDto {
    pub these: Option<String>,
    pub avantages: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct FicheDto {
    pub isin: String,
    pub nom: String,
    pub mnemonique: Option<String>,
    pub symbole: Option<String>,
    pub referentiel: Option<LienDto>,
    pub cours: Option<CoursDto>,
    pub positions: Vec<PositionDto>,
    /// Du plus récent au plus ancien.
    pub exercices: Vec<ExerciceDto>,
    /// Ratios au cours actuel, sur le dernier exercice connu.
    pub per: RatioDto,
    pub rendement: RatioDto,
    pub croissance: CroissanceDto,
    pub profil: Option<ProfilSociete>,
    pub notes: NotesDto,
    pub automatique: AutomatiqueDto,
}

/// Exercice fusionné, son origine, la date de récupération automatique et la saisie manuelle.
type Fusionne = (Exercice, &'static str, Option<String>, Option<Exercice>);

/// Exercices fusionnés (manuel > automatique, champ par champ), avec leur origine.
fn exercices_fusionnes(db: &Store, isin: &str) -> Resultat<Vec<Fusionne>> {
    let lignes = db.exercices(isin).map_err(err)?;
    let mut annees: Vec<i32> = lignes.iter().map(|(_, e, _)| e.annee).collect();
    annees.sort_unstable();
    annees.dedup();
    Ok(annees
        .into_iter()
        .rev()
        .filter_map(|a| {
            let auto = lignes.iter().find(|(s, e, _)| s == "yahoo" && e.annee == a);
            let manuel = lignes.iter().find(|(s, e, _)| s == "manuel" && e.annee == a);
            let source = match (auto, manuel) {
                (Some(_), Some(_)) => "mixte",
                (None, Some(_)) => "manuel",
                _ => "yahoo",
            };
            let recupere_le = auto.map(|(_, _, d)| d.clone());
            fusionner(auto.map(|(_, e, _)| e), manuel.map(|(_, e, _)| e))
                .map(|e| (e, source, recupere_le, manuel.map(|(_, e, _)| e.clone())))
        })
        .collect())
}

fn exercice_dto(
    e: &Exercice,
    source: &'static str,
    recupere_le: Option<String>,
    saisie: Option<Exercice>,
) -> ExerciceDto {
    ExerciceDto {
        annee: e.annee,
        devise: e.devise.clone(),
        source,
        recupere_le,
        chiffre_affaires: e.chiffre_affaires,
        ebitda: e.ebitda,
        resultat_operationnel: e.resultat_operationnel,
        resultat_net: e.resultat_net,
        dette_brute: e.dette_brute,
        tresorerie: e.tresorerie,
        capitaux_propres: e.capitaux_propres,
        actions: e.actions,
        dpa_micro: e.dpa.map(|d| d.micro()),
        saisie: saisie.as_ref().map(SaisieExercice::from),
        bpa: bpa(e).into(),
        taux_distribution: taux_distribution(e).into(),
        marge_operationnelle: marge_operationnelle(e).into(),
        marge_nette: marge_nette(e).into(),
        dette_nette: dette_nette(e),
        dette_nette_sur_ebitda: dette_nette_sur_ebitda(e).into(),
        gearing: gearing(e).into(),
        roe: roe(e).into(),
    }
}

/// Construit la fiche. `cours_en_direct` : cours tout juste récupéré, sinon le dernier enregistré est utilisé.
pub(crate) fn construire(db: &Store, isin: &str, cours_en_direct: Option<CoursDto>) -> Resultat<FicheDto> {
    let cotations = db.referentiel_isin(isin).map_err(err)?;
    let positions: Vec<crate::store::Position> = db
        .toutes_positions()
        .map_err(err)?
        .into_iter()
        .filter(|p| p.isin.as_deref() == Some(isin) && p.quantite_micro > 0)
        .collect();
    let symbole = positions.first().map(|p| p.symbole.clone()).or_else(|| symbole_reference(&cotations));
    let referentiel = match &symbole {
        Some(s) => lien(db, Some(isin), s)?,
        None => lien(db, Some(isin), "")?,
    };
    let nom = cotations
        .first()
        .map(|c| c.nom.clone())
        .or_else(|| positions.first().map(|p| p.nom.clone()))
        .ok_or("Valeur inconnue : ni dans le référentiel, ni dans vos lignes.")?;
    let cours = match cours_en_direct {
        Some(c) => Some(c),
        None => match &symbole {
            Some(s) => db.dernier_cours(s).map_err(err)?.map(|c| CoursDto {
                cours_micro: c.cours_micro,
                devise: "EUR".into(),
                horodatage: c.horodatage,
                source: c.source,
                cloture_precedente_micro: c.cloture_precedente_micro,
            }),
            None => None,
        },
    };
    let positions = positions
        .into_iter()
        .map(|p| {
            let investi = Price::from_micro(p.pru_micro).valeur(p.quantite_micro);
            let valeur = cours.as_ref().map(|c| Price::from_micro(c.cours_micro).valeur(p.quantite_micro));
            PositionDto {
                enveloppe: p.enveloppe,
                symbole: p.symbole,
                quantite_micro: p.quantite_micro,
                pru_micro: p.pru_micro,
                investi_cents: investi.cents(),
                valeur_cents: valeur.map(|v| v.cents()),
                pv_cents: valeur.map(|v| (v - investi).cents()),
            }
        })
        .collect();
    let fusion = exercices_fusionnes(db, isin)?;
    let bruts: Vec<Exercice> = fusion.iter().map(|(e, _, _, _)| e.clone()).collect();
    let dernier = bruts.first();
    let (per_, rendement_) = match (dernier, &cours) {
        (Some(e), Some(c)) => (
            per(Price::from_micro(c.cours_micro), &c.devise, e),
            rendement(Price::from_micro(c.cours_micro), &c.devise, e),
        ),
        (None, _) => (Ratio::Indisponible("aucun exercice"), Ratio::Indisponible("aucun exercice")),
        (_, None) => (Ratio::Indisponible("cours inconnu"), Ratio::Indisponible("cours inconnu")),
    };
    let (these, avantages) = db.notes_recherche(isin).map_err(err)?.unwrap_or((None, None));
    Ok(FicheDto {
        isin: isin.to_string(),
        nom,
        mnemonique: cotations.first().map(|c| c.mnemonique.clone()),
        symbole,
        referentiel,
        cours,
        positions,
        per: per_.into(),
        rendement: rendement_.into(),
        croissance: CroissanceDto {
            ca_3: croissance(&bruts, Grandeur::ChiffreAffaires, 3).into(),
            ca_5: croissance(&bruts, Grandeur::ChiffreAffaires, 5).into(),
            bpa_3: croissance(&bruts, Grandeur::Bpa, 3).into(),
            bpa_5: croissance(&bruts, Grandeur::Bpa, 5).into(),
            dpa_3: croissance(&bruts, Grandeur::Dpa, 3).into(),
            dpa_5: croissance(&bruts, Grandeur::Dpa, 5).into(),
            annees_dividende: annees_dividende_stable_ou_en_hausse(&bruts),
        },
        exercices: fusion.into_iter().map(|(e, s, d, m)| exercice_dto(&e, s, d, m)).collect(),
        profil: db.profil_societe(isin).map_err(err)?,
        notes: NotesDto {
            these,
            avantages: avantages.unwrap_or_default().split(',').filter(|a| !a.is_empty()).map(str::to_string).collect(),
        },
        automatique: AutomatiqueDto { statut: "en_cache", message: None, derniere_tentative: None },
    })
}

/// Symbole Yahoo d'une valeur non détenue : cotation de Paris d'abord.
fn symbole_reference(cotations: &[crate::store::LigneReferentiel]) -> Option<String> {
    let rang = |mic: &str| match mic {
        "XPAR" => 0,
        "ALXP" => 1,
        "XMLI" => 2,
        _ => 3,
    };
    cotations
        .iter()
        .filter(|c| c.disparue_le.is_none() && c.symbole_yahoo.is_some())
        .min_by_key(|c| rang(&c.mic))
        .and_then(|c| c.symbole_yahoo.clone())
}

// ---------- Récupération automatique (Yahoo Finance) ----------

const URL_SERIES: &str = "https://query2.finance.yahoo.com/ws/fundamentals-timeseries/v1/finance/timeseries/";
/// Au-delà, les données automatiques sont récupérées de nouveau à l'ouverture de la fiche.
const JOURS_CACHE: i64 = 30;

fn cle_tentative(isin: &str) -> String {
    format!("fondamentaux_yahoo.{isin}")
}

/// Récupère les séries annuelles (10 ans) et les lit. Aucune donnée de l'utilisateur n'est transmise : seul
/// le symbole de la valeur figure dans la demande.
async fn recuperer_series(http: &reqwest::Client, symbole: &str, jour: Date) -> Resultat<Vec<Exercice>> {
    if !crate::cours::symbole_valide(symbole) {
        return Err("symbole invalide".into());
    }
    let fin = (jour.jours_unix() + 1) * 86_400;
    let debut = jour.plus_annees(-10).jours_unix() * 86_400;
    let texte = http
        .get(format!("{URL_SERIES}{symbole}"))
        .query(&[
            ("type", escarcell_core::ratios::SERIES_YAHOO.join(",")),
            ("period1", debut.to_string()),
            ("period2", fin.to_string()),
        ])
        .send()
        .await
        .map_err(|e| format!("Yahoo injoignable : {e}"))?
        .error_for_status()
        .map_err(|e| format!("Yahoo a refusé la demande : {e}"))?
        .text()
        .await
        .map_err(|e| format!("réponse illisible : {e}"))?;
    escarcell_core::ratios::lire_series_yahoo(&texte)
}

/// Faut-il récupérer les données automatiques ? Jamais en arrière-plan : seulement à l'ouverture de la fiche
/// si la dernière tentative a plus de 30 jours, ou sur demande (« Actualiser »).
fn a_recuperer(db: &Store, isin: &str, jour: Date, forcer: bool) -> Resultat<bool> {
    if forcer {
        return Ok(true);
    }
    let derniere = db.parametre(&cle_tentative(isin)).map_err(err)?.and_then(|d| d.parse::<Date>().ok());
    Ok(match derniere {
        None => true,
        Some(d) => jour.jours_unix() - d.jours_unix() > JOURS_CACHE,
    })
}

/// Enregistre le résultat d'une récupération : les exercices automatiques (jamais les saisies manuelles) et
/// la date de la tentative, même en cas d'échec (aucun nouvel essai automatique avant 30 jours).
fn enregistrer_recuperation(
    db: &Store,
    isin: &str,
    jour: Date,
    resultat: &Resultat<Vec<Exercice>>,
) -> Resultat<AutomatiqueDto> {
    db.definir_parametre(&cle_tentative(isin), &jour.to_string()).map_err(err)?;
    Ok(match resultat {
        Ok(l) => {
            for e in l {
                db.enregistrer_exercice(isin, "yahoo", e, &jour.to_string()).map_err(err)?;
            }
            AutomatiqueDto {
                statut: if l.is_empty() { "aucune" } else { "recupere" },
                message: None,
                derniere_tentative: Some(jour.to_string()),
            }
        }
        Err(e) => AutomatiqueDto {
            statut: "indisponible",
            message: Some(e.clone()),
            derniere_tentative: Some(jour.to_string()),
        },
    })
}

/// Profil récupéré automatiquement (secteur traduit, industrie) : enregistré seulement si l'utilisateur n'a
/// pas saisi le sien, qui l'emporte toujours.
fn profil_automatique(
    db: &Store,
    isin: &str,
    secteur: Option<String>,
    industrie: Option<String>,
    jour: Date,
) -> Resultat<()> {
    if secteur.is_none() && industrie.is_none() {
        return Ok(());
    }
    if db.profil_societe(isin).map_err(err)?.is_some_and(|p| p.source == "manuel") {
        return Ok(());
    }
    let p = ProfilSociete {
        secteur,
        industrie,
        pays_siege: None,
        site: None,
        source: "yahoo".into(),
        maj: jour.to_string(),
    };
    db.enregistrer_profil_societe(isin, &p).map_err(err)
}

/// État des données automatiques affiché sur la fiche.
#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
pub struct AutomatiqueDto {
    /// « recupere » (à l'instant), « en_cache », « aucune » (Yahoo n'a rien pour cette valeur),
    /// « indisponible » (échec), « sans_symbole ».
    pub statut: &'static str,
    pub message: Option<String>,
    pub derniere_tentative: Option<String>,
}

/// Fiche d'une valeur, par ISIN. Le cours est demandé à Yahoo Finance s'il le connaît ; sinon le dernier
/// cours enregistré est affiché. Les données fondamentales automatiques sont récupérées si elles ont plus de
/// 30 jours, ou si `actualiser` est demandé.
#[tauri::command]
///
/// `hors_ligne` (0.8.5) : aucune demande réseau, pour afficher la fiche tout de suite avec les données enregistrées.
pub async fn fiche_valeur(
    etat: State<'_, Etat>,
    isin: String,
    actualiser: Option<bool>,
    hors_ligne: Option<bool>,
) -> Resultat<FicheDto> {
    let jour = aujourd_hui();
    let (symbole, recuperer) = {
        let db = etat.db();
        let cot = db.referentiel_isin(&isin).map_err(err)?;
        let detenue = db
            .toutes_positions()
            .map_err(err)?
            .into_iter()
            .find(|p| p.isin.as_deref() == Some(isin.as_str()) && p.quantite_micro > 0)
            .map(|p| p.symbole);
        (detenue.or_else(|| symbole_reference(&cot)), a_recuperer(&db, &isin, jour, actualiser == Some(true))?)
    };
    // Mode démo : aucun appel réseau ; le cours enregistré et les données déjà présentes sont affichés.
    let http = if hors_ligne == Some(true) { None } else { etat.reseau().ok() };
    let direct = match (&symbole, http) {
        (Some(s), Some(http)) => crate::cours::coter(http, s).await.ok().map(|c| CoursDto {
            cours_micro: c.cours_micro,
            devise: c.devise,
            horodatage: c.horodatage,
            source: c.source.to_string(),
            cloture_precedente_micro: c.cloture_precedente_micro,
        }),
        _ => None,
    };
    let (series, profil_yahoo) = match (&symbole, recuperer, http) {
        (Some(s), true, Some(http)) => {
            (Some(recuperer_series(http, s, jour).await), crate::cours::secteur_industrie(http, s).await.ok().flatten())
        }
        _ => (None, None),
    };
    let db = etat.db();
    // Cours enregistré : la liste de suivi l'utilise ensuite sans appel réseau.
    if let (Some(s), Some(c)) = (&symbole, &direct) {
        if c.devise == "EUR" {
            db.enregistrer_cotation_complete(s, c.cours_micro, c.cloture_precedente_micro, c.horodatage, &c.source)
                .map_err(err)?;
        }
    }
    if let Some((secteur, industrie)) = profil_yahoo {
        profil_automatique(&db, &isin, secteur, industrie, jour)?;
    }
    let automatique = match (&symbole, series) {
        (None, _) => AutomatiqueDto { statut: "sans_symbole", message: None, derniere_tentative: None },
        (Some(_), Some(r)) => enregistrer_recuperation(&db, &isin, jour, &r)?,
        (Some(_), None) => AutomatiqueDto {
            statut: "en_cache",
            message: None,
            derniere_tentative: db.parametre(&cle_tentative(&isin)).map_err(err)?,
        },
    };
    let mut f = construire(&db, &isin, direct)?;
    f.automatique = automatique;
    Ok(f)
}

/// Saisie d'un exercice : montants en unités de la devise, nombre d'actions en unités, DPA en millionièmes.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
pub struct SaisieExercice {
    pub annee: i32,
    pub devise: String,
    pub chiffre_affaires: Option<i64>,
    pub ebitda: Option<i64>,
    pub resultat_operationnel: Option<i64>,
    pub resultat_net: Option<i64>,
    pub dette_brute: Option<i64>,
    pub tresorerie: Option<i64>,
    pub capitaux_propres: Option<i64>,
    pub actions: Option<i64>,
    pub dpa_micro: Option<i64>,
}

impl From<&Exercice> for SaisieExercice {
    fn from(e: &Exercice) -> Self {
        SaisieExercice {
            annee: e.annee,
            devise: e.devise.clone(),
            chiffre_affaires: e.chiffre_affaires,
            ebitda: e.ebitda,
            resultat_operationnel: e.resultat_operationnel,
            resultat_net: e.resultat_net,
            dette_brute: e.dette_brute,
            tresorerie: e.tresorerie,
            capitaux_propres: e.capitaux_propres,
            actions: e.actions,
            dpa_micro: e.dpa.map(|d| d.micro()),
        }
    }
}

fn valider(s: &SaisieExercice, jour: Date) -> Resultat<Exercice> {
    if !(1990..=jour.year()).contains(&s.annee) {
        return Err(format!("Exercice entre 1990 et {} attendu.", jour.year()));
    }
    let devise = s.devise.trim().to_ascii_uppercase();
    if devise.len() != 3 || !devise.chars().all(|c| c.is_ascii_uppercase()) {
        return Err("Devise de publication : code à trois lettres attendu (EUR, USD…).".into());
    }
    let positifs = [
        ("chiffre d'affaires", s.chiffre_affaires),
        ("dette brute", s.dette_brute),
        ("trésorerie", s.tresorerie),
        ("nombre d'actions", s.actions),
        ("dividende par action", s.dpa_micro),
    ];
    if let Some((nom, _)) = positifs.iter().find(|(_, v)| v.is_some_and(|v| v < 0)) {
        return Err(format!("Le champ « {nom} » ne peut pas être négatif."));
    }
    let tous = [
        s.chiffre_affaires,
        s.ebitda,
        s.resultat_operationnel,
        s.resultat_net,
        s.dette_brute,
        s.tresorerie,
        s.capitaux_propres,
        s.actions,
        s.dpa_micro,
    ];
    if tous.iter().all(Option::is_none) {
        return Err("Renseignez au moins un chiffre.".into());
    }
    Ok(Exercice {
        annee: s.annee,
        devise,
        chiffre_affaires: s.chiffre_affaires,
        ebitda: s.ebitda,
        resultat_operationnel: s.resultat_operationnel,
        resultat_net: s.resultat_net,
        dette_brute: s.dette_brute,
        tresorerie: s.tresorerie,
        capitaux_propres: s.capitaux_propres,
        actions: s.actions,
        dpa: s.dpa_micro.map(Price::from_micro),
    })
}

fn verifier_isin(isin: &str) -> Resultat<()> {
    if escarcell_core::identifiants::isin_valide(isin) {
        Ok(())
    } else {
        Err("ISIN invalide.".into())
    }
}

/// Enregistre ou remplace la saisie manuelle d'un exercice (elle l'emporte sur les données automatiques).
#[tauri::command]
pub fn enregistrer_exercice(etat: State<'_, Etat>, isin: String, saisie: SaisieExercice) -> Resultat<()> {
    verifier_isin(&isin)?;
    let jour = aujourd_hui();
    let e = valider(&saisie, jour)?;
    etat.db().enregistrer_exercice(&isin, "manuel", &e, &jour.to_string()).map_err(err)
}

/// Supprime la saisie manuelle d'un exercice (les données automatiques éventuelles restent).
#[tauri::command]
pub fn supprimer_exercice(etat: State<'_, Etat>, isin: String, annee: i32) -> Resultat<()> {
    etat.db().supprimer_exercice(&isin, annee, "manuel").map_err(err)?;
    Ok(())
}

fn notes(db: &Store, isin: &str, these: Option<String>, avantages: Vec<String>, jour: Date) -> Resultat<()> {
    verifier_isin(isin)?;
    if let Some(a) = avantages.iter().find(|a| !AVANTAGES.contains(&a.as_str())) {
        return Err(format!("Avantage inconnu : {a}."));
    }
    let these = these.map(|t| t.trim().chars().take(20_000).collect::<String>()).filter(|t| !t.is_empty());
    db.enregistrer_notes_recherche(isin, these.as_deref(), &avantages.join(","), &jour.to_string()).map_err(err)
}

#[tauri::command]
pub fn enregistrer_notes(
    etat: State<'_, Etat>,
    isin: String,
    these: Option<String>,
    avantages: Vec<String>,
) -> Resultat<()> {
    notes(&etat.db(), &isin, these, avantages, aujourd_hui())
}

fn profil(db: &Store, isin: &str, mut p: ProfilSociete, jour: Date) -> Resultat<()> {
    verifier_isin(isin)?;
    let nettoyer =
        |v: Option<String>| v.map(|s| s.trim().chars().take(200).collect::<String>()).filter(|s| !s.is_empty());
    p.secteur = nettoyer(p.secteur);
    p.industrie = nettoyer(p.industrie);
    p.pays_siege = nettoyer(p.pays_siege);
    p.site = nettoyer(p.site);
    if p.site.as_deref().is_some_and(|s| !(s.starts_with("https://") || s.starts_with("http://"))) {
        return Err("Site web : adresse commençant par https:// attendue.".into());
    }
    p.source = "manuel".into();
    p.maj = jour.to_string();
    db.enregistrer_profil_societe(isin, &p).map_err(err)
}

/// Profil de la société saisi à la main.
#[tauri::command]
pub fn enregistrer_profil_societe(etat: State<'_, Etat>, isin: String, profil_saisi: ProfilSociete) -> Resultat<()> {
    profil(&etat.db(), &isin, profil_saisi, aujourd_hui())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISIN: &str = "FR0004050250";

    fn jour() -> Date {
        "2026-12-01".parse().unwrap()
    }

    fn base() -> Store {
        let mut db = Store::en_memoire().unwrap();
        db.remplacer_referentiel(
            &[crate::store::LigneReferentiel {
                isin: ISIN.into(),
                mic: "XPAR".into(),
                mnemonique: "NRO".into(),
                symbole_yahoo: Some("NRO.PA".into()),
                nom: "NEURONES".into(),
                marche: "Euronext Paris".into(),
                devise: "EUR".into(),
                statut_pea: "probable".into(),
                statut_pme: "inconnu".into(),
                forcage_pea: None,
                forcage_pme: None,
                disparue_le: None,
            }],
            "2026-12-01",
        )
        .unwrap();
        db
    }

    fn saisie(annee: i32) -> SaisieExercice {
        SaisieExercice {
            annee,
            devise: "eur".into(),
            chiffre_affaires: Some(800_000_000),
            ebitda: None,
            resultat_operationnel: Some(80_000_000),
            resultat_net: Some(48_000_000),
            dette_brute: Some(0),
            tresorerie: Some(300_000_000),
            capitaux_propres: Some(400_000_000),
            actions: Some(24_000_000),
            dpa_micro: Some(1_000_000),
        }
    }

    #[test]
    fn fiche_avec_saisie_et_ratios() {
        let db = base();
        db.enregistrer_exercice(ISIN, "manuel", &valider(&saisie(2025), jour()).unwrap(), "2026-12-01").unwrap();
        let cours = CoursDto {
            cours_micro: 40_000_000,
            devise: "EUR".into(),
            horodatage: 0,
            source: "test".into(),
            cloture_precedente_micro: None,
        };
        let f = construire(&db, ISIN, Some(cours)).unwrap();
        assert_eq!((f.nom.as_str(), f.symbole.as_deref()), ("NEURONES", Some("NRO.PA")));
        assert_eq!(f.exercices.len(), 1);
        let e = &f.exercices[0];
        assert_eq!((e.source, e.devise.as_str()), ("manuel", "EUR"));
        assert_eq!(e.bpa.valeur, Some(2_000_000)); // 48 M€ / 24 M actions
        assert_eq!(f.per.valeur, Some(20_000_000)); // 40 / 2
        assert_eq!(f.rendement.valeur, Some(25_000)); // 1 / 40
        assert_eq!(e.dette_nette, Some(-300_000_000)); // trésorerie nette
        assert_eq!(e.dette_nette_sur_ebitda.statut, "indisponible"); // EBITDA non saisi
        assert!(f.positions.is_empty());
    }

    #[test]
    fn saisie_manuelle_l_emporte_sur_l_automatique() {
        let db = base();
        let mut auto = valider(&saisie(2025), jour()).unwrap();
        auto.resultat_net = Some(1);
        auto.ebitda = Some(120_000_000);
        db.enregistrer_exercice(ISIN, "yahoo", &auto, "2026-11-01").unwrap();
        let manuel = SaisieExercice { ebitda: None, ..saisie(2025) };
        db.enregistrer_exercice(ISIN, "manuel", &valider(&manuel, jour()).unwrap(), "2026-12-01").unwrap();
        // Une nouvelle récupération automatique ne touche pas la saisie.
        db.enregistrer_exercice(ISIN, "yahoo", &auto, "2026-12-01").unwrap();
        let f = construire(&db, ISIN, None).unwrap();
        let e = &f.exercices[0];
        assert_eq!(e.source, "mixte");
        assert_eq!(e.resultat_net, Some(48_000_000)); // saisi
        assert_eq!(e.ebitda, Some(120_000_000)); // complété par l'automatique
        assert_eq!(e.recupere_le.as_deref(), Some("2026-12-01"));
        assert_eq!(f.per.statut, "indisponible"); // cours inconnu
                                                  // Suppression de la saisie : les données automatiques restent.
        db.supprimer_exercice(ISIN, 2025, "manuel").unwrap();
        assert_eq!(construire(&db, ISIN, None).unwrap().exercices[0].source, "yahoo");
    }

    #[test]
    fn controles_des_saisies() {
        assert!(valider(&SaisieExercice { annee: 1980, ..saisie(2025) }, jour()).is_err());
        assert!(valider(&SaisieExercice { annee: 2027, ..saisie(2025) }, jour()).is_err());
        assert!(valider(&SaisieExercice { devise: "EURO".into(), ..saisie(2025) }, jour()).is_err());
        assert!(valider(&SaisieExercice { actions: Some(-1), ..saisie(2025) }, jour())
            .unwrap_err()
            .contains("actions"));
        let vide = SaisieExercice {
            chiffre_affaires: None,
            resultat_operationnel: None,
            resultat_net: None,
            dette_brute: None,
            tresorerie: None,
            capitaux_propres: None,
            actions: None,
            dpa_micro: None,
            ..saisie(2025)
        };
        assert!(valider(&vide, jour()).is_err());
        // Résultat net négatif accepté (perte).
        assert!(valider(&SaisieExercice { resultat_net: Some(-5), ..saisie(2025) }, jour()).is_ok());
    }

    #[test]
    fn recuperation_automatique_en_cache_30_jours() {
        let db = base();
        let j = |s: &str| s.parse::<Date>().unwrap();
        assert!(a_recuperer(&db, ISIN, j("2026-12-01"), false).unwrap());
        let auto = vec![valider(&saisie(2025), jour()).unwrap()];
        let r = enregistrer_recuperation(&db, ISIN, j("2026-12-01"), &Ok(auto)).unwrap();
        assert_eq!(r.statut, "recupere");
        assert_eq!(construire(&db, ISIN, None).unwrap().exercices[0].source, "yahoo");
        // Moins de 30 jours : pas d'appel réseau ; au-delà, ou sur demande : récupération.
        assert!(!a_recuperer(&db, ISIN, j("2026-12-31"), false).unwrap());
        assert!(a_recuperer(&db, ISIN, j("2026-12-31"), true).unwrap());
        assert!(a_recuperer(&db, ISIN, j("2027-01-01"), false).unwrap());
        // Échec : données en cache conservées, tentative notée (aucun nouvel essai automatique).
        let r = enregistrer_recuperation(&db, ISIN, j("2027-01-01"), &Err("refus".into())).unwrap();
        assert_eq!((r.statut, r.message.as_deref()), ("indisponible", Some("refus")));
        assert_eq!(construire(&db, ISIN, None).unwrap().exercices.len(), 1);
        assert!(!a_recuperer(&db, ISIN, j("2027-01-02"), false).unwrap());
    }

    #[test]
    fn profil_automatique_sans_ecraser_la_saisie() {
        let db = base();
        let j = jour();
        profil_automatique(&db, ISIN, Some("Technologie".into()), Some("Information Technology Services".into()), j)
            .unwrap();
        let p = db.profil_societe(ISIN).unwrap().unwrap();
        assert_eq!((p.secteur.as_deref(), p.source.as_str()), (Some("Technologie"), "yahoo"));
        // Saisie manuelle : une récupération ne la remplace pas.
        profil(&db, ISIN, ProfilSociete { secteur: Some("Services".into()), ..Default::default() }, j).unwrap();
        profil_automatique(&db, ISIN, Some("Technologie".into()), None, j).unwrap();
        assert_eq!(db.profil_societe(ISIN).unwrap().unwrap().secteur.as_deref(), Some("Services"));
    }

    #[test]
    fn notes_et_profil() {
        let db = base();
        notes(&db, ISIN, Some("  Thèse  ".into()), vec!["marque".into(), "brevets".into()], jour()).unwrap();
        assert!(notes(&db, ISIN, None, vec!["magie".into()], jour()).is_err());
        let p = ProfilSociete {
            secteur: Some("Technologie".into()),
            site: Some("https://www.exemple.fr".into()),
            ..Default::default()
        };
        profil(&db, ISIN, p, jour()).unwrap();
        let mauvais = ProfilSociete { site: Some("javascript:alert(1)".into()), ..Default::default() };
        assert!(profil(&db, ISIN, mauvais, jour()).is_err());
        let f = construire(&db, ISIN, None).unwrap();
        assert_eq!(
            f.notes,
            NotesDto { these: Some("Thèse".into()), avantages: vec!["marque".into(), "brevets".into()] }
        );
        let pr = f.profil.unwrap();
        assert_eq!((pr.secteur.as_deref(), pr.source.as_str()), (Some("Technologie"), "manuel"));
        assert!(construire(&db, "FR0000120271", None).is_err());
    }
}
