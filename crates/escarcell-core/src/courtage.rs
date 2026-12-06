//! Frais de courtage par formule de courtier (0.8).
//!
//! Une formule est un **barème par tranches** : chaque tranche s'applique jusqu'à un montant d'ordre (inclus), la
//! dernière sans limite. Dans une tranche, frais = fixe + pourcentage × montant, ramenés au minimum puis au plafond de
//! la tranche, au centime. Sur le PEA et le PEA-PME, le **plafond légal** (0,50 % du montant d'un ordre passé en
//! ligne) s'applique ensuite.
//!
//! Deux règles particulières :
//! - **ordre gratuit du mois** (Fortuneo Starter) : le premier ordre du mois est gratuit s'il ne dépasse pas un
//!   montant. €scarcell ne connaît pas les ordres déjà passés dans le mois : la gratuité est toujours présentée
//!   comme une hypothèse (« si c'est votre premier ordre du mois ») ;
//! - **ordre gratuit dans un plan programmé** (Trade Republic) : utilisé par le plan de versements.
//!
//! Les formules prêtes reprennent les grilles publiées par les courtiers (Euronext, ordres en ligne). Les offres
//! promotionnelles (ordres offerts, ETF sans frais) ne sont pas simulées.

use crate::{Money, Rate};

const UN: i128 = 1_000_000;

/// Plafond légal des frais de courtage sur le PEA et le PEA-PME, pour un ordre passé en ligne : 0,50 %.
pub const PLAFOND_LEGAL_PEA: Rate = Rate::from_micro(5_000);
/// Source du plafond légal, affichée avec les frais.
pub const SOURCE_PLAFOND_LEGAL: &str =
    "Plafond légal des frais de courtage sur PEA et PEA-PME : 0,50 % du montant d'un ordre passé en ligne";

/// Bornes de saisie d'une grille personnalisée.
pub const FIXE_MAX: Money = Money::from_euros(1_000);
pub const TAUX_MAX: Rate = Rate::from_micro(100_000);
pub const TRANCHES_MAX: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tranche {
    /// Montant d'ordre jusqu'auquel la tranche s'applique (inclus). `None` : sans limite (dernière tranche).
    pub jusqu_a: Option<Money>,
    pub fixe: Money,
    pub taux: Rate,
    pub minimum: Money,
    pub plafond: Option<Money>,
}

impl Tranche {
    pub const fn fixe(jusqu_a: Option<Money>, fixe: Money) -> Self {
        Tranche { jusqu_a, fixe, taux: Rate::ZERO, minimum: Money::ZERO, plafond: None }
    }

    pub const fn taux(jusqu_a: Option<Money>, taux: Rate) -> Self {
        Tranche { jusqu_a, fixe: Money::ZERO, taux, minimum: Money::ZERO, plafond: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bareme {
    pub tranches: Vec<Tranche>,
    /// Premier ordre du mois gratuit s'il ne dépasse pas ce montant (inclus).
    pub gratuit_premier_du_mois: Option<Money>,
    /// Ordres gratuits lorsqu'ils passent par le plan d'investissement programmé du courtier.
    pub gratuit_plan_programme: bool,
    /// Montant minimal d'un ordre (0 : aucun).
    pub ordre_minimum: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurBareme {
    AucuneTranche,
    TropDeTranches,
    /// Bornes non strictement croissantes, ou dernière tranche bornée, ou tranche sans borne avant la dernière.
    Bornes,
    /// Montant ou taux négatif ou hors des limites de saisie.
    Valeurs,
    /// Minimum supérieur au plafond.
    MinimumPlafond,
}

impl std::fmt::Display for ErreurBareme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErreurBareme::AucuneTranche => "La grille doit avoir au moins une tranche.",
            ErreurBareme::TropDeTranches => "La grille a au plus 10 tranches.",
            ErreurBareme::Bornes => {
                "Les montants « jusqu'à » doivent croître d'une tranche à l'autre, et la dernière tranche n'a pas de limite."
            }
            ErreurBareme::Valeurs => {
                "Frais fixes, minimum et plafond : de 0 à 1 000 € ; pourcentage : de 0 à 10 % ; montants positifs."
            }
            ErreurBareme::MinimumPlafond => "Dans une tranche, le minimum ne peut pas dépasser le plafond.",
        })
    }
}

impl Bareme {
    /// Barème des réglages de la 0.4 à la 0.7.5 : le plus grand d'un minimum et d'un pourcentage du montant.
    pub fn ancien(minimum: Money, taux: Rate) -> Self {
        Bareme {
            tranches: vec![Tranche { jusqu_a: None, fixe: Money::ZERO, taux, minimum, plafond: None }],
            ..Bareme::default()
        }
    }

