//! Tests des commandes elles-mêmes, avec l'état complet de l'application (0.7.5).
//!
//! Les tests de calcul appellent les fonctions de calcul avec une base déjà ouverte : ils ne voient pas une commande
//! qui verrouille la base deux fois, ce qui bloque l'application pour toujours (verrou non réentrant). Ici, chaque
//! commande passe par `Etat::db()`, qui, en test, échoue au second verrou au lieu de bloquer.

use crate::Etat;

/// Toutes les commandes de lecture des pages qui en appellent d'autres (tableau de bord, positions, répartition,
/// repères), sur l'état donné.
fn ouvrir_les_pages(etat: &Etat) {
    crate::commands::tableau(etat).unwrap();
    crate::positions::tous_plans(etat).unwrap();
    for avec_livrets in [false, true] {
        crate::repartition::globale(etat, avec_livrets).unwrap();
    }
    for plan in ["PEA", "PEA_PME"] {
        crate::repartition::par_plan(etat, Some(plan.into())).unwrap();
        crate::portefeuille::portefeuille(etat, crate::enveloppe::Enveloppe::lire(Some(plan)).unwrap()).unwrap();
        // Sans cible, la proposition est refusée ; elle ne doit surtout pas verrouiller la base deux fois.
        let _ = crate::repartition::reequilibrage(etat, 50_000, true, Some(plan.into()));
        let reglage = crate::store::PlanVersement {
            montant_cents: 30_000,
            frequence: "mensuel".into(),
            ordre_min_cents: 0,
            tolerance_micro: 10_000,
        };
        crate::versements::apercu(etat, Some(plan.into()), reglage, Vec::new(), false).unwrap();
    }
    crate::reperes::calculer(&etat.db(), Some("3a"), crate::commands::aujourd_hui()).unwrap();
    crate::livrets::tous(etat).unwrap();
}

#[test]
fn les_pages_s_ouvrent_sur_une_base_vide() {
    ouvrir_les_pages(&Etat::pour_test());
}

#[test]
fn les_pages_s_ouvrent_en_mode_demo() {
    let etat = Etat::pour_test();
    // Comme à l'entrée en démo : la base ouverte est remplacée par une base de démo remplie.
    let mut demo = crate::store::Store::en_memoire_demo().unwrap();
    let d = escarcell_core::demo::generer_demo_au(escarcell_core::demo::GRAINE, crate::commands::aujourd_hui());
    crate::demo::remplir(&mut demo, &d).unwrap();
    *etat.db() = demo;
    etat.marquer_demo(true);
    ouvrir_les_pages(&etat);
    // Les données de démo sont bien vues : lignes dans les deux plans, livrets, variation du jour.
    let p = crate::positions::tous_plans(&etat).unwrap();
    assert!(p.lignes.iter().any(|l| l.enveloppe == "PEA") && p.lignes.iter().any(|l| l.enveloppe == "PEA_PME"));
    assert!(p.variation_jour.cents.is_some());
    let r = crate::repartition::globale(&etat, true).unwrap();
    assert!(r.livrets_cents > 0 && r.concentration.is_some());
}

#[test]
#[should_panic(expected = "base déjà verrouillée")]
fn un_double_verrou_echoue_en_test() {
    let etat = Etat::pour_test();
    let _a = etat.db();
    let _b = etat.db();
}
