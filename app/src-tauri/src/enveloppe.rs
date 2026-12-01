//! Enveloppes boursières suivies : PEA et PEA-PME. Elles partagent tout le moteur (lignes, cours, dividendes,
//! calendrier, répartition, retrait) ; seuls le plafond de versements et l'univers des titres diffèrent.

use escarcell_core::params::embarque;
use escarcell_core::plafonds_pea::{etat_plafonds, EtatPlafonds, Plan};
use escarcell_core::{Date, Money};

use crate::store::Store;

type Resultat<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enveloppe {
    Pea,
    PeaPme,
}

impl Enveloppe {
    /// Type de compte et valeur de la colonne `positions.enveloppe`.
    pub fn code(self) -> &'static str {
        match self {
            Enveloppe::Pea => "PEA",
            Enveloppe::PeaPme => "PEA_PME",
        }
    }

    pub fn libelle(self) -> &'static str {
        match self {
            Enveloppe::Pea => "PEA",
            Enveloppe::PeaPme => "PEA-PME",
        }
    }

    /// Enveloppe demandée par l'interface : `None` désigne le PEA.
    pub fn lire(code: Option<&str>) -> Resultat<Self> {
        match code.unwrap_or("PEA") {
            "PEA" => Ok(Enveloppe::Pea),
            "PEA_PME" => Ok(Enveloppe::PeaPme),
            autre => Err(format!("Enveloppe inconnue : {autre}.")),
        }
    }

    pub fn plan(self) -> Plan {
        match self {
            Enveloppe::Pea => Plan::Pea,
            Enveloppe::PeaPme => Plan::PeaPme,
        }
    }

    /// Préfixe des réglages propres à l'enveloppe (versements, date d'ouverture).
    pub fn prefixe(self) -> &'static str {
        match self {
            Enveloppe::Pea => "pea",
            Enveloppe::PeaPme => "pea_pme",
        }
    }
}

/// Versements bruts d'une enveloppe : total saisi dans les réglages, sinon versements des opérations importées.
/// Rend aussi l'origine (« saisie » ou « operations »).
pub fn versements(db: &Store, e: Enveloppe) -> Resultat<Option<(i64, &'static str)>> {
    let saisie = db
        .parametre(&format!("{}.versements_cents", e.prefixe()))
        .map_err(|x| x.to_string())?
        .and_then(|v| v.parse::<i64>().ok());
    if let Some(v) = saisie {
        return Ok(Some((v, "saisie")));
    }
    let journal = db.versements_plan(e.code()).map_err(|x| x.to_string())?;
    Ok((journal > 0).then_some((journal, "operations")))
}

/// État des plafonds du PEA et du PEA-PME à une date, d'après les versements connus (inconnus : 0).
pub fn plafonds(db: &Store, jour: Date) -> Resultat<EtatPlafonds> {
    let p = embarque::plafonds_pea();
    let v = |e| -> Resultat<Money> { Ok(Money::from_cents(versements(db, e)?.map_or(0, |(c, _)| c))) };
    Ok(etat_plafonds(
        v(Enveloppe::Pea)?,
        v(Enveloppe::PeaPme)?,
        p.pea.at(jour).copied().unwrap_or(Money::from_euros(150_000)),
        p.cumul.at(jour).copied().unwrap_or(Money::from_euros(225_000)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Position;

    fn ligne(env: &str, symbole: &str) -> Position {
        Position {
            id: 0,
            enveloppe: env.into(),
            isin: None,
            symbole: symbole.into(),
            nom: symbole.into(),
            quantite_micro: 10_000_000,
            pru_micro: 10_000_000,
            pays: Some("FR".into()),
            journal: false,
        }
    }

    #[test]
    fn lignes_et_dividendes_separes_par_enveloppe() {
        let mut db = Store::en_memoire().unwrap();
        db.ajouter_position(&ligne("PEA", "TTE.PA")).unwrap();
        db.ajouter_position(&ligne("PEA_PME", "NRO.PA")).unwrap();
        assert_eq!(db.positions("PEA").unwrap().len(), 1);
        assert_eq!(db.positions("PEA_PME").unwrap()[0].symbole, "NRO.PA");
        assert_eq!(db.toutes_positions().unwrap().len(), 2);
        db.ajouter_dividende("PEA_PME", "2026-06-01", None, "NRO.PA", 1_234, "Neurones").unwrap();
        assert!(db.dividendes_percus("PEA").unwrap().is_empty());
        assert_eq!(db.dividendes_percus("PEA_PME").unwrap()[0].montant_cents, 1_234);
        assert!(db.comptes().unwrap().iter().any(|c| c.type_ == "PEA_PME" && c.nom == "PEA-PME"));
        let pf = crate::portefeuille::calculer(&db, Enveloppe::PeaPme, "2026-11-30".parse::<Date>().unwrap()).unwrap();
        assert_eq!(pf.lignes.len(), 1);
    }

    #[test]
    fn lecture_et_plafonds() {
        assert_eq!(Enveloppe::lire(None), Ok(Enveloppe::Pea));
        assert_eq!(Enveloppe::lire(Some("PEA_PME")), Ok(Enveloppe::PeaPme));
        assert!(Enveloppe::lire(Some("CTO")).is_err());
        let db = Store::en_memoire().unwrap();
        db.definir_parametre("pea.versements_cents", "15000000").unwrap();
        let p = plafonds(&db, "2026-11-30".parse::<Date>().unwrap()).unwrap();
        assert_eq!((p.reste_pea.cents(), p.reste_pme.cents()), (0, 7_500_000));
        db.definir_parametre("pea_pme.versements_cents", "2500000").unwrap();
        assert_eq!(versements(&db, Enveloppe::PeaPme).unwrap(), Some((2_500_000, "saisie")));
        let p = plafonds(&db, "2026-11-30".parse::<Date>().unwrap()).unwrap();
        assert_eq!(p.reste_pme.cents(), 5_000_000);
    }
}