    pub fn valider(&self) -> Result<(), ErreurBareme> {
        if self.tranches.is_empty() {
            return Err(ErreurBareme::AucuneTranche);
        }
        if self.tranches.len() > TRANCHES_MAX {
            return Err(ErreurBareme::TropDeTranches);
        }
        let dans = |m: Money| (0..=FIXE_MAX.cents()).contains(&m.cents());
        let mut borne = 0i64;
        for (i, t) in self.tranches.iter().enumerate() {
            let derniere = i + 1 == self.tranches.len();
            match t.jusqu_a {
                None if !derniere => return Err(ErreurBareme::Bornes),
                Some(_) if derniere => return Err(ErreurBareme::Bornes),
                Some(j) if j.cents() <= borne => return Err(ErreurBareme::Bornes),
                Some(j) => borne = j.cents(),
                None => {}
            }
            if !dans(t.fixe)
                || !dans(t.minimum)
                || t.plafond.is_some_and(|p| !dans(p))
                || !(0..=TAUX_MAX.micro()).contains(&t.taux.micro())
            {
                return Err(ErreurBareme::Valeurs);
            }
            if t.plafond.is_some_and(|p| p < t.minimum) {
                return Err(ErreurBareme::MinimumPlafond);
            }
        }
        if self.ordre_minimum.cents() < 0 || self.gratuit_premier_du_mois.is_some_and(|m| m.cents() < 0) {
            return Err(ErreurBareme::Valeurs);
        }
        Ok(())
    }

    /// Tranche qui s'applique à un ordre de `montant`.
    pub fn tranche(&self, montant: Money) -> Option<&Tranche> {
        self.tranches.iter().find(|t| t.jusqu_a.map_or(true, |j| montant <= j))
    }

    /// Frais d'un ordre de `montant` (valeur absolue pour une vente), sans gratuité. `plafond_legal` : ordre passé
    /// dans un PEA ou un PEA-PME.
    pub fn frais(&self, montant: Money, plafond_legal: bool) -> Money {
        let m = montant.cents().unsigned_abs() as i128;
        if m == 0 {
            return Money::ZERO;
        }
        let Some(t) = self.tranche(Money::from_cents(m as i64)) else { return Money::ZERO };
        let mut f = t.fixe.cents() + crate::div_round(m * t.taux.micro() as i128, UN);
        f = f.max(t.minimum.cents());
        if let Some(p) = t.plafond {
            f = f.min(p.cents());
        }
        if plafond_legal {
            // Arrondi vers le bas : les frais estimés ne dépassent jamais le plafond légal.
            f = f.min((m * PLAFOND_LEGAL_PEA.micro() as i128 / UN) as i64);
        }
        Money::from_cents(f.max(0))
    }

    /// Un ordre de ce montant peut-il être le premier ordre gratuit du mois ?
    pub fn gratuit_possible(&self, montant: Money) -> bool {
        self.gratuit_premier_du_mois.is_some_and(|s| montant.cents() > 0 && montant.cents().abs() <= s.cents())
    }

    /// Parmi des ordres (montants et frais calculés sans gratuité), celui qui rapporte le plus s'il est passé en
    /// premier dans le mois : le plus cher en frais parmi ceux qui ne dépassent pas le seuil (le premier en cas
    /// d'égalité). `None` si la formule n'a pas d'ordre gratuit ou si aucun ordre n'est éligible.
    pub fn ordre_gratuit(&self, ordres: &[(Money, Money)]) -> Option<usize> {
        let mut meilleur: Option<(usize, i64)> = None;
        for (i, (montant, frais)) in ordres.iter().enumerate() {
            if self.gratuit_possible(Money::from_cents(montant.cents().abs()))
                && frais.cents() > 0
                && meilleur.map_or(true, |(_, f)| frais.cents() > f)
            {
                meilleur = Some((i, frais.cents()));
            }
        }
        meilleur.map(|m| m.0)
    }
}

/// Une formule prête, avec sa source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formule {
    pub code: &'static str,
    pub nom: &'static str,
    pub source: &'static str,
    /// Date de consultation de la source (AAAA-MM-JJ).
    pub date: &'static str,
    /// Précisions et points à vérifier, affichés avec la formule.
    pub remarques: &'static str,
    pub bareme: Bareme,
}

/// Code de la grille saisie par l'utilisateur.
pub const PERSONNALISEE: &str = "personnalisee";

const fn e(euros: i64) -> Money {
    Money::from_euros(euros)
}

