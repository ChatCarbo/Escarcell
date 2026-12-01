//! Tracés sur les graphiques (0.6, lot 2) : enregistrement, géométrie dans l'unité de temps affichée,
//! aimantation. Toute la géométrie est calculée par `escarcell-core::traces` ; l'interface ne fait que
//! dessiner.

use escarcell_core::json::{lire, Valeur};
use escarcell_core::traces::{
    aimanter as aimant, ecrire_points, geometrie, lire_points, valider, Geometrie, Outil, Point,
};
use escarcell_core::Price;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::aujourd_hui;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

const COULEUR_DEFAUT: &str = "#2563eb";

fn verifier_cle(cle: &str) -> Resultat<()> {
    if cle.is_empty() || cle.len() > 20 || !cle.chars().all(|c| c.is_ascii_alphanumeric() || ".-^=_".contains(c)) {
        return Err("Titre invalide.".into());
    }
    Ok(())
}

fn verifier_style(couleur: &str, epaisseur: i64) -> Resultat<String> {
    let ok = couleur.len() == 7 && couleur.starts_with('#') && couleur[1..].chars().all(|c| c.is_ascii_hexdigit());
    if !ok {
        return Err("Couleur : code #rrvvbb attendu.".into());
    }
    if !(1..=6).contains(&epaisseur) {
        return Err("Épaisseur : de 1 à 6.".into());
    }
    Ok(format!("{{\"color\":\"{}\",\"width\":{epaisseur}}}", couleur.to_ascii_lowercase()))
}

fn lire_style(s: &str) -> (String, i64) {
    let v = lire(s).ok();
    let couleur =
        v.as_ref().and_then(|v| v.champ("color")).and_then(Valeur::texte).unwrap_or(COULEUR_DEFAUT).to_string();
    let epaisseur = v.as_ref().and_then(|v| v.champ("width")).and_then(Valeur::entier).unwrap_or(2);
    (couleur, epaisseur)
}

