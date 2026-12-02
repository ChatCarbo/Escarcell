//! Recherche globale (Ctrl + K, 0.6.5) : pages, lignes détenues, livrets, valeurs du référentiel, actions rapides.
//! Fonction pure, sans accès réseau ni base : les entrées sont fournies par l'application.
//!
//! Normalisation : celle de la page Analyse des actions (`import_csv::normaliser`) : minuscules, accents
//! retirés, espaces et ponctuation réduits à un séparateur unique. Un seul code pour les deux recherches.
//!
//! Ordre des résultats : correspondance exacte d'un code (ISIN ou mnémonique), puis début de mot, puis
//! contenu ; à égalité, par catégorie (Mes lignes, Pages, Mes livrets, Valeurs, Actions), puis dans l'ordre des
//! entrées. Au plus 5 résultats par catégorie et 20 au total.

use crate::import_csv::normaliser;

/// Catégories, dans l'ordre retenu à score égal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Categorie {
    MesLignes,
    Pages,
    MesLivrets,
    Valeurs,
    Actions,
}

pub const PAR_CATEGORIE: usize = 5;
pub const TOTAL: usize = 20;

/// Élément cherchable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entree {
    pub categorie: Categorie,
    /// Libellé affiché (nom de la page, de la société, du livret…).
    pub libelle: String,
    /// Codes reconnus exactement : ISIN, mnémonique, symbole.
    pub codes: Vec<String>,
    /// Autres textes reconnus : synonymes d'une page, nom complet d'un livret…
    pub mots: Vec<String>,
}

/// Qualité d'une correspondance : plus petit = meilleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rang {
    CodeExact,
    DebutDeMot,
    Contenu,
}

struct Indexee {
    codes: Vec<String>,
    /// Libellé puis mots, normalisés.
    textes: Vec<String>,
}

/// Index construit une fois (au chargement, puis à chaque mise à jour des données), interrogé à chaque frappe.
pub struct Index {
    entrees: Vec<Entree>,
    indexees: Vec<Indexee>,
}

/// Résultat : indice de l'entrée dans l'index, et qualité de la correspondance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trouve {
    pub indice: usize,
    pub categorie: Categorie,
    pub rang: Rang,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resultats {
    pub trouves: Vec<Trouve>,
    /// Le référentiel contient davantage de valeurs correspondantes que celles affichées.
    pub autres_valeurs: bool,
}

/// `texte` commence-t-il par `q`, ou un de ses mots (après un séparateur) ?
fn debut_de_mot(texte: &str, q: &str) -> bool {
    texte.starts_with(q) || texte.match_indices(q).any(|(i, _)| texte[..i].ends_with('_'))
}

impl Index {
    pub fn new(entrees: Vec<Entree>) -> Index {
        let indexees = entrees
            .iter()
            .map(|e| Indexee {
                codes: e.codes.iter().map(|c| normaliser(c)).filter(|c| !c.is_empty()).collect(),
                textes: std::iter::once(&e.libelle)
                    .chain(e.mots.iter())
                    .map(|t| normaliser(t))
                    .filter(|t| !t.is_empty())
                    .collect(),
            })
            .collect();
        Index { entrees, indexees }
    }

    pub fn entree(&self, indice: usize) -> &Entree {
        &self.entrees[indice]
    }

    pub fn len(&self) -> usize {
        self.entrees.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entrees.is_empty()
    }

    fn rang(&self, i: usize, q: &str) -> Option<Rang> {
        let x = &self.indexees[i];
        if x.codes.iter().any(|c| c == q) {
            return Some(Rang::CodeExact);
        }
        if x.codes.iter().chain(x.textes.iter()).any(|t| debut_de_mot(t, q)) {
            return Some(Rang::DebutDeMot);
        }
        if x.textes.iter().any(|t| t.contains(q)) {
            return Some(Rang::Contenu);
        }
        None
    }

