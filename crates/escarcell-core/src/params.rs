//! Paramètres réglementaires datés.
//!
//! Le cœur reçoit des séries déjà résolues (la priorité manuel > mise à jour >
//! embarqué est gérée par la couche de stockage). Le module [`embarque`] fournit
//! le jeu initial livré avec l'application.

use crate::date::Date;
use crate::money::Money;
use crate::rate::Rate;

/// Série de valeurs avec date d'effet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series<T> {
    points: Vec<(Date, T)>,
}

impl<T> Series<T> {
    pub fn new(mut points: Vec<(Date, T)>) -> Self {
        points.sort_by_key(|(d, _)| *d);
        Self { points }
    }

    /// Valeur en vigueur à la date `d` : dernière date d'effet ≤ `d`.
    pub fn at(&self, d: Date) -> Option<&T> {
        self.points.iter().rev().find(|(e, _)| *e <= d).map(|(_, v)| v)
    }

    pub fn points(&self) -> &[(Date, T)] {
        &self.points
    }
}

/// Paramètres d'un livret réglementé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivretParams {
    pub taux: Series<Rate>,
    pub plafond: Money,
}

/// Jeu de paramètres embarqué, vérifié le 25/11/2026.
/// Sources : service-public.gouv.fr (F2365, A15818, A18000, A18045, A18261), Banque de France (rapports annuels
/// sur l'épargne réglementée 2022 à 2025, communiqué du 14 janvier 2022), barèmes IPP (historique du Livret A).
///
/// Les taux sont connus depuis le 1er février 2020 (entrée en vigueur de la formule de calcul actuelle) :
/// une opération plus ancienne est refusée à la saisie.
pub mod embarque {
    use super::*;

    fn pct(s: &str) -> Rate {
        Rate::parse_percent(s).expect("taux codé en dur invalide")
    }

    /// Première date à partir de laquelle les taux des trois livrets sont connus.
    pub fn debut() -> Date {
        Date::ymd(2020, 2, 1)
    }

    fn taux_livret_a() -> Series<Rate> {
        Series::new(vec![
            (Date::ymd(2020, 2, 1), pct("0,50")),
            (Date::ymd(2022, 2, 1), pct("1,00")),
            (Date::ymd(2022, 8, 1), pct("2,00")),
            (Date::ymd(2023, 2, 1), pct("3,00")),
            (Date::ymd(2025, 2, 1), pct("2,40")),
            (Date::ymd(2025, 8, 1), pct("1,70")),
            (Date::ymd(2026, 2, 1), pct("1,50")),
            (Date::ymd(2026, 8, 1), pct("1,70")),
        ])
    }

    pub fn livret_a() -> LivretParams {
        LivretParams { taux: taux_livret_a(), plafond: Money::from_euros(22_950) }
    }

    /// Le taux du LDDS est aligné sur celui du Livret A.
    pub fn ldds() -> LivretParams {
        LivretParams { taux: taux_livret_a(), plafond: Money::from_euros(12_000) }
    }

    pub fn lep() -> LivretParams {
        LivretParams {
            taux: Series::new(vec![
                (Date::ymd(2020, 2, 1), pct("1,00")),
                (Date::ymd(2022, 2, 1), pct("2,20")),
                (Date::ymd(2022, 8, 1), pct("4,60")),
                (Date::ymd(2023, 2, 1), pct("6,10")),
                (Date::ymd(2023, 8, 1), pct("6,00")),
                (Date::ymd(2024, 2, 1), pct("5,00")),
                (Date::ymd(2024, 8, 1), pct("4,00")),
                (Date::ymd(2025, 2, 1), pct("3,50")),
                (Date::ymd(2025, 8, 1), pct("2,70")),
                (Date::ymd(2026, 2, 1), pct("2,50")),
            ]),
            plafond: Money::from_euros(10_000),
        }
    }

    /// Plafonds de versements du PEA et du PEA-PME (sur les versements bruts cumulés, pas sur la valeur).
    /// Depuis la loi PACTE (22/05/2019) : PEA 150 000 € ; PEA + PEA-PME 225 000 € au total, le PEA restant
    /// limité à 150 000 €. Avant : PEA-PME plafonné à 75 000 €, séparément du PEA.
    /// Sources : service-public.gouv.fr F2385 (vérifié le 20/02/2026), Code monétaire et financier
    /// art. L221-30 et L221-32-1.
    pub fn plafonds_pea() -> PlafondsPea {
        PlafondsPea {
            pea: Series::new(vec![(Date::ymd(2014, 1, 1), Money::from_euros(150_000))]),
            cumul: Series::new(vec![(Date::ymd(2019, 5, 24), Money::from_euros(225_000))]),
        }
    }

