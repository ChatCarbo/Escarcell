//! Simulation d'un achat et plan de versements (0.6, lot 4). Des calculs au cours du jour, sans aucune
//! écriture ni conseil sur le moment d'acheter ; le plan ne propose jamais de vente (rééquilibrage par les
//! apports). Montants en centimes, cours en millionièmes, poids en millionièmes ; actions entières (pas de
//! fraction de part dans un PEA).

use crate::criteres::LignePortefeuille;
use crate::date::Date;
use crate::price::Price;
use crate::repartition::Frais;
use crate::Money;

/// Coût de `n` actions au cours `c`, en centimes.
fn cout(c: Price, n: i64) -> i64 {
    c.valeur(n.saturating_mul(1_000_000)).cents()
}

/// Nombre d'actions entières achetables avec `montant` centimes (arrondi à l'inférieur).
pub fn actions_pour(montant_cents: i64, c: Price) -> i64 {
    if c.micro() <= 0 || montant_cents <= 0 {
        return 0;
    }
    let mut n = ((montant_cents as i128 * 10_000) / c.micro() as i128) as i64;
    // Arrondi des centimes : on ne dépasse jamais le montant.
    while n > 0 && cout(c, n) > montant_cents {
        n -= 1;
    }
    n
}

/// Proportions entières (millionièmes) qui font exactement 100 %, d'après des valeurs positives : plus fort reste,
/// le premier en cas d'égalité. Vide si le total n'est pas positif. Sert de proposition par défaut au plan (0.8).
pub fn proportions_exactes(valeurs: &[i64]) -> Vec<i64> {
    let total: i128 = valeurs.iter().map(|v| (*v).max(0) as i128).sum();
    if total <= 0 {
        return Vec::new();
    }
    let mut p: Vec<(i64, i128, usize)> = valeurs
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let exact = (*v).max(0) as i128 * 1_000_000;
            ((exact / total) as i64, exact % total, i)
        })
        .collect();
    let mut reste = 1_000_000 - p.iter().map(|x| x.0).sum::<i64>();
    let mut ordre: Vec<usize> = (0..p.len()).collect();
    ordre.sort_by(|&a, &b| p[b].1.cmp(&p[a].1).then(a.cmp(&b)));
    for &i in &ordre {
        if reste <= 0 {
            break;
        }
        p[i].0 += 1;
        reste -= 1;
    }
    p.into_iter().map(|x| x.0).collect()
}

/// Poids de chaque ligne (millionièmes), dans l'ordre.
pub fn poids(lignes: &[LignePortefeuille]) -> Vec<i64> {
    let total: i128 = lignes.iter().map(|l| l.valeur_cents.max(0) as i128).sum();
    lignes
        .iter()
        .map(|l| if total > 0 { ((l.valeur_cents.max(0) as i128 * 1_000_000 + total / 2) / total) as i64 } else { 0 })
        .collect()
}

/// Résultat de la simulation « Si j'achète X € ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationAchat {
    pub actions: i64,
    pub cout_cents: i64,
    /// Montant non dépensé (moins d'une action).
    pub reste_cents: i64,
    /// Lignes après l'achat (la valeur achetée ajoutée ou renforcée), dans l'ordre d'origine, la nouvelle ligne
    /// en dernier.
    pub lignes_apres: Vec<LignePortefeuille>,
}

/// Simule l'achat de `montant` centimes de la valeur `achat` au cours `c`. `existante` : rang de la ligne déjà
/// détenue, s'il y en a une. Rien n'est enregistré.
pub fn simuler_achat(
    lignes: &[LignePortefeuille],
    existante: Option<usize>,
    achat: &LignePortefeuille,
    c: Price,
    montant_cents: i64,
) -> SimulationAchat {
    let actions = actions_pour(montant_cents, c);
    let cout_cents = cout(c, actions);
    let mut apres = lignes.to_vec();
    match existante.filter(|i| *i < apres.len()) {
        Some(i) => apres[i].valeur_cents += cout_cents,
        None if actions > 0 => apres.push(LignePortefeuille { valeur_cents: cout_cents, ..achat.clone() }),
        None => {}
    }
    SimulationAchat { actions, cout_cents, reste_cents: montant_cents - cout_cents, lignes_apres: apres }
}

