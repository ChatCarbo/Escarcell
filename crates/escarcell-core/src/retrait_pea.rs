//! Simulation de l'impôt d'un retrait du PEA. Rien n'est enregistré : €scarcell calcule la part de gain
//! contenue dans le retrait, l'impôt et les prélèvements dus, et les conséquences sur le plan.
//!
//! Règles (vérifiées le 28/11/2026) :
//! - part de gain = montant retiré × (valeur du plan − versements nets) / valeur du plan ; nulle si le plan
//!   est en perte ;
//! - plan de moins de 5 ans : le retrait clôture le plan (sauf exceptions légales : création ou reprise
//!   d'entreprise, licenciement, invalidité, mise à la retraite anticipée) ; gain soumis au prélèvement
//!   forfaitaire unique : 12,8 % d'impôt sur le revenu + prélèvements sociaux (l'option pour le barème
//!   progressif est signalée, pas calculée) ;
//! - plan de 5 ans et plus : gain exonéré d'impôt sur le revenu, prélèvements sociaux seuls, plan ouvert ;
//! - prélèvements sociaux : 17,2 % jusqu'au 31/12/2025, 18,6 % depuis le 01/01/2026 (loi de financement de
//!   la Sécurité sociale pour 2026) ;
//! - plans ouverts avant 2018 : les taux historiques des prélèvements sociaux par période d'acquisition des
//!   gains ne sont pas gérés : le calcul au taux actuel est approximatif.
//!
//! Sources : impots.gouv.fr (« J'ai un PEA, les retraits sont-ils imposables ? »), service-public.gouv.fr
//! (F2385 et F34913), BOFiP BOI-RPPM-RCM-40-50.

use crate::{Date, Money, Rate};

/// Taux d'impôt sur le revenu du prélèvement forfaitaire unique.
pub const TAUX_IR: Rate = Rate::from_micro(128_000);

/// Taux global des prélèvements sociaux applicable à un retrait fait à cette date.
pub fn taux_prelevements_sociaux(date: Date) -> Rate {
    if date >= Date::ymd(2026, 1, 1) {
        Rate::from_micro(186_000)
    } else {
        Rate::from_micro(172_000)
    }
}