const fn c(cents: i64) -> Money {
    Money::from_cents(cents)
}

/// Taux en centièmes de point (35 → 0,35 %).
const fn pct(centiemes: i64) -> Rate {
    Rate::from_micro(centiemes * 100)
}

/// Formules prêtes, d'après les grilles des courtiers (Euronext, ordres en ligne), consultées le 06/12/2026.
pub fn formules() -> Vec<Formule> {
    vec![
        Formule {
            code: "fortuneo_starter",
            nom: "Fortuneo — Starter",
            source: "fortuneo.fr, tarifs bourse",
            date: "2026-12-06",
            remarques: "Premier ordre du mois gratuit s'il ne dépasse pas 500 €, puis 0,35 % par ordre.",
            bareme: Bareme {
                tranches: vec![Tranche::taux(None, pct(35))],
                gratuit_premier_du_mois: Some(e(500)),
                ..Bareme::default()
            },
        },
        Formule {
            code: "fortuneo_progress",
            nom: "Fortuneo — Progress",
            source: "fortuneo.fr, tarifs bourse",
            date: "2026-12-06",
            remarques: "4,90 € jusqu'à 3 000 €, puis 0,15 %.",
            bareme: Bareme {
                tranches: vec![Tranche::fixe(Some(e(3_000)), c(490)), Tranche::taux(None, pct(15))],
                ..Bareme::default()
            },
        },
        Formule {
            code: "fortuneo_trader_pro",
            nom: "Fortuneo — Trader Pro",
            source: "fortuneo.fr, tarifs bourse",
            date: "2026-12-06",
            remarques: "9,50 € jusqu'à 10 000 €, puis 0,10 %.",
            bareme: Bareme {
                tranches: vec![Tranche::fixe(Some(e(10_000)), c(950)), Tranche::taux(None, pct(10))],
                ..Bareme::default()
            },
        },
        Formule {
            code: "bourse_direct",
            nom: "Bourse Direct",
            source: "boursedirect.fr, tarifs",
            date: "2026-12-06",
            remarques: "0,99 € jusqu'à 500 €, 1,90 € jusqu'à 1 000 €, 2,90 € jusqu'à 2 000 €, 3,80 € jusqu'à 4 400 €, \
                        puis 0,09 %. Montant minimal d'un ordre non repris : vérifiez-le auprès du courtier.",
            bareme: Bareme {
                tranches: vec![
                    Tranche::fixe(Some(e(500)), c(99)),
                    Tranche::fixe(Some(e(1_000)), c(190)),
                    Tranche::fixe(Some(e(2_000)), c(290)),
                    Tranche::fixe(Some(e(4_400)), c(380)),
                    Tranche::taux(None, pct(9)),
                ],
                ..Bareme::default()
            },
        },
        Formule {
            code: "boursobank_decouverte",
            nom: "BoursoBank — Découverte",
            source: "Avenue des Investisseurs, page PEA (29/10/2026), et presse spécialisée",
            date: "2026-12-06",
            remarques:
                "1,99 € jusqu'à 500 €, puis 0,60 % (ramené à 0,50 % sur le PEA). Montant minimal d'un ordre non \
                        repris (les sources se contredisent) : vérifiez-le auprès du courtier.",
            bareme: Bareme {
                tranches: vec![Tranche::fixe(Some(e(500)), c(199)), Tranche::taux(None, pct(60))],
                ..Bareme::default()
            },
        },
        Formule {
            code: "saxo_classic",
            nom: "Saxo — Classic",
            source: "home.saxo, tarifs actions",
            date: "2026-12-06",
            remarques: "0,08 % par ordre, 2 € au minimum.",
            bareme: Bareme {
                tranches: vec![Tranche { minimum: e(2), ..Tranche::taux(None, pct(8)) }],
                ..Bareme::default()
            },
        },
        Formule {
            code: "trade_republic",
            nom: "Trade Republic",
            source: "Avenue des Investisseurs, avis PEA Trade Republic",
            date: "2026-12-06",
            remarques: "1 € par ordre ; gratuit dans un plan d'investissement programmé.",
            bareme: Bareme {
                tranches: vec![Tranche::fixe(None, e(1))],
                gratuit_plan_programme: true,
                ..Bareme::default()
            },
        },
        Formule {
            code: "banque_traditionnelle",
            nom: "Banque traditionnelle (repère)",
            source: "Avenue des Investisseurs, page PEA (29/10/2026)",
            date: "2026-12-06",
            remarques:
                "Repère moyen, pas la grille d'une banque : 0,50 %, puis 0,45 % au-delà de 7 500 €. Droits de garde \
                        et frais d'inactivité non simulés.",
            bareme: Bareme {
                tranches: vec![Tranche::taux(Some(e(7_500)), pct(50)), Tranche::taux(None, pct(45))],
                ..Bareme::default()
            },
        },
    ]
}