    pub fn chercher(&self, requete: &str) -> Resultats {
        let q = normaliser(requete);
        if q.is_empty() {
            return Resultats::default();
        }
        let mut tous: Vec<Trouve> = (0..self.entrees.len())
            .filter_map(|i| {
                self.rang(i, &q).map(|rang| Trouve { indice: i, categorie: self.entrees[i].categorie, rang })
            })
            .collect();
        // Tri stable : à égalité de rang et de catégorie, l'ordre des entrées est conservé.
        tous.sort_by_key(|t| (t.rang, t.categorie));
        let mut comptes = [0usize; 5];
        let mut res = Resultats::default();
        for t in tous {
            let n = &mut comptes[t.categorie as usize];
            if *n >= PAR_CATEGORIE || res.trouves.len() >= TOTAL {
                if t.categorie == Categorie::Valeurs {
                    res.autres_valeurs = true;
                }
                continue;
            }
            *n += 1;
            res.trouves.push(t);
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(categorie: Categorie, libelle: &str, codes: &[&str], mots: &[&str]) -> Entree {
        Entree {
            categorie,
            libelle: libelle.into(),
            codes: codes.iter().map(|s| s.to_string()).collect(),
            mots: mots.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn libelles(index: &Index, r: &Resultats) -> Vec<String> {
        r.trouves.iter().map(|t| index.entree(t.indice).libelle.clone()).collect()
    }

    #[test]
    fn accents_casse_et_espaces() {
        let index = Index::new(vec![
            e(Categorie::Pages, "Évolution du patrimoine", &[], &[]),
            e(Categorie::Pages, "Paramètres", &[], &["réglages", "préférences"]),
        ]);
        assert_eq!(libelles(&index, &index.chercher("evolution")), ["Évolution du patrimoine"]);
        assert_eq!(libelles(&index, &index.chercher("  ÉVOLUTION   DU  ")), ["Évolution du patrimoine"]);
        assert_eq!(libelles(&index, &index.chercher("reglages")), ["Paramètres"]);
        assert!(index.chercher("   ").trouves.is_empty());
        assert!(index.chercher("xyz").trouves.is_empty());
    }

    #[test]
    fn code_exact_avant_debut_de_mot_avant_contenu() {
        let index = Index::new(vec![
            // Contenu seulement (« ai » au milieu d'un mot).
            e(Categorie::MesLignes, "Thaïlande Fonds", &["TH0000000001"], &[]),
            // Début de mot.
            e(Categorie::Valeurs, "Aigle International", &["FR0000000002", "AIG"], &[]),
            // Mnémonique exact.
            e(Categorie::Valeurs, "Air Liquide", &["FR0000120073", "AI"], &[]),
        ]);
        let r = index.chercher("ai");
        assert_eq!(libelles(&index, &r), ["Air Liquide", "Aigle International", "Thaïlande Fonds"]);
        assert_eq!(
            r.trouves.iter().map(|t| t.rang).collect::<Vec<_>>(),
            [Rang::CodeExact, Rang::DebutDeMot, Rang::Contenu]
        );
        // ISIN exact, quelle que soit la casse.
        let r = index.chercher("fr0000120073");
        assert_eq!(r.trouves[0].rang, Rang::CodeExact);
        assert_eq!(libelles(&index, &r)[0], "Air Liquide");
    }

    #[test]
    fn debut_d_un_mot_interieur() {
        let index = Index::new(vec![e(Categorie::Pages, "Analyse des actions", &[], &[])]);
        assert_eq!(index.chercher("actions").trouves[0].rang, Rang::DebutDeMot);
        assert_eq!(index.chercher("tions").trouves[0].rang, Rang::Contenu);
    }

    #[test]
    fn a_egalite_ordre_des_categories() {
        let index = Index::new(vec![
            e(Categorie::Actions, "Totem action", &[], &[]),
            e(Categorie::Valeurs, "TotalEnergies", &["TTE"], &[]),
            e(Categorie::MesLivrets, "Tontine", &[], &[]),
            e(Categorie::Pages, "Tableau de bord", &[], &[]),
            e(Categorie::MesLignes, "TotalEnergies (PEA)", &["FR0000120271"], &[]),
        ]);
        let r = index.chercher("t");
        assert_eq!(
            r.trouves.iter().map(|t| t.categorie).collect::<Vec<_>>(),
            [Categorie::MesLignes, Categorie::Pages, Categorie::MesLivrets, Categorie::Valeurs, Categorie::Actions]
        );
    }

    #[test]
    fn limites_par_categorie_et_au_total() {
        let mut entrees = Vec::new();
        for c in [Categorie::MesLignes, Categorie::Pages, Categorie::MesLivrets, Categorie::Valeurs, Categorie::Actions]
        {
            for i in 0..8 {
                entrees.push(e(c, &format!("Alpha {i}"), &[], &[]));
            }
        }
        let index = Index::new(entrees);
        let r = index.chercher("alpha");
        assert_eq!(r.trouves.len(), TOTAL);
        for c in [Categorie::MesLignes, Categorie::Pages, Categorie::MesLivrets, Categorie::Valeurs] {
            assert_eq!(r.trouves.iter().filter(|t| t.categorie == c).count(), PAR_CATEGORIE);
        }
        // 20 au total : les actions, dernière catégorie, ne trouvent plus de place.
        assert_eq!(r.trouves.iter().filter(|t| t.categorie == Categorie::Actions).count(), 0);
        assert!(r.autres_valeurs);
    }

    #[test]
    fn autres_valeurs_seulement_s_il_en_reste() {
        let index = Index::new((0..5).map(|i| e(Categorie::Valeurs, &format!("Beta {i}"), &[], &[])).collect());
        let r = index.chercher("beta");
        assert_eq!(r.trouves.len(), 5);
        assert!(!r.autres_valeurs);
    }

    #[test]
    fn rapide_sur_2000_valeurs() {
        let mut entrees: Vec<Entree> = (0..2000)
            .map(|i| {
                e(
                    Categorie::Valeurs,
                    &format!("Société Générale d'Équipement numéro {i}"),
                    &[&format!("FR{i:010}"), &format!("SG{i}")],
                    &[],
                )
            })
            .collect();
        entrees.push(e(Categorie::Pages, "Répartition", &[], &["allocation"]));
        let index = Index::new(entrees);
        let debut = std::time::Instant::now();
        for q in ["soc", "equipement 19", "FR0000001999", "sg1999", "repartition", "zzz"] {
            let r = index.chercher(q);
            assert!(r.trouves.len() <= TOTAL);
        }
        // Six recherches en moins de 50 ms chacune (largement, même en mode debug).
        assert!(debut.elapsed().as_millis() < 6 * 50, "recherche trop lente : {:?}", debut.elapsed());
        assert_eq!(libelles(&index, &index.chercher("sg1999")), ["Société Générale d'Équipement numéro 1999"]);
    }
}
