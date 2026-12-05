//! Page Positions (0.7.5) : toutes les lignes du PEA et du PEA-PME dans un seul tableau, en lecture seule (une ligne
//! se modifie sur la page de son enveloppe). Mêmes calculs que les pages des plans, mêmes secteurs et pays que la
//! répartition.

use serde::Serialize;
use tauri::State;

use crate::enveloppe::Enveloppe;
use crate::portefeuille::LigneDto;
use crate::repartition::{est_etf, nom_pays, Ligne};
use crate::store::Store;
use crate::variation_jour::VariationJourDto;
use crate::Etat;

type Resultat<T> = Result<T, String>;

#[derive(Serialize)]
pub struct PositionDto {
    #[serde(flatten)]
    pub ligne: LigneDto,
    /// « PEA » ou « PEA_PME ».
    pub enveloppe: String,
    pub etf: bool,
    /// Secteur de l'action (correction manuelle comprise) ; aucun pour un ETF, ventilé dans la répartition.
    pub secteur: Option<String>,
    /// Nom du pays (d'après la ligne, l'ISIN ou la place).
    pub pays_nom: Option<String>,
    /// Poids dans l'ensemble des titres et dans le patrimoine (livrets compris), en millionièmes.
    pub poids_titres_micro: i64,
    pub poids_patrimoine_micro: i64,
}

#[derive(Serialize)]
pub struct PositionsDto {
    pub lignes: Vec<PositionDto>,
    pub investi_cents: i64,
    pub valeur_cents: i64,
    pub pv_cents: i64,
    pub pv_micro: i64,
    pub patrimoine_cents: i64,
    pub variation_jour: VariationJourDto,
}

fn part(num: i64, den: i64) -> i64 {
    if den > 0 {
        (num as i128 * 1_000_000 / den as i128) as i64
    } else {
        0
    }
}

/// Lignes de toutes les enveloppes, triées par valeur décroissante.
pub fn calculer(db: &Store, livrets_cents: i64) -> Resultat<PositionsDto> {
    let jour = crate::commands::aujourd_hui();
    let mut lignes = Vec::new();
    for env in [Enveloppe::Pea, Enveloppe::PeaPme] {
        let p = crate::portefeuille::calculer(db, env, jour)?;
        for l in p.lignes {
            let r = Ligne::from(&l);
            let etf = est_etf(db, &r)?;
            let secteur = if etf {
                None
            } else {
                db.profil(&l.symbole).map_err(|e| e.to_string())?.and_then(|p| p.secteur_manuel.or(p.secteur))
            };
            lignes.push(PositionDto {
                enveloppe: env.code().into(),
                etf,
                secteur,
                pays_nom: l.pays.as_deref().map(nom_pays),
                poids_titres_micro: 0,
                poids_patrimoine_micro: 0,
                ligne: l,
            });
        }
    }
    let valeur: i64 = lignes.iter().map(|p| p.ligne.valeur_cents).sum();
    let investi: i64 = lignes.iter().map(|p| p.ligne.investi_cents).sum();
    let patrimoine = valeur + livrets_cents.max(0);
    for p in &mut lignes {
        p.poids_titres_micro = part(p.ligne.valeur_cents, valeur);
        p.poids_patrimoine_micro = part(p.ligne.valeur_cents, patrimoine);
    }
    lignes.sort_by(|a, b| b.ligne.valeur_cents.cmp(&a.ligne.valeur_cents).then(a.ligne.nom.cmp(&b.ligne.nom)));
    let variation_jour = crate::variation_jour::Variations::calculer(db)?.ensemble(lignes.iter().map(|p| p.ligne.id));
    Ok(PositionsDto {
        investi_cents: investi,
        valeur_cents: valeur,
        pv_cents: valeur - investi,
        pv_micro: part(valeur - investi, investi),
        patrimoine_cents: patrimoine,
        variation_jour,
        lignes,
    })
}

pub fn tous_plans(etat: &Etat) -> Resultat<PositionsDto> {
    let livrets = crate::repartition::total_livrets(etat)?;
    calculer(&etat.db(), livrets)
}

#[tauri::command]
pub fn positions_tous_plans(etat: State<'_, Etat>) -> Resultat<PositionsDto> {
    tous_plans(&etat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Position;

    fn ajouter(db: &Store, enveloppe: &str, symbole: &str, nom: &str, quantite: i64, pru: i64) {
        db.ajouter_position(&Position {
            id: 0,
            enveloppe: enveloppe.into(),
            isin: None,
            symbole: symbole.into(),
            nom: nom.into(),
            quantite_micro: quantite * 1_000_000,
            pru_micro: pru * 1_000_000,
            pays: Some("FR".into()),
            journal: false,
        })
        .unwrap();
    }

    #[test]
    fn toutes_les_lignes_poids_et_totaux() {
        let db = Store::en_memoire().unwrap();
        ajouter(&db, "PEA", "AI.PA", "Air Liquide", 10, 150);
        ajouter(&db, "PEA_PME", "ALO.PA", "Petite société", 100, 10);
        ajouter(&db, "PEA", "CW8.PA", "Amundi MSCI World UCITS ETF", 2, 500);
        db.enregistrer_cotation("AI.PA", 170_000_000, 1_796_400_000, "Yahoo Finance").unwrap();
        db.enregistrer_profil("AI.PA", "Action", Some("Matériaux"), 0).unwrap();
        db.enregistrer_profil("CW8.PA", "ETF", None, 0).unwrap();
        // Titres : 1 700 + 1 000 + 1 000 = 3 700 € ; livrets 6 300 € : patrimoine 10 000 €.
        let p = calculer(&db, 630_000).unwrap();
        assert_eq!(p.lignes.len(), 3);
        assert_eq!(p.lignes[0].ligne.nom, "Air Liquide", "triées par valeur décroissante");
        assert_eq!(
            (p.valeur_cents, p.investi_cents, p.pv_cents, p.patrimoine_cents),
            (370_000, 350_000, 20_000, 1_000_000)
        );
        assert_eq!(p.lignes[0].poids_titres_micro, 459_459);
        assert_eq!(p.lignes[0].poids_patrimoine_micro, 170_000);
        assert_eq!(p.lignes[0].secteur.as_deref(), Some("Matériaux"));
        assert_eq!(p.lignes[0].pays_nom.as_deref(), Some("France"));
        let etf = p.lignes.iter().find(|l| l.ligne.symbole == "CW8.PA").unwrap();
        assert!(etf.etf && etf.secteur.is_none());
        assert_eq!(p.lignes.iter().filter(|l| l.enveloppe == "PEA_PME").count(), 1);
        // Variation du jour : aucune clôture précédente connue, rien n'est inventé.
        assert_eq!((p.variation_jour.cents, p.variation_jour.total), (None, 3));
    }
}