/// Géométrie à dessiner (index de bougie, prix en millionièmes).
#[derive(Serialize, Debug, PartialEq, Eq, Default)]
pub struct GeometrieDto {
    /// « horizontale », « droite » ou « zone ».
    pub genre: &'static str,
    pub prix: Option<i64>,
    pub i1: Option<i64>,
    pub p1: Option<i64>,
    pub i2: Option<i64>,
    pub p2: Option<i64>,
    pub prix_debut: Option<i64>,
    pub prix_fin: Option<i64>,
    pub fin: Option<i64>,
    pub haut: Option<i64>,
    pub bas: Option<i64>,
    /// (ratio en millionièmes, prix) pour Fibonacci.
    pub niveaux: Vec<(i64, i64)>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct TraceDto {
    pub id: i64,
    pub outil: String,
    pub couleur: String,
    pub epaisseur: i64,
    pub geometrie: GeometrieDto,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct TracesDto {
    pub traces: Vec<TraceDto>,
    /// Droites dont les deux points tombent sur la même bougie dans cette unité de temps (non dessinées,
    /// intactes en base).
    pub trop_courtes: usize,
}

fn dto(g: Geometrie) -> Option<GeometrieDto> {
    Some(match g {
        Geometrie::Horizontale { prix } => {
            GeometrieDto { genre: "horizontale", prix: Some(prix.micro()), ..Default::default() }
        }
        Geometrie::Droite { i1, p1, i2, p2, prix_debut, prix_fin, fin } => GeometrieDto {
            genre: "droite",
            i1: Some(i1),
            p1: Some(p1.micro()),
            i2: Some(i2),
            p2: Some(p2.micro()),
            prix_debut: Some(prix_debut.micro()),
            prix_fin: Some(prix_fin.micro()),
            fin: Some(fin),
            ..Default::default()
        },
        Geometrie::Zone { i1, i2, haut, bas, niveaux } => GeometrieDto {
            genre: "zone",
            i1: Some(i1),
            i2: Some(i2),
            haut: Some(haut.micro()),
            bas: Some(bas.micro()),
            niveaux: niveaux.into_iter().map(|(r, p)| (r, p.micro())).collect(),
            ..Default::default()
        },
        Geometrie::TropCourte => return None,
    })
}

fn charger(db: &Store, cle: &str, ts_bougies: &[i64]) -> Resultat<TracesDto> {
    let mut res = TracesDto { traces: Vec::new(), trop_courtes: 0 };
    for t in db.traces(cle).map_err(err)?.into_iter().filter(|t| t.visible) {
        let (Some(outil), Ok(points)) = (Outil::depuis_code(&t.outil), lire_points(&t.points)) else { continue };
        let Some(g) = geometrie(outil, &points, ts_bougies) else { continue };
        let (couleur, epaisseur) = lire_style(&t.style);
        match dto(g) {
            Some(geometrie) => res.traces.push(TraceDto { id: t.id, outil: t.outil, couleur, epaisseur, geometrie }),
            None => res.trop_courtes += 1,
        }
    }
    Ok(res)
}

/// Tracés d'un titre, calculés pour la série de bougies affichée (horodatages triés).
#[tauri::command]
pub fn traces_graphique(etat: State<'_, Etat>, cle: String, ts_bougies: Vec<i64>) -> Resultat<TracesDto> {
    verifier_cle(&cle)?;
    charger(&etat.db(), &cle, &ts_bougies)
}

#[derive(Deserialize, Debug, Clone, Copy)]
pub struct PointSaisi {
    pub ts: i64,
    pub prix_micro: i64,
}

#[allow(clippy::too_many_arguments)]
fn ajouter(
    db: &Store,
    cle: &str,
    outil: &str,
    unite: &str,
    points: &[PointSaisi],
    ts_bougies: &[i64],
    couleur: &str,
    epaisseur: i64,
) -> Resultat<i64> {
    verifier_cle(cle)?;
    let o = Outil::depuis_code(outil).ok_or("Outil inconnu.")?;
    if !["daily", "weekly", "monthly"].contains(&unite) {
        return Err("Unité de temps inconnue.".into());
    }
    let pts: Vec<Point> = points.iter().map(|p| Point { ts: p.ts, prix: Price::from_micro(p.prix_micro) }).collect();
    valider(o, &pts, ts_bougies)?;
    let style = verifier_style(couleur, epaisseur)?;
    db.ajouter_trace(cle, outil, unite, &ecrire_points(&pts), &style, &aujourd_hui().to_string()).map_err(err)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn ajouter_trace(
    etat: State<'_, Etat>,
    cle: String,
    outil: String,
    unite: String,
    points: Vec<PointSaisi>,
    ts_bougies: Vec<i64>,
    couleur: Option<String>,
    epaisseur: Option<i64>,
) -> Resultat<i64> {
    ajouter(
        &etat.db(),
        &cle,
        &outil,
        &unite,
        &points,
        &ts_bougies,
        couleur.as_deref().unwrap_or(COULEUR_DEFAUT),
        epaisseur.unwrap_or(2),
    )
}

#[tauri::command]
pub fn modifier_style_trace(etat: State<'_, Etat>, id: i64, couleur: String, epaisseur: i64) -> Resultat<()> {
    let style = verifier_style(&couleur, epaisseur)?;
    etat.db().modifier_style_trace(id, &style, &aujourd_hui().to_string()).map_err(err)?;
    Ok(())
}

#[tauri::command]
pub fn supprimer_trace(etat: State<'_, Etat>, id: i64) -> Resultat<()> {
    etat.db().supprimer_trace(id).map_err(err)?;
    Ok(())
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct AimantDto {
    pub prix_micro: i64,
    /// O, H, L ou C.
    pub champ: &'static str,
}

/// Aimantation OHLC : valeur de la bougie la plus proche du curseur (priorité H, L, C, O à égalité).
#[tauri::command]
pub fn aimanter(ouverture: Option<i64>, haut: Option<i64>, bas: Option<i64>, cloture: i64, curseur: i64) -> AimantDto {
    let (p, c) = aimant(
        ouverture.map(Price::from_micro),
        haut.map(Price::from_micro),
        bas.map(Price::from_micro),
        Price::from_micro(cloture),
        Price::from_micro(curseur),
    );
    AimantDto { prix_micro: p.micro(), champ: c.code() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOUR: i64 = 86_400;

    fn ts() -> Vec<i64> {
        (0..10).map(|k| 1_767_571_200 + k * JOUR).collect()
    }

    #[test]
    fn ajout_relecture_et_suppression() {
        let db = Store::en_memoire().unwrap();
        let t = ts();
        let droite = [PointSaisi { ts: t[1], prix_micro: 10_000_000 }, PointSaisi { ts: t[3], prix_micro: 12_000_000 }];
        let id = ajouter(&db, "FR0004050250", "trendline", "daily", &droite, &t, "#DC2626", 3).unwrap();
        ajouter(
            &db,
            "FR0004050250",
            "hline",
            "daily",
            &[PointSaisi { ts: t[0], prix_micro: 9_500_000 }],
            &t,
            "#2563eb",
            2,
        )
        .unwrap();
        let r = charger(&db, "FR0004050250", &t).unwrap();
        assert_eq!(r.traces.len(), 2);
        let d = &r.traces[0];
        assert_eq!((d.couleur.as_str(), d.epaisseur, d.geometrie.genre), ("#dc2626", 3, "droite"));
        assert_eq!((d.geometrie.prix_debut, d.geometrie.prix_fin), (Some(9_000_000), Some(18_000_000)));
        // Unité hebdomadaire : les deux points dans la même bougie → non dessinée, comptée.
        let semaines = vec![t[0], t[7]];
        let r = charger(&db, "FR0004050250", &semaines).unwrap();
        assert_eq!((r.traces.len(), r.trop_courtes), (1, 1));
        // Style modifié, puis suppression.
        db.modifier_style_trace(id, &verifier_style("#000000", 1).unwrap(), "2026-12-01").unwrap();
        assert_eq!(charger(&db, "FR0004050250", &t).unwrap().traces[0].couleur, "#000000");
        db.supprimer_trace(id).unwrap();
        assert_eq!(charger(&db, "FR0004050250", &t).unwrap().traces.len(), 1);
        assert!(charger(&db, "AUTRE", &t).unwrap().traces.is_empty());
    }

    #[test]
    fn controles() {
        let db = Store::en_memoire().unwrap();
        let t = ts();
        let un = [PointSaisi { ts: t[0], prix_micro: 1 }];
        assert!(ajouter(&db, "", "hline", "daily", &un, &t, "#000000", 2).is_err());
        assert!(ajouter(&db, "X X", "hline", "daily", &un, &t, "#000000", 2).is_err());
        assert!(ajouter(&db, "NRO.PA", "cercle", "daily", &un, &t, "#000000", 2).is_err());
        assert!(ajouter(&db, "NRO.PA", "hline", "hourly", &un, &t, "#000000", 2).is_err());
        assert!(ajouter(&db, "NRO.PA", "hline", "daily", &un, &t, "rouge", 2).is_err());
        assert!(ajouter(&db, "NRO.PA", "hline", "daily", &un, &t, "#000000", 9).is_err());
        let verticale = [PointSaisi { ts: t[2], prix_micro: 1 }, PointSaisi { ts: t[2] + 60, prix_micro: 2 }];
        assert!(ajouter(&db, "NRO.PA", "trendline", "daily", &verticale, &t, "#000000", 2).is_err());
        assert!(ajouter(&db, "NRO.PA", "hline", "daily", &un, &t, "#000000", 2).is_ok());
        assert_eq!(aimanter(Some(10), Some(12), Some(9), 11, 12), AimantDto { prix_micro: 12, champ: "H" });
        assert_eq!(lire_style("illisible"), (COULEUR_DEFAUT.to_string(), 2));
    }
}
