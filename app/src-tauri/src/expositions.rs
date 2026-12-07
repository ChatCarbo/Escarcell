//! Saisie guidée de l'exposition d'un ETF conseillé (0.8, lot 3) : cases de l'indice, lien vers la page officielle,
//! pourcentages recopiés par l'utilisateur. Rien n'est téléchargé, aucun pourcentage n'est livré.
//!
//! Réglages (`parametres`) : `exposition.<indice>.pays` et `.secteur` (saisie brute, une case par ligne :
//! `code<TAB>millionièmes`), `exposition.<indice>.date` ; pour chaque ETF où elle est appliquée, la ventilation
//! habituelle (`ventilation.<axe>.<symbole>`) avec `ventilation.source.<symbole>` et `ventilation.date.<symbole>`.

use escarcell_core::expositions::{self as ex, Case, Indice};
use escarcell_core::Date;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::repartition::PartDto;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Au-delà, la date d'une exposition est signalée comme ancienne (sans notification).
const ANCIENNETE_MOIS: i32 = 6;

fn cle(indice: &str, nom: &str) -> String {
    format!("exposition.{indice}.{nom}")
}

pub(crate) fn cle_source(symbole: &str) -> String {
    format!("ventilation.source.{symbole}")
}

pub(crate) fn cle_date(symbole: &str) -> String {
    format!("ventilation.date.{symbole}")
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CaseDto {
    pub code: String,
    pub nom: String,
    pub nom_source: String,
    /// Part déjà saisie pour cet indice (millionièmes).
    pub part_micro: Option<i64>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EtfIndiceDto {
    pub symbole: String,
    pub nom: String,
    pub mnemonique: String,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct GuideDto {
    pub indice: String,
    pub nom_indice: String,
    pub fournisseur: String,
    pub page: String,
    pub mnemonique: String,
    pub remarque: String,
    pub tolerance_micro: i64,
    pub date: Option<String>,
    pub pays: Vec<CaseDto>,
    pub secteurs: Vec<CaseDto>,
    /// Autres ETF détenus qui suivent le même indice : l'exposition peut leur être appliquée.
    pub autres_etf: Vec<EtfIndiceDto>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SaisieDto {
    pub code: String,
    pub part_micro: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EnregistrementDto {
    /// Ce qui a été fait, en phrases (arrondis corrigés, part non détaillée, ETF mis à jour).
    pub notes: Vec<String>,
}

fn lire_saisie(texte: &str) -> Vec<(String, i64)> {
    texte
        .lines()
        .filter_map(|l| {
            let (c, m) = l.split_once('\t')?;
            Some((c.to_string(), m.trim().parse().ok()?))
        })
        .collect()
}

fn ecrire_saisie(s: &[(String, i64)]) -> String {
    s.iter().map(|(c, m)| format!("{c}\t{m}")).collect::<Vec<_>>().join("\n")
}

/// Lignes détenues (PEA et PEA-PME) d'un ETF conseillé : (symbole, nom, ETF).
fn etf_detenus(db: &Store) -> Resultat<Vec<(String, String, &'static ex::EtfConseille)>> {
    let mut v = Vec::new();
    for p in db.toutes_positions().map_err(err)? {
        if let Some(e) = p.isin.as_deref().and_then(ex::etf) {
            if !v.iter().any(|(s, _, _): &(String, String, _)| *s == p.symbole) {
                v.push((p.symbole, p.nom, e));
            }
        }
    }
    Ok(v)
}

/// ETF conseillé et indice d'une ligne détenue, s'il est reconnu.
pub(crate) fn reconnu(db: &Store, symbole: &str) -> Resultat<Option<(&'static ex::EtfConseille, &'static Indice)>> {
    Ok(etf_detenus(db)?
        .into_iter()
        .find(|(s, _, _)| s == symbole)
        .and_then(|(_, _, e)| ex::indice(e.indice).map(|i| (e, i))))
}

fn cases(cs: &[Case], saisie: &[(String, i64)]) -> Vec<CaseDto> {
    cs.iter()
        .map(|c| CaseDto {
            code: c.code.into(),
            nom: c.nom.into(),
            nom_source: c.nom_source.into(),
            part_micro: saisie.iter().find(|(k, _)| k == c.code).map(|(_, m)| *m),
        })
        .collect()
}

pub(crate) fn guide(db: &Store, symbole: &str) -> Resultat<Option<GuideDto>> {
    let Some((e, i)) = reconnu(db, symbole)? else { return Ok(None) };
    let saisie = |axe: &str| -> Resultat<Vec<(String, i64)>> {
        Ok(db.parametre(&cle(i.code, axe)).map_err(err)?.map(|t| lire_saisie(&t)).unwrap_or_default())
    };
    let autres_etf = etf_detenus(db)?
        .into_iter()
        .filter(|(s, _, x)| x.indice == i.code && s != symbole)
        .map(|(s, n, x)| EtfIndiceDto { symbole: s, nom: n, mnemonique: x.mnemonique.into() })
        .collect();
    Ok(Some(GuideDto {
        indice: i.code.into(),
        nom_indice: i.nom.into(),
        fournisseur: i.fournisseur.into(),
        page: i.page.into(),
        mnemonique: e.mnemonique.into(),
        remarque: e.remarque.into(),
        tolerance_micro: i.tolerance_micro,
        date: db.parametre(&cle(i.code, "date")).map_err(err)?,
        pays: cases(i.pays, &saisie("pays")?),
        secteurs: cases(i.secteurs, &saisie("secteur")?),
        autres_etf,
    }))
}

fn pct(m: i64) -> String {
    format!("{:.2}", m as f64 / 10_000.0).replace('.', ",")
}

pub(crate) fn enregistrer(
    db: &Store,
    symbole: &str,
    date: &str,
    pays: &[SaisieDto],
    secteurs: &[SaisieDto],
    appliquer_a: &[String],
    aujourd_hui: Date,
) -> Resultat<EnregistrementDto> {
    let (_, i) = reconnu(db, symbole)?.ok_or("Cet ETF n'a pas de saisie guidée : utilisez la saisie libre.")?;
    let jour: Date = date.parse().map_err(|_| "Date des données : indiquez une date valide.".to_string())?;
    if jour > aujourd_hui {
        return Err("Date des données : elle ne peut pas être dans le futur.".into());
    }
    let brut = |s: &[SaisieDto]| -> Vec<(String, i64)> { s.iter().map(|x| (x.code.clone(), x.part_micro)).collect() };
    let (p, s) = (brut(pays), brut(secteurs));
    let ep = ex::verifier(i.pays, &p, i.tolerance_micro).map_err(|e| format!("Pays : {e}"))?;
    let es = ex::verifier(i.secteurs, &s, i.tolerance_micro).map_err(|e| format!("Secteurs : {e}"))?;
    // ETF concernés : celui-ci et ceux choisis parmi les autres ETF détenus du même indice.
    let detenus = etf_detenus(db)?;
    let mut cibles = vec![symbole.to_string()];
    for a in appliquer_a {
        let ok = detenus.iter().any(|(sy, _, e)| sy == a && e.indice == i.code);
        if !ok {
            return Err(format!("{a} ne suit pas le même indice."));
        }
        if !cibles.contains(a) {
            cibles.push(a.clone());
        }
    }
    db.definir_parametre(&cle(i.code, "pays"), &ecrire_saisie(&p)).map_err(err)?;
    db.definir_parametre(&cle(i.code, "secteur"), &ecrire_saisie(&s)).map_err(err)?;
    db.definir_parametre(&cle(i.code, "date"), &jour.to_string()).map_err(err)?;
    let source = format!("{} ({}), saisie", i.nom, i.fournisseur);
    let vers_parts = |e: &ex::Exposition| -> Vec<PartDto> {
        e.parts.iter().map(|(n, r)| PartDto { categorie: n.clone(), part_micro: r.micro() }).collect()
    };
    for sy in &cibles {
        crate::repartition::ecrire_ventilation(db, sy, "pays", &vers_parts(&ep))?;
        crate::repartition::ecrire_ventilation(db, sy, "secteur", &vers_parts(&es))?;
        db.definir_parametre(&cle_source(sy), &source).map_err(err)?;
        db.definir_parametre(&cle_date(sy), &jour.to_string()).map_err(err)?;
    }
    let mut notes = Vec::new();
    for (axe, e) in [("Pays", &ep), ("Secteurs", &es)] {
        if let Some((cat, m)) = &e.excedent_retire {
            notes.push(format!(
                "{axe} : total de {} % (arrondis de la source) ; {} point retiré de {cat}.",
                pct(e.total),
                pct(*m)
            ));
        }
        if e.non_ventile > 0 {
            notes.push(format!("{axe} : {} % non détaillés, comptés « non ventilé ».", pct(e.non_ventile)));
        }
    }
    let date_fr = jour.to_string().split('-').rev().collect::<Vec<_>>().join("/");
    notes.push(format!("Exposition du {date_fr} appliquée à : {}.", cibles.join(", ")));
    Ok(EnregistrementDto { notes })
}

/// Source et date de la ventilation d'un ETF, et si elle a plus de 6 mois.
pub(crate) fn provenance(
    db: &Store,
    symbole: &str,
    aujourd_hui: Date,
) -> Resultat<(Option<String>, Option<String>, bool)> {
    let source = db.parametre(&cle_source(symbole)).map_err(err)?;
    let date = db.parametre(&cle_date(symbole)).map_err(err)?;
    let ancienne = date
        .as_deref()
        .and_then(|d| d.parse::<Date>().ok())
        .is_some_and(|d| d.plus_mois(ANCIENNETE_MOIS) < aujourd_hui);
    Ok((source, date, ancienne))
}

#[tauri::command]
pub fn guide_exposition(etat: State<'_, Etat>, symbole: String) -> Resultat<Option<GuideDto>> {
    guide(&etat.db(), &symbole)
}

#[tauri::command]
pub fn enregistrer_exposition(
    etat: State<'_, Etat>,
    symbole: String,
    date: String,
    pays: Vec<SaisieDto>,
    secteurs: Vec<SaisieDto>,
    appliquer_a: Vec<String>,
) -> Resultat<EnregistrementDto> {
    enregistrer(&etat.db(), &symbole, &date, &pays, &secteurs, &appliquer_a, crate::commands::aujourd_hui())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Position;

    fn jour() -> Date {
        "2026-12-06".parse().unwrap()
    }

    fn ligne(db: &Store, isin: &str, symbole: &str, nom: &str) {
        db.ajouter_position(&Position {
            id: 0,
            enveloppe: "PEA".into(),
            isin: Some(isin.into()),
            symbole: symbole.into(),
            nom: nom.into(),
            quantite_micro: 10_000_000,
            pru_micro: 500_000_000,
            pays: None,
            journal: false,
        })
        .unwrap();
    }

    fn s(v: &[(&str, i64)]) -> Vec<SaisieDto> {
        v.iter().map(|(c, m)| SaisieDto { code: c.to_string(), part_micro: *m }).collect()
    }

    #[test]
    fn saisie_guidee_msci_world() {
        let db = Store::en_memoire().unwrap();
        ligne(&db, "LU1681043599", "CW8.PA", "Amundi MSCI World");
        ligne(&db, "IE0002XZSHO1", "WPEA.PA", "iShares MSCI World Swap PEA");
        ligne(&db, "FR0000120271", "TTE.PA", "TotalEnergies");
        assert!(guide(&db, "TTE.PA").unwrap().is_none(), "une action n'a pas de saisie guidée");
        let g = guide(&db, "CW8.PA").unwrap().unwrap();
        assert_eq!((g.nom_indice.as_str(), g.mnemonique.as_str()), ("MSCI World Index", "CW8"));
        assert!(g.page.starts_with("https://www.msci.com/"));
        assert_eq!(g.autres_etf.len(), 1);
        assert!(g.pays.iter().all(|c| c.part_micro.is_none()), "aucun pourcentage livré");

        let pays = s(&[("US", 720_500), ("JP", 50_000), (ex::AUTRES, 229_500)]);
        let secteurs =
            s(&[("it", 270_000), ("fin", 170_000), ("sante", 100_000), ("ind", 110_000), ("cons_disc", 349_900)]);
        // Total des pays à 100,00 %, secteurs à 99,99 % : accepté, appliqué aux deux ETF.
        let r = enregistrer(&db, "CW8.PA", "2026-11-30", &pays, &secteurs, &["WPEA.PA".into()], jour()).unwrap();
        assert!(r.notes.iter().any(|n| n.contains("non détaillés")), "{:?}", r.notes);
        assert!(r.notes.last().unwrap().contains("CW8.PA, WPEA.PA"));
        for sy in ["CW8.PA", "WPEA.PA"] {
            let v = db.parametre(&format!("ventilation.pays.{sy}")).unwrap().unwrap();
            assert!(v.contains("États-Unis\t720500"), "{v}");
            let (src, date, ancienne) = provenance(&db, sy, jour()).unwrap();
            assert_eq!(src.as_deref(), Some("MSCI World Index (MSCI), saisie"));
            assert_eq!((date.as_deref(), ancienne), (Some("2026-11-30"), false));
        }
        // La saisie est relue pour la prochaine fois.
        let g = guide(&db, "WPEA.PA").unwrap().unwrap();
        assert_eq!(g.pays.iter().find(|c| c.code == "US").unwrap().part_micro, Some(720_500));
        assert_eq!(g.date.as_deref(), Some("2026-11-30"));
        // Plus de 6 mois : signalée comme ancienne.
        assert!(provenance(&db, "CW8.PA", "2027-06-01".parse().unwrap()).unwrap().2);
        // Refus : total faux, date future, ETF d'un autre indice, action.
        assert!(enregistrer(&db, "CW8.PA", "2026-11-30", &s(&[("US", 700_000)]), &secteurs, &[], jour())
            .unwrap_err()
            .starts_with("Pays"));
        assert!(enregistrer(&db, "CW8.PA", "2027-01-01", &pays, &secteurs, &[], jour()).is_err());
        assert!(enregistrer(&db, "CW8.PA", "2026-11-30", &pays, &secteurs, &["TTE.PA".into()], jour()).is_err());
        assert!(enregistrer(&db, "TTE.PA", "2026-11-30", &pays, &secteurs, &[], jour()).is_err());
    }
}
