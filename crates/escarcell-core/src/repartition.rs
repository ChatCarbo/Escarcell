//! Répartition du PEA selon un axe (classe d'actifs, secteur, pays, ligne) et rééquilibrage vers une
//! allocation cible.
//!
//! Chaque titre est ventilé entre des catégories (une action : 100 % dans son secteur ; un ETF : la
//! ventilation saisie, le reste « non ventilé »). Le rééquilibrage propose des achats (et, en option, des
//! ventes) en nombre entier de titres, frais de courtage estimés inclus. C'est un calcul d'aide à la
//! décision, pas un conseil : aucun ordre n'est transmis.
//!
//! Méthode : pas à pas, on achète un titre de la ligne qui réduit le plus l'écart à la cible (somme des
//! carrés des écarts, en euros, sur la valeur finale du plan), tant qu'il reste de quoi payer le titre et
//! le supplément de frais et qu'un achat réduit encore l'écart. Les calculs sont faits en entiers exacts.

use crate::courtage::Bareme;
use crate::{Money, Rate};

const UN: i64 = 1_000_000;
/// Garde-fou : nombre maximal de titres achetés ou vendus en une proposition.
const PAS_MAX: usize = 200_000;

/// Un titre du PEA vu sous un axe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Titre {
    /// Valeur actuelle de la ligne.
    pub valeur: Money,
    /// Prix d'un titre (dernier cours).
    pub prix: Money,
    /// Nombre de titres détenus (entier : on ne vend que des titres entiers).
    pub quantite: i64,
    /// Ventilation : (catégorie, part). Les parts sont positives et font exactement 100 %.
    pub parts: Vec<(String, Rate)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurRepartition {
    /// Une ventilation ne fait pas 100 %, ou contient une part négative.
    VentilationInvalide,
    /// La cible ne fait pas 100 %, contient une part négative ou une catégorie en double.
    CibleInvalide,
    MontantInvalide,
    FraisInvalides,
}

impl std::fmt::Display for ErreurRepartition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErreurRepartition::VentilationInvalide => "La ventilation d'un titre doit faire 100 %.",
            ErreurRepartition::CibleInvalide => {
                "L'allocation cible doit faire 100 %, sans part négative ni catégorie en double."
            }
            ErreurRepartition::MontantInvalide => "Le montant à investir ne peut pas être négatif.",
            ErreurRepartition::FraisInvalides => "Les frais de courtage ne peuvent pas être négatifs.",
        })
    }
}

fn verifier_parts(parts: &[(String, Rate)], erreur: ErreurRepartition) -> Result<(), ErreurRepartition> {
    let mut somme = 0i64;
    for (i, (c, p)) in parts.iter().enumerate() {
        if p.micro() < 0 || parts[..i].iter().any(|(d, _)| d == c) {
            return Err(erreur);
        }
        somme += p.micro();
    }
    if somme == UN {
        Ok(())
    } else {
        Err(erreur)
    }
}

/// Valeur par catégorie, dans l'ordre d'apparition. Les montants sont arrondis au centime par la méthode
/// du plus fort reste, titre par titre : la somme d'un titre est exactement sa valeur.
pub fn repartir(titres: &[Titre]) -> Result<Vec<(String, Money)>, ErreurRepartition> {
    let mut res: Vec<(String, Money)> = Vec::new();
    for t in titres {
        verifier_parts(&t.parts, ErreurRepartition::VentilationInvalide)?;
        let v = t.valeur.cents() as i128;
        let mut montants: Vec<(i64, i128, usize)> = t
            .parts
            .iter()
            .enumerate()
            .map(|(i, (_, p))| {
                let exact = v * p.micro() as i128;
                ((exact.div_euclid(UN as i128)) as i64, exact.rem_euclid(UN as i128), i)
            })
            .collect();
        let mut reste = t.valeur.cents() - montants.iter().map(|m| m.0).sum::<i64>();
        let mut ordre: Vec<usize> = (0..montants.len()).collect();
        ordre.sort_by(|&a, &b| montants[b].1.cmp(&montants[a].1).then(a.cmp(&b)));
        for &i in &ordre {
            if reste <= 0 {
                break;
            }
            montants[i].0 += 1;
            reste -= 1;
        }
        for (m, _, i) in montants {
            let c = &t.parts[i].0;
            match res.iter_mut().find(|(d, _)| d == c) {
                Some(e) => e.1 += Money::from_cents(m),
                None => res.push((c.clone(), Money::from_cents(m))),
            }
        }
    }
    Ok(res)
}

