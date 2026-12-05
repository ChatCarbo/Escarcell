//! Variation du jour (0.7.5) : calculée par `escarcell-core::variation_jour` sur toutes les lignes du PEA et du
//! PEA-PME à la fois, pour que la séance retenue soit la même partout (tableau de bord, cartes, pages des plans).

use std::collections::HashMap;

use escarcell_core::variation_jour::{self as vj, Exclusion, VariationLigne};
use escarcell_core::{Date, Price};
use serde::Serialize;

use crate::store::{DernierCours, Position, Store, SOURCE_SAISIE};

type Resultat<T> = Result<T, String>;

/// Ligne écartée de la variation du jour, avec sa raison.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ExclueDto {
    pub nom: String,
    pub raison: String,
}

/// Variation du jour d'un ensemble de lignes.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct VariationJourDto {
    /// Somme des lignes retenues ; absente (« indisponible ») si aucune ne l'est.
    pub cents: Option<i64>,
    /// Variation relative, en millionièmes, sur la valeur des lignes retenues à la clôture précédente.
    pub micro: Option<i64>,
    /// Séance retenue (AAAA-MM-JJ).
    pub seance: Option<String>,
    /// Heure du cours le plus récent parmi les lignes retenues (secondes Unix).
    pub horodatage: Option<i64>,
    pub retenues: usize,
    pub total: usize,
    pub exclues: Vec<ExclueDto>,
}

/// Résultat d'une ligne : son nom (pour la liste des lignes écartées), l'heure de son cours et sa variation.
struct LigneCalculee {
    nom: String,
    horodatage: Option<i64>,
    variation: Result<VariationLigne, Exclusion>,
}

/// Résultat de chaque ligne, calculé une fois pour toutes les lignes.
pub struct Variations {
    par_ligne: HashMap<i64, LigneCalculee>,
    seance: Option<Date>,
}

/// Données d'entrée du calcul pour une ligne.
pub fn entree(p: &Position, dernier: Option<&DernierCours>) -> vj::Ligne {
    vj::Ligne {
        quantite_micro: p.quantite_micro,
        cours: dernier.map(|c| Price::from_micro(c.cours_micro)),
        cloture_precedente: dernier.and_then(|c| c.cloture_precedente_micro).map(Price::from_micro),
        // Jour de cotation (UTC : une séance européenne se termine avant minuit UTC).
        seance: dernier.filter(|c| c.horodatage > 0).map(|c| Date::depuis_jours_unix(c.horodatage.div_euclid(86_400))),
        saisi: dernier.is_some_and(|c| c.source == SOURCE_SAISIE),
    }
}

impl Variations {
    /// Variation de toutes les lignes du PEA et du PEA-PME.
    pub fn calculer(db: &Store) -> Resultat<Self> {
        let positions = db.toutes_positions().map_err(|e| e.to_string())?;
        let mut derniers = Vec::with_capacity(positions.len());
        for p in &positions {
            derniers.push(db.dernier_cours(&p.symbole).map_err(|e| e.to_string())?);
        }
        let entrees: Vec<vj::Ligne> = positions.iter().zip(&derniers).map(|(p, d)| entree(p, d.as_ref())).collect();
        let synthese = vj::calculer(&entrees);
        let par_ligne = positions
            .iter()
            .zip(derniers)
            .zip(synthese.lignes)
            .map(|((p, d), variation)| {
                (p.id, LigneCalculee { nom: p.nom.clone(), horodatage: d.map(|c| c.horodatage), variation })
            })
            .collect();
        Ok(Self { par_ligne, seance: synthese.seance })
    }

    /// Variation d'une ligne.
    pub fn ligne(&self, id: i64) -> Option<&Result<VariationLigne, Exclusion>> {
        self.par_ligne.get(&id).map(|r| &r.variation)
    }

