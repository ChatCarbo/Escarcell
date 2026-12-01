//! Évolution du patrimoine : une valeur par fin de mois et par enveloppe.
//!
//! - Livrets : soldes reconstitués à partir des opérations (calcul exact, fait par l'application).
//! - PEA et PEA-PME : il n'existe pas d'historique des achats ; la valeur vient de **relevés de valeur** datés :
//!   enregistrés automatiquement à chaque actualisation des cours, ou saisis par l'utilisateur (valeur d'un
//!   relevé annuel du courtier, par exemple). La valeur d'une fin de mois est le dernier relevé du mois ; sans
//!   relevé dans le mois, le point est inconnu (jamais inventé ni interpolé).
//! - Total : seulement aux dates où toutes les enveloppes suivies à cette date sont connues.

use crate::date::jours_dans_mois;
use crate::{Date, Money};

/// Dates des points : la fin de chaque mois, du mois de `debut` à celui de `fin` ; le dernier point est `fin`
/// elle-même (mois en cours).
pub fn fins_de_mois(debut: Date, fin: Date) -> Vec<Date> {
    let mut res = Vec::new();
    if debut > fin {
        return res;
    }
    let (mut a, mut m) = (debut.year(), debut.month());
    loop {
        if (a, m) == (fin.year(), fin.month()) {
            res.push(fin);
            return res;
        }
        res.push(Date::new(a, m, jours_dans_mois(a, m)).expect("fin de mois valide"));
        if m == 12 {
            a += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
}

/// Valeur à chaque date : le relevé le plus récent du même mois, au plus tard ce jour-là. `releves` est trié ou
/// non ; à date égale, le dernier de la liste l'emporte.
pub fn valeurs_aux_dates(releves: &[(Date, Money)], dates: &[Date]) -> Vec<Option<Money>> {
    dates
        .iter()
        .map(|d| {
            releves
                .iter()
                .enumerate()
                .filter(|(_, (r, _))| r <= d && r.year() == d.year() && r.month() == d.month())
                .max_by_key(|(i, (r, _))| (*r, *i))
                .map(|(_, (_, v))| *v)
        })
        .collect()
}

/// Total d'un point : somme des enveloppes, ou `None` si l'une des enveloppes suivies à cette date est inconnue.
/// Une enveloppe est suivie à une date à partir de son premier point connu.
pub fn totaux(series: &[Vec<Option<Money>>]) -> Vec<Option<Money>> {
    let n = series.iter().map(Vec::len).max().unwrap_or(0);
    let debuts: Vec<Option<usize>> = series.iter().map(|s| s.iter().position(Option::is_some)).collect();
    (0..n)
        .map(|i| {
            let mut total = Money::ZERO;
            for (s, debut) in series.iter().zip(&debuts) {
                match (debut, s.get(i).copied().flatten()) {
                    (Some(d), _) if i < *d => {}
                    (None, _) => {}
                    (_, Some(v)) => total += v,
                    (_, None) => return None,
                }
            }
            Some(total)
        })
        .collect()
}

/// Variation entre le premier et le dernier point connus d'une série : (date de départ, valeur de départ,
/// valeur d'arrivée).
pub fn variation(dates: &[Date], valeurs: &[Option<Money>]) -> Option<(Date, Money, Money)> {
    let premier = valeurs.iter().position(Option::is_some)?;
    let dernier = valeurs.iter().rposition(Option::is_some)?;
    (dernier > premier).then(|| (dates[premier], valeurs[premier].expect("connu"), valeurs[dernier].expect("connu")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    fn e(x: i64) -> Money {
        Money::from_euros(x)
    }

    #[test]
    fn fins_de_mois_jusqu_a_aujourd_hui() {
        let f = fins_de_mois(d("2023-11-15"), d("2024-03-10"));
        let attendu: Vec<Date> =
            ["2023-11-30", "2023-12-31", "2024-01-31", "2024-02-29", "2024-03-10"].iter().map(|s| d(s)).collect();
        assert_eq!(f, attendu);
        assert_eq!(fins_de_mois(d("2024-03-01"), d("2024-03-10")), vec![d("2024-03-10")]);
        assert!(fins_de_mois(d("2024-04-01"), d("2024-03-10")).is_empty());
    }

    #[test]
    fn dernier_releve_du_mois_jamais_invente() {
        let r = vec![(d("2024-01-05"), e(100)), (d("2024-01-20"), e(110)), (d("2024-03-02"), e(130))];
        let dates = fins_de_mois(d("2024-01-01"), d("2024-04-15"));
        assert_eq!(valeurs_aux_dates(&r, &dates), vec![Some(e(110)), None, Some(e(130)), None]);
        // Relevé postérieur au point (mois en cours) : ignoré.
        assert_eq!(valeurs_aux_dates(&[(d("2024-04-20"), e(1))], &[d("2024-04-15")]), vec![None]);
        // À date égale, la dernière valeur de la liste l'emporte.
        assert_eq!(
            valeurs_aux_dates(&[(d("2024-01-05"), e(1)), (d("2024-01-05"), e(2))], &[d("2024-01-31")]),
            vec![Some(e(2))]
        );
    }

    #[test]
    fn total_seulement_si_tout_est_connu() {
        let livrets = vec![Some(e(1_000)), Some(e(1_100)), Some(e(1_200)), Some(e(1_300))];
        // PEA suivi à partir du 2e point, inconnu au 3e.
        let pea = vec![None, Some(e(500)), None, Some(e(600))];
        let t = totaux(&[livrets, pea]);
        assert_eq!(t, vec![Some(e(1_000)), Some(e(1_600)), None, Some(e(1_900))]);
        assert_eq!(totaux(&[vec![None, None]]), vec![Some(Money::ZERO), Some(Money::ZERO)]);
    }

    #[test]
    fn variation_premier_dernier_connus() {
        let dates = fins_de_mois(d("2024-01-01"), d("2024-04-15"));
        let v = vec![None, Some(e(100)), None, Some(e(150))];
        assert_eq!(variation(&dates, &v), Some((d("2024-02-29"), e(100), e(150))));
        assert_eq!(variation(&dates, &[None, Some(e(1)), None, None]), None);
    }
}