/// Frais de courtage estimés d'un ordre : barème de la formule du courtier (0.8), avec le plafond légal sur le PEA
/// et le PEA-PME. Sans tranche (valeur par défaut) : aucun frais.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frais {
    pub bareme: Bareme,
    pub plafond_legal: bool,
}

impl Frais {
    /// Réglage de la 0.4 à la 0.7.5 : le plus grand d'un minimum et d'un pourcentage de l'ordre.
    pub fn simple(minimum: Money, taux: Rate) -> Self {
        Frais { bareme: Bareme::ancien(minimum, taux), plafond_legal: false }
    }

    pub fn de(&self, montant: Money) -> Money {
        self.bareme.frais(montant, self.plafond_legal)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ecart {
    pub categorie: String,
    pub valeur: Money,
    pub part: Rate,
    pub cible: Rate,
    /// Part − cible, en millionièmes (10 000 = 1 point).
    pub ecart: i64,
    pub hors_tolerance: bool,
}

/// Écart de chaque catégorie à la cible : catégories de la cible d'abord, puis les autres (cible 0 %).
/// `neutres` : catégories hors cible et hors calcul (« inconnu », « non ventilé ») ; les parts se calculent sur le
/// reste.
pub fn ecarts(
    repartition: &[(String, Money)],
    cible: &[(String, Rate)],
    tolerance: Rate,
    neutres: &[&str],
) -> Result<Vec<Ecart>, ErreurRepartition> {
    verifier_parts(cible, ErreurRepartition::CibleInvalide)?;
    let neutre = |c: &str| neutres.contains(&c);
    let total: i64 = repartition.iter().filter(|r| !neutre(&r.0)).map(|r| r.1.cents()).sum();
    let mut noms: Vec<&String> = cible.iter().map(|c| &c.0).collect();
    for (c, _) in repartition {
        if !noms.contains(&c) && !neutre(c) {
            noms.push(c);
        }
    }
    Ok(noms
        .into_iter()
        .map(|c| {
            let valeur = repartition.iter().filter(|r| &r.0 == c).map(|r| r.1).sum::<Money>();
            let part = if total > 0 { crate::div_round(valeur.cents() as i128 * UN as i128, total as i128) } else { 0 };
            let cible = cible.iter().find(|x| &x.0 == c).map(|x| x.1).unwrap_or(Rate::ZERO);
            let ecart = part - cible.micro();
            Ecart {
                categorie: c.clone(),
                valeur,
                part: Rate::from_micro(part),
                cible,
                ecart,
                hors_tolerance: ecart.abs() > tolerance.micro(),
            }
        })
        .collect())
}

/// Un ordre proposé sur un titre (indice dans la liste fournie).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ordre {
    pub titre: usize,
    /// Nombre de titres : positif pour un achat, négatif pour une vente.
    pub quantite: i64,
    /// Montant de l'ordre, hors frais (positif).
    pub montant: Money,
    pub frais: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposition {
    pub ordres: Vec<Ordre>,
    pub achats: Money,
    pub ventes: Money,
    pub frais: Money,
    /// Montant non investi : versement + ventes − achats − frais.
    pub reste: Money,
    /// Catégories de la cible qu'aucune ligne détenue ne permet d'acheter.
    pub sans_titre: Vec<String>,
    /// Répartition après les ordres.
    pub repartition_apres: Vec<(String, Money)>,
    /// Titres écartés parce que leur ordre n'atteignait pas le montant minimal d'un ordre chez le courtier.
    pub exclus_minimum: Vec<usize>,
    /// Ordre (indice dans `ordres`) qui serait gratuit s'il est le premier du mois (formule avec ordre gratuit). Les
    /// totaux sont calculés sans cette gratuité.
    pub ordre_gratuit: Option<usize>,
}

/// Propose les ordres qui rapprochent le plan de la cible, pour un versement de `montant`.
/// `neutres` : catégories hors cible et hors calcul (« inconnu », « non ventilé ») : la part d'un titre dans ces
/// catégories n'entre pas dans l'écart (un ETF non ventilé n'est ni acheté ni vendu pour le rééquilibrage).
/// `avec_ventes` : vend d'abord des titres des catégories en excès au-delà de la tolérance, jusqu'à les
/// ramener dans la tolérance ; le produit des ventes s'ajoute au versement.
/// `frais` : barème du courtier. Un ordre sous le montant minimal du courtier n'est pas proposé : sa ligne est écartée
/// (la plus petite d'abord) et le calcul refait sans elle.
pub fn proposer(
    titres: &[Titre],
    cible: &[(String, Rate)],
    tolerance: Rate,
    montant: Money,
    frais: Frais,
    avec_ventes: bool,
    neutres: &[&str],
) -> Result<Proposition, ErreurRepartition> {
    verifier_parts(cible, ErreurRepartition::CibleInvalide)?;
    for t in titres {
        verifier_parts(&t.parts, ErreurRepartition::VentilationInvalide)?;
    }
    if montant.cents() < 0 {
        return Err(ErreurRepartition::MontantInvalide);
    }
    if !frais.bareme.tranches.is_empty() && frais.bareme.valider().is_err() {
        return Err(ErreurRepartition::FraisInvalides);
    }
    let minimum = frais.bareme.ordre_minimum.cents();
    let mut exclus = vec![false; titres.len()];
    loop {
        let mut p = calculer(titres, cible, tolerance, montant, &frais, avec_ventes, neutres, &exclus)?;
        let sous = p.ordres.iter().filter(|o| o.montant.cents() < minimum).min_by_key(|o| (o.montant.cents(), o.titre));
        if let Some(o) = sous {
            exclus[o.titre] = true;
            continue;
        }
        p.exclus_minimum = (0..titres.len()).filter(|k| exclus[*k]).collect();
        let montants: Vec<(Money, Money)> = p.ordres.iter().map(|o| (o.montant, o.frais)).collect();
        p.ordre_gratuit = frais.bareme.ordre_gratuit(&montants);
        return Ok(p);
    }
}

#[allow(clippy::too_many_arguments)]
fn calculer(
    titres: &[Titre],
    cible: &[(String, Rate)],
    tolerance: Rate,
    montant: Money,
    frais: &Frais,
    avec_ventes: bool,
    neutres: &[&str],
    exclus: &[bool],
) -> Result<Proposition, ErreurRepartition> {
    // Catégories : celles de la cible puis celles des titres. Valeurs en centimes × millionièmes.
    let mut cats: Vec<String> = cible.iter().map(|c| c.0.clone()).collect();
    for t in titres {
        for (c, _) in &t.parts {
            if !cats.contains(c) {
                cats.push(c.clone());
            }
        }
    }
    let idx = |c: &str| cats.iter().position(|x| x == c).expect("catégorie connue");
    let objectifs: Vec<i128> =
        cats.iter().map(|c| cible.iter().find(|x| &x.0 == c).map(|x| x.1.micro()).unwrap_or(0) as i128).collect();
    let mut cur = vec![0i128; cats.len()];
    // Contribution d'un titre de chaque ligne à chaque catégorie.
    let mut unit: Vec<Vec<(usize, i128)>> = Vec::with_capacity(titres.len());
    for t in titres {
        let mut u = Vec::new();
        for (c, p) in &t.parts {
            let i = idx(c);
            cur[i] += t.valeur.cents() as i128 * p.micro() as i128;
            u.push((i, t.prix.cents() as i128 * p.micro() as i128));
        }
        unit.push(u);
    }
    let neutre: Vec<bool> = cats.iter().map(|c| neutres.contains(&c.as_str())).collect();
    // Valeur finale classée : part classée des titres + versement.
    let total_final = cats.iter().zip(&neutre).zip(&cur).filter(|((_, n), _)| !**n).map(|(_, v)| *v).sum::<i128>()
        / UN as i128
        + montant.cents() as i128;
    let vise: Vec<i128> = objectifs.iter().map(|o| o * total_final).collect();
    let sans_titre: Vec<String> = cible
        .iter()
        .filter(|(c, p)| {
            p.micro() > 0
                && !titres
                    .iter()
                    .zip(&unit)
                    .any(|(t, u)| t.prix.cents() > 0 && u.iter().any(|(i, v)| cats[*i] == *c && *v > 0))
        })
        .map(|c| c.0.clone())
        .collect();

    // Variation de la somme des carrés des écarts si l'on ajoute `signe` titre de la ligne `k`.
    let gain = |cur: &[i128], k: usize, signe: i128| -> i128 {
        unit[k]
            .iter()
            .filter(|(i, _)| !neutre[*i])
            .map(|&(i, v)| {
                let d = cur[i] - vise[i];
                let n = d + signe * v;
                (d / UN as i128).pow(2) - (n / UN as i128).pow(2)
            })
            .sum()
    };
    let mut quantites = vec![0i64; titres.len()];
    let frais_de = |q: i64, k: usize| frais.de(Money::from_cents(q.abs() * titres[k].prix.cents()));
    let mut caisse = montant.cents() as i128;

    if avec_ventes {
        let tol = tolerance.micro() as i128;
        for _ in 0..PAS_MAX {
            // Catégories en excès au-delà de la tolérance, d'après la valeur finale visée.
            let exces: Vec<bool> =
                (0..cats.len()).map(|i| !neutre[i] && cur[i] - vise[i] > tol * total_final).collect();
            let mut meilleur: Option<(usize, i128)> = None;
            for k in 0..titres.len() {
                if titres[k].prix.cents() <= 0
                    || exclus[k]
                    || quantites[k] > 0
                    || titres[k].quantite + quantites[k] <= 0
                    || !unit[k].iter().any(|(i, v)| *v > 0 && exces[*i])
                {
                    continue;
                }
                let g = gain(&cur, k, -1);
                if g > 0 && meilleur.map_or(true, |(_, b)| g > b) {
                    meilleur = Some((k, g));
                }
            }
            let Some((k, _)) = meilleur else { break };
            let df = frais_de(quantites[k] - 1, k).cents() - frais_de(quantites[k], k).cents();
            quantites[k] -= 1;
            caisse += titres[k].prix.cents() as i128 - df as i128;
            for &(i, v) in &unit[k] {
                cur[i] -= v;
            }
        }
    }

    for _ in 0..PAS_MAX {
        let mut meilleur: Option<(usize, i128)> = None;
        for k in 0..titres.len() {
            if titres[k].prix.cents() <= 0 || exclus[k] || quantites[k] < 0 {
                continue;
            }
            let df = frais_de(quantites[k] + 1, k).cents() - frais_de(quantites[k], k).cents();
            if (titres[k].prix.cents() + df) as i128 > caisse {
                continue;
            }
            let g = gain(&cur, k, 1);
            if g > 0 && meilleur.map_or(true, |(_, b)| g > b) {
                meilleur = Some((k, g));
            }
        }
        let Some((k, _)) = meilleur else { break };
        let df = frais_de(quantites[k] + 1, k).cents() - frais_de(quantites[k], k).cents();
        quantites[k] += 1;
        caisse -= (titres[k].prix.cents() + df) as i128;
        for &(i, v) in &unit[k] {
            cur[i] += v;
        }
    }

    let ordres: Vec<Ordre> = quantites
        .iter()
        .enumerate()
        .filter(|(_, q)| **q != 0)
        .map(|(k, &q)| Ordre {
            titre: k,
            quantite: q,
            montant: Money::from_cents(q.abs() * titres[k].prix.cents()),
            frais: frais_de(q, k),
        })
        .collect();
    let achats: Money = ordres.iter().filter(|o| o.quantite > 0).map(|o| o.montant).sum();
    let ventes: Money = ordres.iter().filter(|o| o.quantite < 0).map(|o| o.montant).sum();
    let total_frais: Money = ordres.iter().map(|o| o.frais).sum();
    let apres: Vec<Titre> = titres
        .iter()
        .zip(&quantites)
        .map(|(t, &q)| Titre { valeur: Money::from_cents(t.valeur.cents() + q * t.prix.cents()), ..t.clone() })
        .collect();
    Ok(Proposition {
        reste: Money::from_cents(montant.cents() + ventes.cents() - achats.cents() - total_frais.cents()),
        ordres,
        achats,
        ventes,
        frais: total_frais,
        sans_titre,
        repartition_apres: repartir(&apres)?,
        exclus_minimum: Vec::new(),
        ordre_gratuit: None,
    })
}

/// Concentration d'un ensemble de valeurs (0.7.5) : des faits, pas un verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Concentration {
    /// Part de la plus grande valeur dans le total.
    pub premiere: Rate,
    /// Part des 5 plus grandes (toutes s'il y en a moins).
    pub cinq_premieres: Rate,
    /// Nombre minimal de valeurs, des plus grandes aux plus petites, qui font au moins la moitié du total.
    pub pour_moitie: usize,
    /// Nombre de valeurs non nulles.
    pub nombre: usize,
}

/// Concentration de valeurs (par exemple par entreprise). `None` si le total n'est pas positif. Parts tronquées au
/// millionième : elles ne dépassent jamais la réalité.
pub fn concentration(valeurs: &[Money]) -> Option<Concentration> {
    let mut v: Vec<i64> = valeurs.iter().map(|m| m.cents()).filter(|c| *c > 0).collect();
    let total: i64 = v.iter().sum();
    if total <= 0 {
        return None;
    }
    v.sort_unstable_by(|a, b| b.cmp(a));
    let part = |x: i64| Rate::from_micro((x as i128 * UN as i128 / total as i128) as i64);
    let mut cumul = 0i64;
    let mut pour_moitie = v.len();
    for (i, x) in v.iter().enumerate() {
        cumul += x;
        if cumul as i128 * 2 >= total as i128 {
            pour_moitie = i + 1;
            break;
        }
    }
    Some(Concentration {
        premiere: part(v[0]),
        cinq_premieres: part(v.iter().take(5).sum()),
        pour_moitie,
        nombre: v.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(euros: i64) -> Money {
        Money::from_euros(euros)
    }

    fn p(pct: i64) -> Rate {
        Rate::from_micro(pct * 10_000)
    }

    fn titre(valeur: i64, prix: i64, parts: &[(&str, i64)]) -> Titre {
        Titre {
            valeur: e(valeur),
            prix: e(prix),
            quantite: valeur / prix,
            parts: parts.iter().map(|(c, x)| (c.to_string(), p(*x))).collect(),
        }
    }

    fn cible(c: &[(&str, i64)]) -> Vec<(String, Rate)> {
        c.iter().map(|(n, x)| (n.to_string(), p(*x))).collect()
    }

    #[test]
    fn repartition_et_arrondi() {
        // 100,00 € ventilés en trois tiers : 33,34 + 33,33 + 33,33 (plus fort reste, premier d'abord).
        let t = Titre {
            valeur: e(100),
            prix: e(10),
            quantite: 10,
            parts: vec![
                ("A".into(), Rate::from_micro(333_334)),
                ("B".into(), Rate::from_micro(333_333)),
                ("C".into(), Rate::from_micro(333_333)),
            ],
        };
        let r = repartir(&[t, titre(50, 5, &[("B", 100)])]).unwrap();
        assert_eq!(
            r,
            vec![
                ("A".into(), Money::from_cents(3_334)),
                ("B".into(), Money::from_cents(8_333)),
                ("C".into(), Money::from_cents(3_333))
            ]
        );
        assert_eq!(repartir(&[titre(10, 1, &[("A", 60)])]), Err(ErreurRepartition::VentilationInvalide));
    }

    #[test]
    fn ecarts_et_tolerance() {
        let r = vec![("ETF".to_string(), e(7_000)), ("Actions".to_string(), e(3_000))];
        let x = ecarts(&r, &cible(&[("ETF", 80), ("Actions", 20)]), p(5), &[]).unwrap();
        assert_eq!((x[0].ecart, x[0].hors_tolerance), (-100_000, true));
        assert_eq!((x[1].ecart, x[1].hors_tolerance), (100_000, true));
        let x = ecarts(&r, &cible(&[("ETF", 72), ("Actions", 28)]), p(5), &[]).unwrap();
        assert!(!x[0].hors_tolerance, "2 points d'écart : dans la tolérance");
        // Catégorie détenue hors cible : cible 0 %.
        let x = ecarts(&r, &cible(&[("ETF", 100)]), p(5), &[]).unwrap();
        assert_eq!((x[1].categorie.as_str(), x[1].cible, x[1].ecart), ("Actions", Rate::ZERO, 300_000));
        assert_eq!(ecarts(&r, &cible(&[("ETF", 90)]), p(5), &[]), Err(ErreurRepartition::CibleInvalide));
        assert_eq!(ecarts(&r, &cible(&[("ETF", 50), ("ETF", 50)]), p(5), &[]), Err(ErreurRepartition::CibleInvalide));
    }

    #[test]
    fn frais() {
        let f = Frais::simple(Money::from_cents(199), Rate::from_micro(5_000));
        assert_eq!(f.de(Money::ZERO), Money::ZERO);
        assert_eq!(f.de(e(100)), Money::from_cents(199), "minimum");
        assert_eq!(f.de(e(1_000)), Money::from_cents(500), "0,5 %");
    }

    /// Cas calculé à la main : 7 000 € d'ETF (titre à 100 €), 3 000 € d'actions (titre à 50 €), cible 50/50,
    /// versement de 2 000 € sans frais : le total final est 12 000 €, il faudrait 6 000 € d'actions, on
    /// achète donc 40 actions (2 000 €) et aucun ETF.
    #[test]
    fn achats_sans_vente() {
        let t = vec![titre(7_000, 100, &[("ETF", 100)]), titre(3_000, 50, &[("Actions", 100)])];
        let r = proposer(&t, &cible(&[("ETF", 50), ("Actions", 50)]), p(5), e(2_000), Frais::default(), false, &[])
            .unwrap();
        assert_eq!(r.ordres, vec![Ordre { titre: 1, quantite: 40, montant: e(2_000), frais: Money::ZERO }]);
        assert_eq!(r.reste, Money::ZERO);
        // Avec 10 € de frais fixes : 39 actions (1 950 € + 10 € de frais), reste 40 €.
        let f = Frais::simple(e(10), Rate::ZERO);
        let r = proposer(&t, &cible(&[("ETF", 50), ("Actions", 50)]), p(5), e(2_000), f, false, &[]).unwrap();
        assert_eq!((r.ordres[0].quantite, r.frais, r.reste), (39, e(10), e(40)));
    }

    #[test]
    fn achat_reparti_quand_la_cible_est_atteinte() {
        // Déjà à la cible 50/50 : 1 000 € de versement → 5 titres de chaque côté (à 100 €).
        let t = vec![titre(5_000, 100, &[("A", 100)]), titre(5_000, 100, &[("B", 100)])];
        let r = proposer(&t, &cible(&[("A", 50), ("B", 50)]), p(5), e(1_000), Frais::default(), false, &[]).unwrap();
        let q: Vec<i64> = r.ordres.iter().map(|o| o.quantite).collect();
        assert_eq!(q, vec![5, 5]);
    }

    #[test]
    fn ventes_si_demandees() {
        // 9 000 € de A, 1 000 € de B, cible 50/50, tolérance 5 points, aucun versement : sans vente, rien ;
        // avec ventes, A est vendu jusqu'à revenir dans la tolérance (55 % : 35 titres), et le produit
        // achète 35 B.
        let t = vec![titre(9_000, 100, &[("A", 100)]), titre(1_000, 100, &[("B", 100)])];
        let c = cible(&[("A", 50), ("B", 50)]);
        assert!(proposer(&t, &c, p(5), Money::ZERO, Frais::default(), false, &[]).unwrap().ordres.is_empty());
        let r = proposer(&t, &c, p(5), Money::ZERO, Frais::default(), true, &[]).unwrap();
        let q: Vec<i64> = r.ordres.iter().map(|o| o.quantite).collect();
        assert_eq!(q, vec![-35, 35]);
        assert_eq!((r.ventes, r.achats, r.reste), (e(3_500), e(3_500), Money::ZERO));
        // Tolérance nulle : retour exact à 50/50.
        let r = proposer(&t, &c, Rate::ZERO, Money::ZERO, Frais::default(), true, &[]).unwrap();
        assert_eq!(r.ordres.iter().map(|o| o.quantite).collect::<Vec<_>>(), vec![-40, 40]);
        // On ne vend jamais plus que la quantité détenue.
        let mut peu = t.clone();
        peu[0].quantite = 3;
        let r = proposer(&peu, &c, p(5), Money::ZERO, Frais::default(), true, &[]).unwrap();
        assert_eq!(r.ordres[0].quantite, -3);
    }

    #[test]
    fn categorie_sans_titre_et_etf_ventile() {
        // Cible « Santé » sans aucune ligne de santé : signalée, l'argent va au reste des catégories.
        let t = vec![titre(1_000, 10, &[("US", 70), ("Europe", 30)])];
        let r = proposer(
            &t,
            &cible(&[("US", 40), ("Europe", 40), ("Japon", 20)]),
            p(5),
            e(100),
            Frais::default(),
            false,
            &[],
        )
        .unwrap();
        assert_eq!(r.sans_titre, vec!["Japon".to_string()]);
        assert!(r.ordres.iter().all(|o| o.quantite > 0));
    }

    /// Propriétés sur des portefeuilles générés : jamais plus d'achats que le versement plus les ventes,
    /// jamais de vente au-delà de la quantité détenue, reste ≥ 0, aucune vente sans l'option.
    #[test]
    fn proprietes() {
        let mut x: u64 = 0x0005_EA7E_7A17;
        let mut alea = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let noms = ["A", "B", "C", "D"];
        for _ in 0..300 {
            let n = 1 + alea(5) as usize;
            let t: Vec<Titre> = (0..n)
                .map(|_| {
                    let prix = 1 + alea(500) as i64;
                    let q = alea(200) as i64;
                    Titre {
                        valeur: e(prix * q),
                        prix: e(prix),
                        quantite: q,
                        parts: vec![(noms[alea(4) as usize].to_string(), p(100))],
                    }
                })
                .collect();
            let a = alea(101) as i64;
            let c = cible(&[("A", a), ("B", 100 - a)]);
            let montant = e(alea(5_000) as i64);
            let f = Frais::simple(Money::from_cents(alea(500) as i64), Rate::from_micro(alea(10_000) as i64));
            for avec in [false, true] {
                let r = proposer(&t, &c, p(5), montant, f.clone(), avec, &[]).unwrap();
                assert!(r.reste.cents() >= 0);
                assert_eq!(r.reste.cents(), montant.cents() + r.ventes.cents() - r.achats.cents() - r.frais.cents());
                for o in &r.ordres {
                    assert!(o.quantite > 0 || -o.quantite <= t[o.titre].quantite);
                }
                if !avec {
                    assert!(r.ordres.iter().all(|o| o.quantite > 0));
                }
            }
        }
    }

    /// Catégorie neutre (« Non ventilé ») : hors écart, et un ETF entièrement non ventilé n'est ni acheté ni vendu.
    #[test]
    fn categories_neutres() {
        let t = vec![
            titre(5_000, 100, &[("Non ventilé", 100)]),
            titre(3_000, 50, &[("France", 100)]),
            titre(1_000, 50, &[("États-Unis", 100)]),
        ];
        let c = cible(&[("France", 50), ("États-Unis", 50)]);
        let x = ecarts(&repartir(&t).unwrap(), &c, p(5), &["Non ventilé"]).unwrap();
        assert_eq!(x.len(), 2, "« Non ventilé » absent des écarts");
        assert_eq!(x[0].part, p(75), "parts calculées sur la partie classée (4 000 €)");
        let r = proposer(&t, &c, p(5), e(2_000), Frais::default(), true, &["Non ventilé"]).unwrap();
        assert!(r.ordres.iter().all(|o| o.titre != 0), "{:?}", r.ordres);
        // Classé final 6 000 € : 3 000 / 3 000 → 40 titres États-Unis.
        assert_eq!(r.ordres, vec![Ordre { titre: 2, quantite: 40, montant: e(2_000), frais: Money::ZERO }]);
    }

    /// Formule de courtier (0.8) : ordre sous le minimum écarté, ordre gratuit du mois signalé, plafond légal.
    #[test]
    fn formule_de_courtier() {
        use crate::courtage::{formule, Bareme, Tranche};
        let t = vec![titre(5_000, 100, &[("A", 100)]), titre(3_900, 10, &[("B", 100)])];
        let c = cible(&[("A", 60), ("B", 40)]);
        // Minimum d'ordre 200 € : sur 1 000 €, B ne recevrait qu'une centaine d'euros → écarté, tout va à A.
        let f = Frais {
            bareme: Bareme { tranches: vec![Tranche::fixe(None, e(1))], ordre_minimum: e(200), ..Bareme::default() },
            plafond_legal: true,
        };
        let sans = proposer(&t, &c, p(5), e(1_000), Frais::default(), false, &[]).unwrap();
        assert!(sans.ordres.iter().any(|o| o.titre == 1 && o.montant < e(200)), "{:?}", sans.ordres);
        let r = proposer(&t, &c, p(5), e(1_000), f, false, &[]).unwrap();
        assert_eq!(r.exclus_minimum, vec![1]);
        assert!(r.ordres.iter().all(|o| o.titre == 0 && o.montant >= e(200)), "{:?}", r.ordres);
        // Fortuneo Starter : un ordre d'au plus 500 € serait gratuit en premier du mois ; les totaux n'en tiennent pas
        // compte.
        let starter = Frais { bareme: formule("fortuneo_starter").unwrap().bareme, plafond_legal: true };
        let r = proposer(&t, &c, p(5), e(400), starter, false, &[]).unwrap();
        let g = r.ordre_gratuit.expect("ordre gratuit possible");
        assert!(r.ordres[g].montant <= e(500) && r.ordres[g].frais > Money::ZERO);
        assert_eq!(r.frais, r.ordres.iter().map(|o| o.frais).sum::<Money>());
        // Bourse Direct sur PEA : 0,99 € pour un ordre de 100 € ramenés à 0,50 €.
        let bd = Frais { bareme: formule("bourse_direct").unwrap().bareme, plafond_legal: true };
        assert_eq!(bd.de(e(100)), Money::from_cents(50));
        // Barème invalide refusé.
        let faux = Frais {
            bareme: Bareme { tranches: vec![Tranche::fixe(Some(e(5)), e(1))], ..Bareme::default() },
            plafond_legal: false,
        };
        assert_eq!(proposer(&t, &c, p(5), e(100), faux, false, &[]), Err(ErreurRepartition::FraisInvalides));
    }

    #[test]
    fn concentration_par_entreprise() {
        let m = |e: i64| Money::from_cents(e * 100);
        // 40 + 25 + 15 + 10 + 5 + 3 + 2 = 100.
        let c = concentration(&[m(10), m(40), m(2), m(25), m(15), m(5), m(3), m(0)]).unwrap();
        assert_eq!(c.premiere, Rate::from_micro(400_000));
        assert_eq!(c.cinq_premieres, Rate::from_micro(950_000));
        // 40 + 25 ≥ 50.
        assert_eq!(c.pour_moitie, 2);
        // La valeur nulle ne compte pas.
        assert_eq!(c.nombre, 7);
        // Exactement la moitié : une seule valeur suffit.
        assert_eq!(concentration(&[m(50), m(30), m(20)]).unwrap().pour_moitie, 1);
        // Moins de 5 valeurs : les « 5 premières » font tout.
        assert_eq!(concentration(&[m(1), m(2)]).unwrap().cinq_premieres, Rate::from_micro(1_000_000));
        // Tiers : tronqué, jamais arrondi au-dessus.
        assert_eq!(concentration(&[m(1), m(1), m(1)]).unwrap().premiere, Rate::from_micro(333_333));
        assert_eq!(concentration(&[]), None);
        assert_eq!(concentration(&[m(0)]), None);
    }
}