/// Avant cette date d'ouverture, les taux historiques des prélèvements sociaux s'appliqueraient en partie.
pub fn debut_taux_actuels() -> Date {
    Date::ymd(2018, 1, 1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErreurRetrait {
    MontantInvalide,
    /// Retrait supérieur à la valeur du plan.
    SuperieurALaValeur,
    ValeurInvalide,
    VersementsInvalides,
    /// Date de retrait antérieure à l'ouverture.
    AvantOuverture,
}

impl std::fmt::Display for ErreurRetrait {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErreurRetrait::MontantInvalide => "Indiquez un montant de retrait positif.",
            ErreurRetrait::SuperieurALaValeur => "Le retrait ne peut pas dépasser la valeur du plan.",
            ErreurRetrait::ValeurInvalide => "La valeur du plan doit être positive.",
            ErreurRetrait::VersementsInvalides => "Les versements ne peuvent pas être négatifs.",
            ErreurRetrait::AvantOuverture => "La date du retrait est antérieure à l'ouverture du plan.",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Simulation {
    pub retrait: Money,
    /// Gain latent du plan : valeur − versements nets (négatif : plan en perte).
    pub gain_du_plan: Money,
    /// Part de gain contenue dans le retrait (0 si le plan est en perte).
    pub part_de_gain: Money,
    pub impot_revenu: Money,
    pub prelevements_sociaux: Money,
    pub net: Money,
    pub taux_ir: Rate,
    pub taux_ps: Rate,
    pub cinq_ans: bool,
    /// Cinquième anniversaire du plan.
    pub date_cinq_ans: Date,
    /// Le retrait clôture le plan (avant 5 ans, ou retrait de toute la valeur).
    pub cloture: bool,
    /// Plan ouvert avant 2018 : taux historiques non gérés.
    pub approximatif: bool,
}

fn applique(m: Money, t: Rate) -> Money {
    Money::from_cents(crate::div_round(m.cents() as i128 * t.micro() as i128, 1_000_000))
}

/// Simule un retrait de `retrait` à la date `date`, d'un plan ouvert le `ouverture`, valant `valeur` et
/// alimenté de `versements` nets (versements − capital des retraits précédents).
pub fn simuler(
    valeur: Money,
    versements: Money,
    retrait: Money,
    ouverture: Date,
    date: Date,
) -> Result<Simulation, ErreurRetrait> {
    if valeur.cents() <= 0 {
        return Err(ErreurRetrait::ValeurInvalide);
    }
    if versements.cents() < 0 {
        return Err(ErreurRetrait::VersementsInvalides);
    }
    if retrait.cents() <= 0 {
        return Err(ErreurRetrait::MontantInvalide);
    }
    if retrait.cents() > valeur.cents() {
        return Err(ErreurRetrait::SuperieurALaValeur);
    }
    if date < ouverture {
        return Err(ErreurRetrait::AvantOuverture);
    }
    let gain = Money::from_cents(valeur.cents() - versements.cents());
    let part = if gain.cents() <= 0 {
        Money::ZERO
    } else {
        Money::from_cents(crate::div_round(retrait.cents() as i128 * gain.cents() as i128, valeur.cents() as i128))
    };
    let date_cinq_ans = ouverture.plus_annees(5);
    let cinq_ans = date >= date_cinq_ans;
    let taux_ir = if cinq_ans { Rate::ZERO } else { TAUX_IR };
    let taux_ps = taux_prelevements_sociaux(date);
    let ir = applique(part, taux_ir);
    let ps = applique(part, taux_ps);
    Ok(Simulation {
        retrait,
        gain_du_plan: gain,
        part_de_gain: part,
        impot_revenu: ir,
        prelevements_sociaux: ps,
        net: Money::from_cents(retrait.cents() - ir.cents() - ps.cents()),
        taux_ir,
        taux_ps,
        cinq_ans,
        date_cinq_ans,
        cloture: !cinq_ans || retrait == valeur,
        approximatif: ouverture < debut_taux_actuels(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(euros: i64) -> Money {
        Money::from_euros(euros)
    }

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    /// Cas calculés à la main.
    #[test]
    fn apres_cinq_ans_retrait_partiel() {
        // Plan de 20 000 € dont 12 000 € versés : 40 % de gain. Retrait de 5 000 € : 2 000 € de gain,
        // 18,6 % = 372 € de prélèvements sociaux, pas d'impôt sur le revenu, 4 628 € nets, plan ouvert.
        let s = simuler(e(20_000), e(12_000), e(5_000), d("2019-03-01"), d("2026-11-28")).unwrap();
        assert_eq!((s.part_de_gain, s.impot_revenu, s.prelevements_sociaux, s.net), (e(2_000), e(0), e(372), e(4_628)));
        assert!(s.cinq_ans && !s.cloture && !s.approximatif);
        assert_eq!(s.date_cinq_ans, d("2024-03-01"));
    }

    #[test]
    fn avant_cinq_ans_cloture() {
        // Même plan ouvert en 2023 : 12,8 % + 18,6 % = 31,4 % de 2 000 € = 256 + 372 = 628 € ; le plan est clos.
        let s = simuler(e(20_000), e(12_000), e(5_000), d("2023-01-10"), d("2026-11-28")).unwrap();
        assert_eq!((s.impot_revenu, s.prelevements_sociaux, s.net), (e(256), e(372), e(4_372)));
        assert!(!s.cinq_ans && s.cloture);
        assert_eq!(s.date_cinq_ans, d("2028-01-10"));
        // Le jour du cinquième anniversaire, le plan a 5 ans.
        assert!(simuler(e(20_000), e(12_000), e(5_000), d("2023-01-10"), d("2028-01-10")).unwrap().cinq_ans);
    }

    #[test]
    fn plan_en_perte_et_retrait_total() {
        let s = simuler(e(9_000), e(10_000), e(9_000), d("2019-01-01"), d("2026-11-28")).unwrap();
        assert_eq!((s.part_de_gain, s.impot_revenu, s.prelevements_sociaux, s.net), (e(0), e(0), e(0), e(9_000)));
        assert_eq!(s.gain_du_plan, e(-1_000));
        assert!(s.cloture, "retrait de toute la valeur = clôture");
    }

    #[test]
    fn arrondis_au_centime() {
        // Gain 1/3 : retrait 100 € → 33,33 € de gain ; PS 18,6 % = 6,19938 → 6,20 €.
        let s = simuler(e(300), e(200), e(100), d("2015-01-01"), d("2026-11-28")).unwrap();
        assert_eq!((s.part_de_gain.cents(), s.prelevements_sociaux.cents(), s.net.cents()), (3_333, 620, 9_380));
        assert!(s.approximatif, "plan ouvert avant 2018");
    }

    #[test]
    fn taux_selon_la_date() {
        assert_eq!(taux_prelevements_sociaux(d("2025-12-31")), Rate::from_micro(172_000));
        assert_eq!(taux_prelevements_sociaux(d("2026-01-01")), Rate::from_micro(186_000));
        let s = simuler(e(20_000), e(12_000), e(5_000), d("2019-03-01"), d("2025-06-01")).unwrap();
        assert_eq!(s.prelevements_sociaux, e(344));
    }

    #[test]
    fn erreurs() {
        let o = d("2019-01-01");
        let j = d("2026-11-28");
        assert_eq!(simuler(e(100), e(50), e(0), o, j), Err(ErreurRetrait::MontantInvalide));
        assert_eq!(simuler(e(100), e(50), e(101), o, j), Err(ErreurRetrait::SuperieurALaValeur));
        assert_eq!(simuler(e(0), e(50), e(1), o, j), Err(ErreurRetrait::ValeurInvalide));
        assert_eq!(simuler(e(100), Money::from_cents(-1), e(1), o, j), Err(ErreurRetrait::VersementsInvalides));
        assert_eq!(simuler(e(100), e(50), e(1), j, o), Err(ErreurRetrait::AvantOuverture));
    }

    /// Montants générés : jamais de dépassement, impôt + prélèvements ≤ 31,4 % de la part de gain, net ≥ 0,
    /// part de gain ≤ retrait.
    #[test]
    fn proprietes() {
        let mut x: u64 = 0x0005_EA7E_7A17;
        let mut alea = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        for _ in 0..2_000 {
            let valeur = Money::from_cents(1 + alea(1_000_000_000) as i64);
            let versements = Money::from_cents(alea(1_500_000_000) as i64);
            let retrait = Money::from_cents(1 + alea(valeur.cents() as u64) as i64);
            let ouverture = Date::depuis_jours_unix(Date::ymd(2000, 1, 1).jours_unix() + alea(9_000) as i64);
            let s = simuler(valeur, versements, retrait, ouverture, Date::ymd(2026, 11, 28)).unwrap();
            assert!(s.part_de_gain.cents() >= 0 && s.part_de_gain.cents() <= retrait.cents());
            assert!(s.impot_revenu.cents() + s.prelevements_sociaux.cents() <= s.part_de_gain.cents() * 314 / 1000 + 2);
            assert!(s.net.cents() >= 0);
        }
    }
}