    /// Variation d'un ensemble de lignes (une enveloppe, ou toutes).
    pub fn ensemble(&self, ids: impl IntoIterator<Item = i64>) -> VariationJourDto {
        let mut ids: Vec<i64> = ids.into_iter().filter(|id| self.par_ligne.contains_key(id)).collect();
        ids.sort_unstable();
        let (mut variation, mut base, mut horodatage) = (None::<i64>, 0i64, None::<i64>);
        let mut exclues = Vec::new();
        for id in &ids {
            let r = &self.par_ligne[id];
            match &r.variation {
                Ok(v) => {
                    variation = Some(variation.unwrap_or(0) + v.variation.cents());
                    base += v.base.cents();
                    horodatage = horodatage.max(r.horodatage);
                }
                Err(e) => exclues.push(ExclueDto { nom: r.nom.clone(), raison: e.libelle().into() }),
            }
        }
        exclues.sort_by(|a, b| a.nom.cmp(&b.nom));
        let micro = variation.filter(|_| base > 0).map(|v| (v as i128 * 1_000_000 / base as i128) as i64);
        VariationJourDto {
            cents: variation,
            micro,
            seance: variation.and(self.seance).map(|d| d.to_string()),
            horodatage: variation.and(horodatage),
            retenues: ids.len() - exclues.len(),
            total: ids.len(),
            exclues,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(db: &Store, enveloppe: &str, symbole: &str, quantite: i64) {
        db.ajouter_position(&Position {
            id: 0,
            enveloppe: enveloppe.into(),
            isin: None,
            symbole: symbole.into(),
            nom: symbole.into(),
            quantite_micro: quantite * 1_000_000,
            pru_micro: 10_000_000,
            pays: None,
            journal: false,
        })
        .unwrap();
    }

    const VENDREDI: i64 = 1_796_400_000; // 04/12/2026, 16 h 00 UTC

    #[test]
    fn variation_par_enveloppe_et_totale() {
        let db = Store::en_memoire().unwrap();
        position(&db, "PEA", "AI.PA", 10);
        position(&db, "PEA_PME", "ALO.PA", 4);
        position(&db, "PEA", "SAISI.PA", 1);
        position(&db, "PEA", "VIEUX.PA", 2);
        db.enregistrer_cotation_complete("AI.PA", 101_000_000, Some(100_000_000), VENDREDI, "Yahoo Finance").unwrap();
        db.enregistrer_cotation_complete("ALO.PA", 9_000_000, Some(10_000_000), VENDREDI + 60, "Yahoo Finance")
            .unwrap();
        db.enregistrer_cotation("SAISI.PA", 5_000_000, VENDREDI, SOURCE_SAISIE).unwrap();
        db.enregistrer_cotation_complete(
            "VIEUX.PA",
            7_000_000,
            Some(6_000_000),
            VENDREDI - 2 * 86_400,
            "Yahoo Finance",
        )
        .unwrap();
        let v = Variations::calculer(&db).unwrap();
        let ids: Vec<(i64, String)> = db.toutes_positions().unwrap().into_iter().map(|p| (p.id, p.enveloppe)).collect();
        let tout = v.ensemble(ids.iter().map(|(id, _)| *id));
        // 10 € − 4 € ; base 1 000 € + 40 €.
        assert_eq!(tout.cents, Some(600));
        assert_eq!(tout.micro, Some(5_769)); // 6 / 1 040, tronqué au millionième
        assert_eq!(tout.seance.as_deref(), Some("2026-12-04"));
        assert_eq!(tout.horodatage, Some(VENDREDI + 60));
        assert_eq!((tout.retenues, tout.total), (2, 4));
        assert_eq!(
            tout.exclues,
            vec![
                ExclueDto { nom: "SAISI.PA".into(), raison: "cours saisi à la main".into() },
                ExclueDto { nom: "VIEUX.PA".into(), raison: "cours d'une séance antérieure".into() },
            ]
        );
        let pme = v.ensemble(ids.iter().filter(|(_, e)| e == "PEA_PME").map(|(id, _)| *id));
        assert_eq!((pme.cents, pme.micro, pme.retenues), (Some(-400), Some(-100_000), 1));
    }

    #[test]
    fn indisponible_sans_cloture_precedente() {
        // Cours enregistré avant la 0.7.5 : pas de clôture précédente, rien n'est inventé.
        let db = Store::en_memoire().unwrap();
        position(&db, "PEA", "AI.PA", 10);
        db.enregistrer_cotation("AI.PA", 101_000_000, VENDREDI, "Yahoo Finance").unwrap();
        let v = Variations::calculer(&db).unwrap();
        let id = db.toutes_positions().unwrap()[0].id;
        let d = v.ensemble([id]);
        assert_eq!((d.cents, d.micro, d.seance, d.horodatage), (None, None, None, None));
        assert_eq!(d.exclues[0].raison, "clôture précédente inconnue");
    }

    #[test]
    fn un_nouveau_cours_du_jour_remplace_aussi_la_cloture() {
        let db = Store::en_memoire().unwrap();
        db.enregistrer_cotation_complete("AI.PA", 101_000_000, Some(100_000_000), VENDREDI, "Yahoo Finance").unwrap();
        db.enregistrer_cotation("AI.PA", 99_000_000, VENDREDI + 600, SOURCE_SAISIE).unwrap();
        let c = db.dernier_cours("AI.PA").unwrap().unwrap();
        assert_eq!((c.cours_micro, c.cloture_precedente_micro, c.source.as_str()), (99_000_000, None, SOURCE_SAISIE));
    }
}
