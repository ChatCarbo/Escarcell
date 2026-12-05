//! Inflation et repères de marché (0.7.5), calculés par `escarcell-core::reperes`.
//!
//! - Indice des prix : service des séries chronologiques de l'Insee, accès direct sans compte (bdm.insee.fr). Seul
//!   l'identifiant de la série est envoyé.
//! - Repères : historiques journaliers de Yahoo Finance, comme les cours. Seul le symbole est envoyé.
//!
//! Téléchargés à la demande, au plus une fois par jour et par source, puis gardés hors ligne. Un repère est montré
//! sur son propre graphique, en base 100 : jamais superposé au patrimoine, qui contient les versements.

use escarcell_core::reperes::{self as rp, REPERES};
use escarcell_core::Date;
use serde::Serialize;
use tauri::State;

use crate::commands::aujourd_hui;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

const URL_INSEE: &str = "https://bdm.insee.fr/series/sdmx/data/SERIES_BDM";
/// Choix des repères affichés : préférence d'affichage (ne déclenche pas de sauvegarde automatique).
const CHOIX: &str = "affichage.reperes";
const CHOIX_DEFAUT: &str = "cac40";
fn cle_maj(source: &str) -> String {
    format!("reperes.maj.{source}")
}
fn cle_symbole(code: &str) -> String {
    format!("reperes.symbole.{code}")
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct RepereDto {
    pub code: String,
    /// Nom de la cotation utilisée (ou de la première proposée, sans données).
    pub nom: String,
    pub mention: String,
    pub symbole: Option<String>,
    pub choisi: bool,
    /// Série en base 100 (millionièmes : 100 = 100 000 000) sur la période.
    pub points: Vec<(String, i64)>,
    pub evolution_micro: Option<i64>,
    /// Date de la dernière récupération.
    pub maj: Option<String>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ReperesDto {
    /// Début de la période demandée.
    pub debut: String,
    pub reperes: Vec<RepereDto>,
    /// Indice des prix en base 100 aux fins de mois de la période (mois publiés seulement).
    pub inflation: Vec<(String, i64)>,
    pub inflation_micro: Option<i64>,
    pub ipc_dernier_mois: Option<String>,
    pub ipc_maj: Option<String>,
    pub demo: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ActualisationReperesDto {
    pub reperes: ReperesDto,
    pub erreurs: Vec<String>,
    /// Sources déjà à jour aujourd'hui (rien n'a été demandé pour elles).
    pub a_jour: usize,
}

fn choix(db: &Store) -> Resultat<Vec<String>> {
    let v = db.parametre(CHOIX).map_err(err)?.unwrap_or_else(|| CHOIX_DEFAUT.into());
    Ok(v.split(',').filter(|c| rp::repere(c).is_some()).map(String::from).collect())
}

/// Début de la période : celui de la courbe d'évolution (1, 3, 5 ans), sinon son premier point, sinon 10 ans.
fn debut(db: &Store, periode: Option<&str>, jour: Date) -> Resultat<Date> {
    if let Some(d) = crate::patrimoine::debut_periode(periode, jour) {
        return Ok(d);
    }
    let e = crate::patrimoine::calculer(db, jour, None)?;
    Ok(e.dates.first().and_then(|d| d.parse().ok()).unwrap_or_else(|| jour.plus_annees(-10)))
}

pub fn calculer(db: &Store, periode: Option<&str>, jour: Date) -> Resultat<ReperesDto> {
    let debut = debut(db, periode, jour)?;
    let choisis = choix(db)?;
    let mut reperes = Vec::new();
    for r in &REPERES {
        let symbole = db.parametre(&cle_symbole(r.code)).map_err(err)?;
        let cot = symbole.as_deref().and_then(|s| rp::cotation(r.code, s)).unwrap_or(&r.cotations[0]);
        let points: Vec<(Date, i64)> =
            db.repere(r.code).map_err(err)?.into_iter().filter_map(|(d, v)| Some((d.parse().ok()?, v))).collect();
        let base = rp::base_100(&points, debut);
        reperes.push(RepereDto {
            code: r.code.into(),
            nom: cot.nom.into(),
            mention: cot.mention.into(),
            symbole: symbole.filter(|_| !points.is_empty()),
            choisi: choisis.iter().any(|c| c == r.code),
            evolution_micro: rp::evolution(&base).map(|t| t.micro()),
            points: base.into_iter().map(|(d, v)| (d.to_string(), v)).collect(),
            maj: db.parametre(&cle_maj(r.code)).map_err(err)?,
        });
    }
    let ipc = db.ipc().map_err(err)?;
    let mois = escarcell_core::patrimoine::fins_de_mois(debut, jour);
    let inflation = rp::ipc_base_100(&ipc, &mois);
    Ok(ReperesDto {
        debut: debut.to_string(),
        reperes,
        inflation_micro: rp::evolution(&inflation).map(|t| t.micro()).filter(|_| inflation.len() > 1),
        inflation: inflation.into_iter().map(|(d, v)| (d.to_string(), v)).collect(),
        ipc_dernier_mois: ipc.last().map(|(m, _)| m.clone()),
        ipc_maj: db.parametre(&cle_maj("ipc")).map_err(err)?,
        demo: db.est_demo(),
    })
}

#[tauri::command]
pub fn reperes(etat: State<'_, Etat>, periode: Option<String>) -> Resultat<ReperesDto> {
    calculer(&etat.db(), periode.as_deref(), aujourd_hui())
}

#[tauri::command]
pub fn choisir_reperes(etat: State<'_, Etat>, codes: Vec<String>, periode: Option<String>) -> Resultat<ReperesDto> {
    let codes: Vec<String> = codes.into_iter().filter(|c| rp::repere(c).is_some()).collect();
    etat.db().definir_parametre(CHOIX, &codes.join(",")).map_err(err)?;
    calculer(&etat.db(), periode.as_deref(), aujourd_hui())
}

async fn telecharger_ipc(http: &reqwest::Client) -> Resultat<Vec<(String, i64)>> {
    let texte = http
        .get(format!("{URL_INSEE}/{}", rp::SERIE_IPC))
        .query(&[("startPeriod", "1996-01")])
        .send()
        .await
        .map_err(|e| format!("Insee injoignable ({e})"))?
        .error_for_status()
        .map_err(|e| format!("Insee : demande refusée ({e})"))?
        .text()
        .await
        .map_err(|e| format!("Insee : réponse illisible ({e})"))?;
    rp::lire_sdmx(&texte)
}

/// Historique d'un repère : la première cotation qui répond, avec son symbole.
async fn telecharger_repere(http: &reqwest::Client, r: &rp::Repere) -> Resultat<(&'static str, Vec<(String, i64)>)> {
    let mut derniere = String::new();
    for c in r.cotations {
        match crate::cours::historique(http, c.symbole, "10y").await {
            Ok(b) if !b.is_empty() => {
                let points = b
                    .iter()
                    .map(|x| {
                        (
                            Date::depuis_jours_unix(x.t.div_euclid(86_400)).to_string(),
                            (x.cloture * 1_000_000.0).round() as i64,
                        )
                    })
                    .filter(|(_, v)| *v > 0)
                    .collect::<Vec<_>>();
                return Ok((c.symbole, points));
            }
            Ok(_) => derniere = format!("{} : pas d'historique", c.nom),
            Err(e) => derniere = e,
        }
    }
    Err(derniere)
}

/// Télécharge l'indice des prix et les repères qui ne l'ont pas encore été aujourd'hui. Une source en échec garde ses
/// données précédentes ; les autres sont mises à jour.
#[tauri::command]
pub async fn actualiser_reperes(etat: State<'_, Etat>, periode: Option<String>) -> Resultat<ActualisationReperesDto> {
    let http = etat.reseau()?;
    let jour = aujourd_hui().to_string();
    let a_jour = |source: &str| -> Resultat<bool> {
        Ok(etat.db().parametre(&cle_maj(source)).map_err(err)?.as_deref() == Some(jour.as_str()))
    };
    let (mut erreurs, mut deja) = (Vec::new(), 0);

    if a_jour("ipc")? {
        deja += 1;
    } else {
        match telecharger_ipc(http).await {
            Ok(v) => {
                let mut db = etat.db();
                db.remplacer_ipc(&v).map_err(err)?;
                db.definir_parametre(&cle_maj("ipc"), &jour).map_err(err)?;
            }
            Err(e) => erreurs.push(format!("Indice des prix : {e}")),
        }
    }
    for r in &REPERES {
        if a_jour(r.code)? {
            deja += 1;
            continue;
        }
        match telecharger_repere(http, r).await {
            Ok((symbole, points)) => {
                let mut db = etat.db();
                db.remplacer_repere(r.code, &points).map_err(err)?;
                db.definir_parametre(&cle_symbole(r.code), symbole).map_err(err)?;
                db.definir_parametre(&cle_maj(r.code), &jour).map_err(err)?;
            }
            Err(e) => erreurs.push(e),
        }
    }
    let reperes = calculer(&etat.db(), periode.as_deref(), aujourd_hui())?;
    Ok(ActualisationReperesDto { reperes, erreurs, a_jour: deja })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reperes_en_base_100_et_inflation() {
        let mut db = Store::en_memoire().unwrap();
        let jour = Date::new(2026, 12, 4).unwrap();
        // Sans données : tous les repères sont listés, vides ; le CAC 40 est choisi par défaut.
        let r = calculer(&db, Some("1a"), jour).unwrap();
        assert_eq!(r.reperes.len(), 5);
        assert_eq!(r.debut, "2025-12-01");
        assert!(r.reperes.iter().all(|x| x.points.is_empty() && x.evolution_micro.is_none() && x.symbole.is_none()));
        assert_eq!(r.reperes.iter().filter(|x| x.choisi).map(|x| x.code.as_str()).collect::<Vec<_>>(), ["cac40"]);
        assert_eq!(r.reperes[0].nom, "CAC 40 GR");

        // CAC 40 sans dividendes (repli) : nom et mention suivent la cotation utilisée.
        db.remplacer_repere(
            "cac40",
            &[
                ("2025-11-28".into(), 7_000_000_000),
                ("2025-12-01".into(), 8_000_000_000),
                ("2026-12-04".into(), 9_000_000_000),
            ],
        )
        .unwrap();
        db.definir_parametre(&cle_symbole("cac40"), "^FCHI").unwrap();
        db.remplacer_ipc(&[
            ("2025-12".into(), 120_000_000),
            ("2026-06".into(), 121_200_000),
            ("2026-10".into(), 123_000_000),
        ])
        .unwrap();
        let r = calculer(&db, Some("1a"), jour).unwrap();
        let cac = &r.reperes[0];
        assert_eq!((cac.nom.as_str(), cac.symbole.as_deref()), ("CAC 40", Some("^FCHI")));
        assert!(cac.mention.contains("hors dividendes"));
        assert_eq!(cac.points, vec![("2025-12-01".into(), 100_000_000), ("2026-12-04".into(), 112_500_000)]);
        assert_eq!(cac.evolution_micro, Some(125_000));
        // Indice des prix aux fins de mois publiées : décembre 2025, juin et octobre 2026.
        assert_eq!(r.inflation.len(), 3);
        assert_eq!(r.inflation_micro, Some(25_000)); // 123 / 120 − 1
        assert_eq!(r.ipc_dernier_mois.as_deref(), Some("2026-10"));

        // Choix mémorisé ; un code inconnu est ignoré.
        db.definir_parametre(CHOIX, "sp500,inconnu,msciworld").unwrap();
        let r = calculer(&db, Some("1a"), jour).unwrap();
        let choisis: Vec<_> = r.reperes.iter().filter(|x| x.choisi).map(|x| x.code.as_str()).collect();
        assert_eq!(choisis, ["msciworld", "sp500"]);
    }

    #[test]
    fn euros_constants_dans_l_evolution() {
        let mut db = Store::en_memoire().unwrap();
        let jour = Date::new(2026, 12, 4).unwrap();
        db.enregistrer_valorisation("2026-09-30", "PEA", 1_000_000, "saisie").unwrap();
        db.enregistrer_valorisation("2026-10-31", "PEA", 1_010_000, "saisie").unwrap();
        db.enregistrer_valorisation("2026-11-30", "PEA", 1_020_000, "saisie").unwrap();
        // Sans indice des prix : pas d'euros constants.
        let e = crate::patrimoine::calculer(&db, jour, Some("1a")).unwrap();
        assert!(e.total_constant.iter().all(Option::is_none));
        assert_eq!(e.inflation, None);
        db.remplacer_ipc(&[("2026-09".into(), 122_000_000), ("2026-10".into(), 122_610_000)]).unwrap();
        let e = crate::patrimoine::calculer(&db, jour, Some("1a")).unwrap();
        let i = |d: &str| e.dates.iter().position(|x| x == d).unwrap();
        // Septembre aux prix d'octobre : 10 000 × 122,61 / 122 = 10 050,00 € ; octobre inchangé ; novembre et
        // décembre sans indice publié : vides.
        assert_eq!(e.total_constant[i("2026-09-30")], Some(1_005_000));
        assert_eq!(e.total_constant[i("2026-10-31")], Some(1_010_000));
        assert_eq!(e.total_constant[i("2026-11-30")], None);
        let inf = e.inflation.unwrap();
        assert_eq!((inf.debut.as_str(), inf.reference.as_str(), inf.hausse_micro), ("2026-09", "2026-10", 5_000));
    }
}