// ---------- Plan de versements ----------

/// Ligne de la répartition cible : valeur actuelle (0 si elle n'est pas encore détenue), poids cible, cours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LigneCible {
    pub cle: String,
    pub nom: String,
    pub valeur_cents: i64,
    pub cible_micro: i64,
    pub cours: Price,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrdreVersement {
    pub cle: String,
    pub nom: String,
    pub actions: i64,
    pub montant_cents: i64,
    pub poids_avant: i64,
    pub poids_apres: i64,
    pub cible_micro: i64,
    /// Frais de courtage estimés de l'ordre (0.8).
    pub frais_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepartitionVersement {
    /// Une entrée par ligne de la cible (0 action pour une ligne en surpoids ou reportée).
    pub ordres: Vec<OrdreVersement>,
    /// Lignes reportées au versement suivant : leur ordre n'atteignait pas le minimum par ordre.
    pub reportees: Vec<String>,
    pub non_investi_cents: i64,
    /// Plus grand écart restant à la cible, en valeur absolue (millionièmes).
    pub ecart_max_micro: i64,
    /// Total des frais estimés (0.8).
    pub frais_cents: i64,
    /// Ordre (indice dans `ordres`) dont les frais seraient offerts s'il est le premier du mois ; déjà compté dans les
    /// frais.
    pub ordre_gratuit: Option<usize>,
}

/// Contrôle des cibles : somme exactement égale à 100 %, poids positifs, cours connus.
pub fn verifier_cibles(lignes: &[LigneCible]) -> Result<(), String> {
    if lignes.is_empty() {
        return Err("Aucune répartition cible pour cette enveloppe.".into());
    }
    if let Some(l) = lignes.iter().find(|l| l.cible_micro <= 0) {
        return Err(format!("Cible nulle ou négative pour {}.", l.nom));
    }
    let somme: i64 = lignes.iter().map(|l| l.cible_micro).sum();
    if somme != 1_000_000 {
        let pct = format!("{:.2}", somme as f64 / 10_000.0).replace('.', ",");
        return Err(format!("Les cibles font {pct} % au lieu de 100 % : le plan n'est pas calculé."));
    }
    if let Some(l) = lignes.iter().find(|l| l.cours.micro() <= 0) {
        return Err(format!("Cours inconnu pour {} : ouvrez sa fiche pour le récupérer.", l.nom));
    }
    Ok(())
}

/// Montant théorique de chaque ligne active (étapes 1 à 3) : manques d_i = max(0, w_i·T − V_i) avec T total
/// après versement, puis a_i = M·d_i / Σd ; si toutes les lignes actives sont à leur cible ou au-dessus, M est
/// réparti au prorata de leurs cibles.
fn allouer(lignes: &[LigneCible], actives: &[usize], m: i64) -> (Vec<i64>, Vec<i64>) {
    let t: i128 = lignes.iter().map(|l| l.valeur_cents as i128).sum::<i128>() + m as i128;
    let manque: Vec<i64> = lignes
        .iter()
        .map(|l| ((l.cible_micro as i128 * t / 1_000_000) - l.valeur_cents as i128).max(0) as i64)
        .collect();
    let somme_d: i128 = actives.iter().map(|&i| manque[i] as i128).sum();
    let somme_w: i128 = actives.iter().map(|&i| lignes[i].cible_micro as i128).sum();
    let mut a = vec![0i64; lignes.len()];
    for &i in actives {
        a[i] = if somme_d > 0 {
            (m as i128 * manque[i] as i128 / somme_d) as i64
        } else if somme_w > 0 {
            (m as i128 * lignes[i].cible_micro as i128 / somme_w) as i64
        } else {
            0
        };
    }
    (a, manque)
}

/// Répartit un versement de `m` centimes vers la cible, sans vente et sans frais.
pub fn repartir_versement(lignes: &[LigneCible], m: i64, ordre_min_cents: i64) -> Result<RepartitionVersement, String> {
    repartir_avec_frais(lignes, m, ordre_min_cents, &Frais::default())
}

/// Répartit un versement de `m` centimes vers la cible, sans vente, **frais compris** (0.8) : le montant d'un
/// ordre plus ses frais ne dépasse jamais sa part du versement, et le total des ordres et des frais ne dépasse
/// jamais le versement. `ordre_min_cents` : montant minimal d'un ordre (le plus grand de celui du plan et de celui
/// du courtier).
pub fn repartir_avec_frais(
    lignes: &[LigneCible],
    m: i64,
    ordre_min_cents: i64,
    frais: &Frais,
) -> Result<RepartitionVersement, String> {
    verifier_cibles(lignes)?;
    let f = |montant: i64| frais.de(Money::from_cents(montant)).cents();
    // Coût d'un ordre de `n` titres, frais compris.
    let tout = |l: &LigneCible, n: i64| {
        let c = cout(l.cours, n);
        c + f(c)
    };
    // Plus grand nombre de titres dont le coût, frais compris, tient dans `a`.
    let titres_pour = |l: &LigneCible, a: i64| {
        let mut n = actions_pour(a, l.cours);
        while n > 0 && tout(l, n) > a {
            n -= 1;
        }
        n
    };
    if m <= 0 {
        return Err("Montant du versement nul.".into());
    }
    let mut actives: Vec<usize> = (0..lignes.len()).collect();
    let mut reportees: Vec<String> = Vec::new();
    // Étapes 3 à 5 : allocation, actions entières, retrait de la plus petite ligne sous le minimum, jusqu'à
    // stabilité (chaque tour retire une ligne : la boucle s'arrête forcément).
    let (n, manque) = loop {
        let (a, manque) = allouer(lignes, &actives, m);
        let n: Vec<i64> = lignes.iter().zip(&a).map(|(l, &ai)| titres_pour(l, ai)).collect();
        let sous_minimum = actives
            .iter()
            .copied()
            .filter(|&i| a[i] > 0 && ordre_min_cents > 0 && cout(lignes[i].cours, n[i]) < ordre_min_cents)
            .min_by_key(|&i| (cout(lignes[i].cours, n[i]), a[i], i));
        match sous_minimum {
            Some(i) => {
                actives.retain(|&x| x != i);
                reportees.push(lignes[i].cle.clone());
                if actives.is_empty() {
                    break (vec![0; lignes.len()], manque);
                }
            }
            None => break (n, manque),
        }
    };
    let mut n = n;
    let mut reliquat = m - lignes.iter().zip(&n).map(|(l, &k)| tout(l, k)).sum::<i64>();
    // Étape 6 : une action de plus sur la ligne au plus grand manque restant, tant que son cours tient dans le
    // reliquat.
    if !actives.is_empty() {
        loop {
            let restant = |i: usize| manque[i] - cout(lignes[i].cours, n[i]);
            let Some(i) =
                actives.iter().copied().filter(|&i| restant(i) > 0).max_by_key(|&i| (restant(i), std::cmp::Reverse(i)))
            else {
                break;
            };
            let prix = tout(&lignes[i], n[i] + 1) - tout(&lignes[i], n[i]);
            if prix > reliquat {
                break;
            }
            n[i] += 1;
            reliquat -= prix;
        }
    }
    let total_avant: i128 = lignes.iter().map(|l| l.valeur_cents as i128).sum();
    let total_apres: i128 = total_avant + lignes.iter().zip(&n).map(|(l, &k)| cout(l.cours, k) as i128).sum::<i128>();
    let p = |v: i64, t: i128| if t > 0 { ((v as i128 * 1_000_000 + t / 2) / t) as i64 } else { 0 };
    let ordres: Vec<OrdreVersement> = lignes
        .iter()
        .zip(&n)
        .map(|(l, &k)| {
            let montant = cout(l.cours, k);
            OrdreVersement {
                cle: l.cle.clone(),
                nom: l.nom.clone(),
                actions: k,
                montant_cents: montant,
                poids_avant: p(l.valeur_cents, total_avant),
                poids_apres: p(l.valeur_cents + montant, total_apres),
                cible_micro: l.cible_micro,
                frais_cents: f(montant),
            }
        })
        .collect();
    let ecart_max_micro = ordres.iter().map(|o| (o.poids_apres - o.cible_micro).abs()).max().unwrap_or(0);
    let frais_cents = ordres.iter().map(|o| o.frais_cents).sum();
    let montants: Vec<(Money, Money)> = ordres
        .iter()
        .map(|o| {
            if o.actions > 0 {
                (Money::from_cents(o.montant_cents), Money::from_cents(o.frais_cents))
            } else {
                (Money::ZERO, Money::ZERO)
            }
        })
        .collect();
    let ordre_gratuit = frais.bareme.ordre_gratuit(&montants);
    Ok(RepartitionVersement {
        ordres,
        reportees,
        non_investi_cents: reliquat,
        ecart_max_micro,
        frais_cents,
        ordre_gratuit,
    })
}

/// Nombre de versements, à cours constants, pour que chaque ligne soit à moins de `tolerance` de sa cible.
/// `None` si la cible n'est pas atteinte en 600 versements (50 ans de versements mensuels) ou si aucun ordre
/// n'est possible.
pub fn versements_pour_cible(
    lignes: &[LigneCible],
    m: i64,
    ordre_min_cents: i64,
    tolerance_micro: i64,
    frais: &Frais,
) -> Option<u32> {
    let mut l = lignes.to_vec();
    for k in 0..=600u32 {
        let total: i128 = l.iter().map(|x| x.valeur_cents as i128).sum();
        let dans_la_cible = total > 0
            && l.iter().all(|x| {
                let p = (x.valeur_cents as i128 * 1_000_000 / total) as i64;
                (p - x.cible_micro).abs() <= tolerance_micro
            });
        if dans_la_cible {
            return Some(k);
        }
        let r = repartir_avec_frais(&l, m, ordre_min_cents, frais).ok()?;
        if r.non_investi_cents == m {
            return None;
        }
        for (x, o) in l.iter_mut().zip(&r.ordres) {
            x.valeur_cents += o.montant_cents;
        }
    }
    None
}

/// Échéance du plafond de versements au rythme du plan (règle des versements bruts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EcheancePlafond {
    /// Versements encore possibles avant le plafond (le dernier peut être plafonné).
    pub versements: i64,
    /// Date du dernier versement possible.
    pub date: Date,
    /// Montant du dernier versement s'il est plafonné (inférieur au montant du plan).
    pub dernier_plafonne_cents: Option<i64>,
}