pub fn formule(code: &str) -> Option<Formule> {
    formules().into_iter().find(|f| f.code == code)
}

/// Grille personnalisée en texte, une tranche par ligne :
/// `jusqu_a_cents<TAB>fixe_cents<TAB>taux_micro<TAB>minimum_cents<TAB>plafond_cents` (champ vide : sans limite ou
/// sans plafond). Les règles de gratuité et le minimum d'ordre sont stockés à part.
pub fn ecrire_tranches(tranches: &[Tranche]) -> String {
    let opt = |m: Option<Money>| m.map(|m| m.cents().to_string()).unwrap_or_default();
    tranches
        .iter()
        .map(|t| {
            format!(
                "{}\t{}\t{}\t{}\t{}",
                opt(t.jusqu_a),
                t.fixe.cents(),
                t.taux.micro(),
                t.minimum.cents(),
                opt(t.plafond)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Lecture de [`ecrire_tranches`]. `None` si une ligne est illisible.
pub fn lire_tranches(texte: &str) -> Option<Vec<Tranche>> {
    let opt = |s: &str| if s.is_empty() { Some(None) } else { s.parse().ok().map(|c| Some(Money::from_cents(c))) };
    texte
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split('\t').map(str::trim).collect();
            if c.len() != 5 {
                return None;
            }
            Some(Tranche {
                jusqu_a: opt(c[0])?,
                fixe: Money::from_cents(c[1].parse().ok()?),
                taux: Rate::from_micro(c[2].parse().ok()?),
                minimum: Money::from_cents(c[3].parse().ok()?),
                plafond: opt(c[4])?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(code: &str) -> Bareme {
        formule(code).expect("formule connue").bareme
    }

    fn frais(b: &Bareme, euros_cents: i64, pea: bool) -> i64 {
        b.frais(Money::from_cents(euros_cents), pea).cents()
    }

    #[test]
    fn formules_valides_et_codes_uniques() {
        let fs = formules();
        for (i, x) in fs.iter().enumerate() {
            assert_eq!(x.bareme.valider(), Ok(()), "{}", x.code);
            assert!(fs[..i].iter().all(|y| y.code != x.code), "code en double : {}", x.code);
            assert_ne!(x.code, PERSONNALISEE);
            assert!(!x.source.is_empty() && x.date.len() == 10);
        }
    }

    #[test]
    fn fortuneo_starter() {
        let b = f("fortuneo_starter");
        assert_eq!(frais(&b, 50_000, true), 175); // 500 € × 0,35 %
        assert_eq!(frais(&b, 100_000, true), 350);
        assert!(b.gratuit_possible(e(500)));
        assert!(!b.gratuit_possible(c(50_001)));
        assert!(!b.gratuit_possible(Money::ZERO));
    }

    #[test]
    fn fortuneo_progress_et_trader_pro() {
        let p = f("fortuneo_progress");
        assert_eq!(frais(&p, 300_000, true), 490); // 3 000 € inclus
        assert_eq!(frais(&p, 300_100, true), 450); // 0,15 % de 3 001 € = 4,5015 €
        assert_eq!(frais(&p, 50_000, true), 250); // 4,90 € ramenés au plafond légal (0,50 % de 500 €)
        assert_eq!(frais(&p, 50_000, false), 490);
        let t = f("fortuneo_trader_pro");
        assert_eq!(frais(&t, 1_000_000, true), 950);
        assert_eq!(frais(&t, 2_000_000, true), 2_000);
        assert_eq!(frais(&t, 100_000, true), 500); // plafond légal
    }

    #[test]
    fn bourse_direct_aux_bornes() {
        let b = f("bourse_direct");
        // (montant en centimes, frais PEA attendus)
        for (m, attendu) in [
            (10_000, 50), // 100 € : 0,99 € ramené à 0,50 €
            (19_800, 99), // 198 € : plafond légal = 0,99 €
            (19_700, 98),
            (49_900, 99),
            (50_000, 99), // 500 € inclus dans la 1re tranche
            (50_001, 190),
            (100_000, 190),
            (200_000, 290),
            (440_000, 380),
            (440_001, 396), // 0,09 % de 4 400,01 €
            (750_000, 675),
            (1_000_000, 900),
        ] {
            assert_eq!(frais(&b, m, true), attendu, "ordre de {m} centimes");
        }
    }

    #[test]
    fn boursobank_saxo_trade_republic() {
        let b = f("boursobank_decouverte");
        assert_eq!(frais(&b, 50_000, true), 199);
        assert_eq!(frais(&b, 30_000, true), 150);
        assert_eq!(frais(&b, 100_000, true), 500); // 0,60 % ramené à 0,50 %
        assert_eq!(frais(&b, 100_000, false), 600);
        let s = f("saxo_classic");
        assert_eq!(frais(&s, 100_000, true), 200);
        assert_eq!(frais(&s, 500_000, true), 400);
        assert_eq!(frais(&s, 20_000, true), 100);
        let t = f("trade_republic");
        assert_eq!(frais(&t, 20_000, true), 100);
        assert_eq!(frais(&t, 10_000, true), 50);
        assert_eq!(frais(&t, 1_000_000, true), 100);
        assert!(t.gratuit_plan_programme);
        let r = f("banque_traditionnelle");
        assert_eq!(frais(&r, 750_000, true), 3_750);
        assert_eq!(frais(&r, 1_000_000, true), 4_500);
    }

    #[test]
    fn ancien_reglage_identique() {
        // 0.4 à 0.7.5 : le plus grand de 1,99 € et 0,5 %.
        let b = Bareme::ancien(c(199), pct(50));
        assert_eq!(frais(&b, 10_000, false), 199);
        assert_eq!(frais(&b, 100_000, false), 500);
        assert_eq!(frais(&b, 0, false), 0);
        assert_eq!(frais(&b, -100_000, false), 500, "une vente se compte en valeur absolue");
        assert_eq!(Bareme::ancien(Money::ZERO, Rate::ZERO).frais(e(1_000), true), Money::ZERO);
    }

    #[test]
    fn plafond_de_tranche() {
        let b = Bareme {
            tranches: vec![Tranche { plafond: Some(e(10)), ..Tranche::taux(None, pct(100)) }],
            ..Bareme::default()
        };
        assert_eq!(frais(&b, 500_000, false), 1_000);
    }

    #[test]
    fn validation() {
        let ok = Tranche::fixe(None, e(1));
        assert_eq!(Bareme::default().valider(), Err(ErreurBareme::AucuneTranche));
        let b = |t: Vec<Tranche>| Bareme { tranches: t, ..Bareme::default() };
        assert_eq!(b(vec![Tranche::fixe(Some(e(5)), e(1))]).valider(), Err(ErreurBareme::Bornes));
        assert_eq!(b(vec![ok, ok]).valider(), Err(ErreurBareme::Bornes));
        assert_eq!(
            b(vec![Tranche::fixe(Some(e(5)), e(1)), Tranche::fixe(Some(e(5)), e(1)), ok]).valider(),
            Err(ErreurBareme::Bornes)
        );
        assert_eq!(b(vec![Tranche::fixe(None, c(-1))]).valider(), Err(ErreurBareme::Valeurs));
        assert_eq!(b(vec![Tranche::taux(None, Rate::from_micro(100_001))]).valider(), Err(ErreurBareme::Valeurs));
        assert_eq!(
            b(vec![Tranche { minimum: e(3), plafond: Some(e(2)), ..ok }]).valider(),
            Err(ErreurBareme::MinimumPlafond)
        );
        assert_eq!(b(vec![ok; 11]).valider(), Err(ErreurBareme::TropDeTranches));
    }

    #[test]
    fn ordre_gratuit_le_plus_cher_eligible() {
        let b = f("fortuneo_starter");
        let ordres = [(e(300), c(105)), (e(450), c(158)), (e(800), c(280)), (e(450), c(158))];
        assert_eq!(b.ordre_gratuit(&ordres), Some(1));
        assert_eq!(b.ordre_gratuit(&[(e(800), c(280))]), None);
        assert_eq!(f("bourse_direct").ordre_gratuit(&ordres), None);
    }

    #[test]
    fn texte_aller_retour() {
        for x in formules() {
            let t = ecrire_tranches(&x.bareme.tranches);
            assert_eq!(lire_tranches(&t), Some(x.bareme.tranches.clone()), "{}", x.code);
        }
        let avec_plafond = vec![Tranche { minimum: e(2), plafond: Some(e(9)), ..Tranche::taux(None, pct(8)) }];
        assert_eq!(lire_tranches(&ecrire_tranches(&avec_plafond)), Some(avec_plafond));
        assert_eq!(lire_tranches("1\t2\t3"), None);
        assert_eq!(lire_tranches("x\t0\t0\t0\t"), None);
    }
}