    /// Pays de l'Espace économique européen : UE à 27, Islande, Liechtenstein, Norvège (préfixe ISIN = pays
    /// de l'émetteur). Sert à l'éligibilité indicative au PEA.
    pub fn pays_eee() -> &'static [&'static str] {
        &[
            "AT", "BE", "BG", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IS", "IT", "LI",
            "LT", "LU", "LV", "MT", "NL", "NO", "PL", "PT", "RO", "SE", "SI", "SK",
        ]
    }

    /// Places d'Euronext : code MIC, nom du marché tel qu'il figure dans la liste des actions d'Euronext,
    /// libellé et suffixe du symbole Yahoo. Les marchés absents (Euronext Global Equity Market, EuroTLX,
    /// Trading After Hours : cotations secondaires de titres déjà cotés ailleurs) ne sont pas repris.
    /// MTAA et EXGM (Milan) sont confirmés par les adresses de live.euronext.com ; les MIC des marchés Growth
    /// et Access hors Paris sont à vérifier à la première requête d'historique.
    pub fn places_euronext() -> &'static [PlaceEuronext] {
        &[
            PlaceEuronext { mic: "XPAR", marche: "Euronext Paris", libelle: "Paris", suffixe_yahoo: ".PA" },
            PlaceEuronext {
                mic: "ALXP",
                marche: "Euronext Growth Paris",
                libelle: "Paris Growth",
                suffixe_yahoo: ".PA",
            },
            PlaceEuronext {
                mic: "XMLI",
                marche: "Euronext Access Paris",
                libelle: "Paris Access",
                suffixe_yahoo: ".PA",
            },
            PlaceEuronext { mic: "XAMS", marche: "Euronext Amsterdam", libelle: "Amsterdam", suffixe_yahoo: ".AS" },
            PlaceEuronext { mic: "XBRU", marche: "Euronext Brussels", libelle: "Bruxelles", suffixe_yahoo: ".BR" },
            PlaceEuronext {
                mic: "ALXB",
                marche: "Euronext Growth Brussels",
                libelle: "Bruxelles Growth",
                suffixe_yahoo: ".BR",
            },
            PlaceEuronext {
                mic: "MLXB",
                marche: "Euronext Access Brussels",
                libelle: "Bruxelles Access",
                suffixe_yahoo: ".BR",
            },
            PlaceEuronext { mic: "XLIS", marche: "Euronext Lisbon", libelle: "Lisbonne", suffixe_yahoo: ".LS" },
            PlaceEuronext {
                mic: "ALXL",
                marche: "Euronext Growth Lisbon",
                libelle: "Lisbonne Growth",
                suffixe_yahoo: ".LS",
            },
            PlaceEuronext {
                mic: "ENXL",
                marche: "Euronext Access Lisbon",
                libelle: "Lisbonne Access",
                suffixe_yahoo: ".LS",
            },
            PlaceEuronext { mic: "MTAA", marche: "Euronext Milan", libelle: "Milan", suffixe_yahoo: ".MI" },
            PlaceEuronext {
                mic: "EXGM",
                marche: "Euronext Growth Milan",
                libelle: "Milan Growth",
                suffixe_yahoo: ".MI",
            },
            PlaceEuronext { mic: "XMSM", marche: "Euronext Dublin", libelle: "Dublin", suffixe_yahoo: ".IR" },
            PlaceEuronext {
                mic: "XESM",
                marche: "Euronext Growth Dublin",
                libelle: "Dublin Growth",
                suffixe_yahoo: ".IR",
            },
            PlaceEuronext { mic: "XOSL", marche: "Oslo Børs", libelle: "Oslo", suffixe_yahoo: ".OL" },
            PlaceEuronext { mic: "MERK", marche: "Euronext Growth Oslo", libelle: "Oslo Growth", suffixe_yahoo: ".OL" },
            PlaceEuronext { mic: "XOAS", marche: "Euronext Expand Oslo", libelle: "Oslo Expand", suffixe_yahoo: ".OL" },
        ]
    }

    /// Jours fériés fixes d'Euronext (mois, jour), en plus du Vendredi saint et du lundi de Pâques.
    pub fn feries_euronext_fixes() -> &'static [(u8, u8)] {
        &[(1, 1), (5, 1), (12, 25), (12, 26)]
    }
}

/// Place de cotation d'Euronext.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaceEuronext {
    pub mic: &'static str,
    /// Nom du marché dans la liste des actions d'Euronext.
    pub marche: &'static str,
    pub libelle: &'static str,
    pub suffixe_yahoo: &'static str,
}

/// Plafonds de versements : PEA seul, et PEA + PEA-PME ensemble.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlafondsPea {
    pub pea: Series<Money>,
    pub cumul: Series<Money>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_par_date() {
        let p = embarque::livret_a();
        assert_eq!(p.taux.at(Date::ymd(2026, 7, 31)), Some(&Rate::from_micro(15_000)));
        assert_eq!(p.taux.at(Date::ymd(2026, 8, 1)), Some(&Rate::from_micro(17_000)));
        assert_eq!(p.taux.at(Date::ymd(2024, 1, 1)), Some(&Rate::from_micro(30_000)));
        assert_eq!(p.taux.at(Date::ymd(2020, 1, 31)), None);
    }

    #[test]
    fn taux_connus_depuis_le_debut_pour_les_trois_livrets() {
        for p in [embarque::livret_a(), embarque::ldds(), embarque::lep()] {
            assert!(p.taux.at(embarque::debut()).is_some());
            assert!(p.taux.at(Date::ymd(embarque::debut().year(), 1, 31)).is_none());
        }
        // Historique du LEP : 6,1 % au premier semestre 2023, 4 % au second semestre 2024.
        let lep = embarque::lep();
        assert_eq!(lep.taux.at(Date::ymd(2023, 5, 1)), Some(&Rate::from_micro(61_000)));
        assert_eq!(lep.taux.at(Date::ymd(2024, 9, 1)), Some(&Rate::from_micro(40_000)));
    }

    /// Intérêts maximaux de 2026 (livret au plafond toute l'année), calculés à la main :
    /// Livret A 22 950 € × (12 × 1,70 % + 12 × 1,50 %) / 24 = 367,20 € ; LDDS 12 000 € → 192,00 € ;
    /// LEP 10 000 € × (2 × 2,70 % + 22 × 2,50 %) / 24 = 251,67 €.
    #[test]
    fn interets_maximum_2026() {
        use crate::livret::interets_maximum;
        let cas = [(embarque::livret_a(), 36_720), (embarque::ldds(), 19_200), (embarque::lep(), 25_167)];
        for (p, attendu) in cas {
            assert_eq!(interets_maximum(p.plafond, &p.taux, 2026).unwrap(), crate::Money::from_cents(attendu));
        }
    }
}