/// `reste` : capacité restante sous le plafond ; `periode_mois` : 1 (mensuel) ou 3 (trimestriel). Premier
/// versement à `debut`. `None` si le plafond est déjà atteint.
pub fn echeance_plafond(reste_cents: i64, m: i64, periode_mois: i32, debut: Date) -> Option<EcheancePlafond> {
    if reste_cents <= 0 || m <= 0 {
        return None;
    }
    let versements = (reste_cents + m - 1) / m;
    let dernier = reste_cents - (versements - 1) * m;
    Some(EcheancePlafond {
        versements,
        date: debut.plus_mois(((versements - 1) as i32).saturating_mul(periode_mois)),
        dernier_plafonne_cents: (dernier < m).then_some(dernier),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    fn l(cle: &str, v: i64, cible: i64, cours_euros: i64) -> LigneCible {
        LigneCible {
            cle: cle.into(),
            nom: cle.into(),
            valeur_cents: v,
            cible_micro: cible,
            cours: Price::from_micro(cours_euros * 1_000_000),
        }
    }

    fn actions(r: &RepartitionVersement) -> Vec<i64> {
        r.ordres.iter().map(|o| o.actions).collect()
    }

    #[test]
    fn sans_surpoids_cible_atteinte_exactement() {
        // A 600 €, B 400 € ; cibles 50/50 ; versement 200 € → T = 1 200, manques 0 et 200.
        let c = vec![l("A", 60_000, 500_000, 10), l("B", 40_000, 500_000, 10)];
        let r = repartir_versement(&c, 20_000, 0).unwrap();
        assert_eq!(actions(&r), vec![0, 20]);
        assert_eq!(r.non_investi_cents, 0);
        assert_eq!(r.ordres[1].poids_apres, 500_000);
        assert_eq!(r.ecart_max_micro, 0);
    }

    #[test]
    fn ligne_en_surpoids_ne_recoit_rien_et_cible_non_detenue_part_de_zero() {
        // A en surpoids (800 € pour 30 %), B à 200 € pour 40 %, C non détenue, 30 %.
        let c = vec![l("A", 80_000, 300_000, 10), l("B", 20_000, 400_000, 10), l("C", 0, 300_000, 10)];
        let r = repartir_versement(&c, 30_000, 0).unwrap();
        // T = 1 300 € : manques B 320, C 390 → 300 € répartis 135,21 / 164,79 → 13 et 16 actions ; reliquat
        // 10 € : une action de plus sur C (plus grand manque restant).
        assert_eq!(actions(&r), vec![0, 13, 17]);
        assert_eq!(r.non_investi_cents, 0);
    }

    #[test]
    fn cibles_refusees() {
        let c = vec![l("A", 0, 500_000, 10), l("B", 0, 400_000, 10)];
        assert!(repartir_versement(&c, 10_000, 0).unwrap_err().contains("90,00 %"));
        assert!(repartir_versement(&[], 10_000, 0).is_err());
        let sans_cours = vec![l("A", 0, 1_000_000, 0)];
        assert!(repartir_versement(&sans_cours, 10_000, 0).unwrap_err().contains("Cours inconnu"));
    }

    #[test]
    fn actions_entieres_et_reliquat() {
        // Une ligne à 33 € : 100 € → 3 actions (99 €), 1 € non investi.
        let c = vec![l("A", 0, 1_000_000, 33)];
        let r = repartir_versement(&c, 10_000, 0).unwrap();
        assert_eq!((r.ordres[0].actions, r.ordres[0].montant_cents, r.non_investi_cents), (3, 9_900, 100));
        assert_eq!(actions_pour(9_899, Price::from_micro(33_000_000)), 2);
        assert_eq!(actions_pour(10_000, Price::from_micro(1_200)), 83_333); // 0,0012 €
    }

    #[test]
    fn report_sous_le_minimum_et_redistribution() {
        // B ne recevrait que 30 € (minimum 50 €) : reporté, son montant va à A.
        let c = vec![l("A", 0, 900_000, 1), l("B", 0, 100_000, 1)];
        let r = repartir_versement(&c, 30_000, 5_000).unwrap();
        assert_eq!(r.reportees, vec!["B".to_string()]);
        assert_eq!(actions(&r), vec![300, 0]);
        assert_eq!(r.non_investi_cents, 0);
    }

    #[test]
    fn report_en_cascade_et_tout_reporte() {
        // Cibles 70/20/10 sur 100 €, minimum 25 € : C (10 €) reporté, puis B (22,22 €) reporté, A prend tout.
        let c = vec![l("A", 0, 700_000, 1), l("B", 0, 200_000, 1), l("C", 0, 100_000, 1)];
        let r = repartir_versement(&c, 10_000, 2_500).unwrap();
        assert_eq!(r.reportees, vec!["C".to_string(), "B".to_string()]);
        assert_eq!(actions(&r), vec![100, 0, 0]);
        // Résultat stable : même calcul, même résultat.
        assert_eq!(repartir_versement(&c, 10_000, 2_500).unwrap(), r);
        // Toutes les lignes sous le minimum : aucun ordre, versement entier non investi.
        let r = repartir_versement(&c, 10_000, 20_000).unwrap();
        assert_eq!(actions(&r), vec![0, 0, 0]);
        assert_eq!(r.non_investi_cents, 10_000);
        assert_eq!(r.reportees.len(), 3);
    }

    #[test]
    fn lignes_restantes_a_leur_cible_reparties_au_prorata() {
        // A et B exactement à leur cible (50/50) : le versement est réparti au prorata des cibles.
        let c = vec![l("A", 50_000, 500_000, 1), l("B", 50_000, 500_000, 1)];
        let r = repartir_versement(&c, 10_000, 0).unwrap();
        assert_eq!(actions(&r), vec![50, 50]);
        // A en surpoids, B en retard : tout va à B (10 € ≥ minimum de 9 €).
        let c = vec![l("A", 90_000, 500_000, 1), l("B", 10_000, 500_000, 1)];
        assert_eq!(actions(&repartir_versement(&c, 1_000, 900).unwrap()), vec![0, 10]);
        // Minimum de 20 € : B est reporté ; A, seule restante et en surpoids, reçoit le versement au prorata de
        // sa cible (10 €), sous le minimum à son tour : aucun ordre.
        let r = repartir_versement(&c, 1_000, 2_000).unwrap();
        assert_eq!(r.reportees, vec!["B".to_string(), "A".to_string()]);
        assert_eq!(actions(&r), vec![0, 0]);
        assert_eq!(r.non_investi_cents, 1_000);
    }

    #[test]
    fn projection_et_plafond() {
        let c = vec![l("A", 90_000, 500_000, 1), l("B", 10_000, 500_000, 1)];
        // 100 € par versement vers B : 800 € de retard → 8 versements (tolérance 1 point).
        let sans = Frais::default();
        assert_eq!(versements_pour_cible(&c, 10_000, 0, 10_000, &sans), Some(8));
        assert_eq!(versements_pour_cible(&[l("A", 10_000, 1_000_000, 1)], 10_000, 0, 10_000, &sans), Some(0));
        assert_eq!(versements_pour_cible(&c, 10_000, 1_000_000, 10_000, &sans), None);
        // 1 000 € restants, 300 € par mois depuis le 15/01/2027 : 4 versements, le dernier plafonné à 100 €.
        let e = echeance_plafond(100_000, 30_000, 1, d("2027-01-15")).unwrap();
        assert_eq!((e.versements, e.date, e.dernier_plafonne_cents), (4, d("2027-04-15"), Some(10_000)));
        let e = echeance_plafond(90_000, 30_000, 3, d("2027-01-31")).unwrap();
        assert_eq!((e.versements, e.date, e.dernier_plafonne_cents), (3, d("2027-07-31"), None));
        assert_eq!(echeance_plafond(0, 30_000, 1, d("2027-01-15")), None);
        assert_eq!(d("2027-01-31").plus_mois(1), d("2027-02-28"));
        assert_eq!(d("2027-11-30").plus_mois(3), d("2028-02-29"));
    }

    /// Frais de courtage compris (0.8) : jamais plus que le versement, frais compris ; ordre gratuit du mois signalé.
    #[test]
    fn versement_frais_compris() {
        use crate::courtage::formule;
        let pea = |code: &str| Frais { bareme: formule(code).unwrap().bareme, plafond_legal: true };
        // 500 € dans une seule ligne à 10 € chez Fortuneo Starter (0,35 %) : 49 titres (490 € + 1,72 € de frais) ;
        // 50 titres coûteraient 500 € + 1,75 €.
        let c = vec![l("A", 0, 1_000_000, 10)];
        let r = repartir_avec_frais(&c, 50_000, 0, &pea("fortuneo_starter")).unwrap();
        assert_eq!((r.ordres[0].actions, r.ordres[0].frais_cents, r.frais_cents), (49, 172, 172));
        assert_eq!(r.non_investi_cents, 50_000 - 49_000 - 172);
        assert_eq!(r.ordre_gratuit, Some(0), "un ordre de 490 € serait gratuit en premier du mois");
        // Bourse Direct : 0,99 € par ordre jusqu'à 500 €, ramené à 0,50 % (plafond légal).
        let c = vec![l("A", 0, 500_000, 10), l("B", 0, 500_000, 10)];
        let r = repartir_avec_frais(&c, 20_000, 0, &pea("bourse_direct")).unwrap();
        // 100 € chacune : 9 titres (90 € + 0,45 €) ; le reliquat (19,10 €) paie un 10e titre de A (10 € + 0,05 € de
        // frais en plus).
        assert_eq!(actions(&r), vec![10, 9]);
        assert_eq!(r.frais_cents, 95);
        assert_eq!(r.ordre_gratuit, None);
        // Propriété : ordres + frais + non investi = versement, quel que soit le courtier.
        for code in [
            "fortuneo_starter",
            "fortuneo_progress",
            "bourse_direct",
            "boursobank_decouverte",
            "saxo_classic",
            "trade_republic",
        ] {
            for m in [5_000, 19_900, 50_000, 123_456, 1_000_000] {
                let c = vec![l("A", 30_000, 600_000, 37), l("B", 0, 300_000, 112), l("C", 10_000, 100_000, 5)];
                let r = repartir_avec_frais(&c, m, 0, &pea(code)).unwrap();
                let ordres: i64 = r.ordres.iter().map(|o| o.montant_cents).sum();
                assert_eq!(ordres + r.frais_cents + r.non_investi_cents, m, "{code} {m}");
                assert!(r.non_investi_cents >= 0, "{code} {m}");
            }
        }
    }

    #[test]
    fn proportions_par_defaut() {
        assert_eq!(proportions_exactes(&[1, 1, 1]), vec![333_334, 333_333, 333_333]);
        assert_eq!(proportions_exactes(&[60_000, 40_000]), vec![600_000, 400_000]);
        assert_eq!(proportions_exactes(&[0, 0]), Vec::<i64>::new());
        assert_eq!(proportions_exactes(&[5, 0, -3]).iter().sum::<i64>(), 1_000_000);
    }

    #[test]
    fn simulation_d_un_achat() {
        let lignes = vec![
            LignePortefeuille { nom: "A".into(), valeur_cents: 60_000, secteur: None, pays: None },
            LignePortefeuille { nom: "B".into(), valeur_cents: 40_000, secteur: None, pays: None },
        ];
        let nouvelle = LignePortefeuille { nom: "C".into(), valeur_cents: 0, secteur: None, pays: None };
        let s = simuler_achat(&lignes, None, &nouvelle, Price::from_micro(30_000_000), 10_000);
        assert_eq!((s.actions, s.cout_cents, s.reste_cents), (3, 9_000, 1_000));
        assert_eq!(poids(&s.lignes_apres), vec![550_459, 366_972, 82_569]);
        // Renforcement d'une ligne existante.
        let s = simuler_achat(&lignes, Some(1), &nouvelle, Price::from_micro(10_000_000), 10_000);
        assert_eq!(s.lignes_apres.len(), 2);
        assert_eq!(s.lignes_apres[1].valeur_cents, 50_000);
        // Montant inférieur au cours : aucune action, rien d'ajouté.
        let s = simuler_achat(&lignes, None, &nouvelle, Price::from_micro(300_000_000), 10_000);
        assert_eq!((s.actions, s.lignes_apres.len()), (0, 2));
    }
}
