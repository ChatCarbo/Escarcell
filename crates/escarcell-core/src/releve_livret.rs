//! Relevé de livret exporté par une banque (CSV ou classeur) : date, libellé et montant (signé, ou en colonnes
//! débit et crédit), parfois solde. Le relevé ne dit pas de quel livret il s'agit : l'utilisateur le choisit.
//!
//! Le relevé est converti au format d'import d'€scarcell (date, compte, type, montant, libellé), puis contrôlé
//! comme un import ordinaire (plafond, solde, doublons, copie de sécurité). Choix :
//! - date : la **date de valeur** si le relevé la donne (c'est celle que suit €scarcell), sinon la date
//!   d'opération ;
//! - un crédit est un versement, un débit un retrait ;
//! - les intérêts (libellé contenant « intérêt », « rémunération » ou « capitalisation ») sont reconnus : ils ne
//!   sont pas importés, €scarcell les calcule et les compare ;
//! - les lignes sans date ou sans montant (titres, soldes, totaux) sont ignorées ;
//! - solde de départ : saisi par l'utilisateur, sinon déduit de la colonne de solde du relevé (solde après la
//!   première opération − son montant).

use crate::import_csv::{detecter_decimale, lire_date, lire_nombre, normaliser, CompteImport, Enregistrement};
use crate::{Date, Money};

/// Colonnes reconnues d'un relevé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Colonnes {
    pub date_operation: Option<usize>,
    pub date_valeur: Option<usize>,
    pub libelle: Option<usize>,
    pub montant: Option<usize>,
    pub debit: Option<usize>,
    pub credit: Option<usize>,
    pub solde: Option<usize>,
}

impl Colonnes {
    fn date(&self) -> Option<usize> {
        self.date_valeur.or(self.date_operation)
    }

    fn complet(&self) -> bool {
        self.date().is_some() && (self.montant.is_some() || self.debit.is_some() || self.credit.is_some())
    }
}

fn colonnes(entetes: &[String]) -> Colonnes {
    let mut c = Colonnes::default();
    for (i, e) in entetes.iter().enumerate() {
        let n = normaliser(e);
        let compact: String = n.chars().filter(|c| *c != '_').collect();
        let place = |slot: &mut Option<usize>| {
            if slot.is_none() {
                *slot = Some(i);
            }
        };
        if compact.starts_with("date") || compact == "jour" {
            if compact.contains("val") {
                place(&mut c.date_valeur);
            } else {
                place(&mut c.date_operation);
            }
        } else if compact.contains("debit") {
            place(&mut c.debit);
        } else if compact.contains("credit") {
            place(&mut c.credit);
        } else if compact.starts_with("solde") || compact.contains("balance") {
            place(&mut c.solde);
        } else if compact.starts_with("montant") || compact == "amount" || compact == "somme" {
            place(&mut c.montant);
        } else if compact.starts_with("libelle")
            || compact == "label"
            || compact.starts_with("description")
            || compact.starts_with("intitule")
            || compact.starts_with("detail")
            || compact == "operation"
            || compact == "nature"
        {
            place(&mut c.libelle);
        }
    }
    c
}

/// Cherche l'en-tête d'un relevé dans les 30 premières lignes.
pub fn reconnaitre(lignes: &[Enregistrement]) -> Option<(usize, Colonnes)> {
    lignes.iter().take(30).enumerate().find_map(|(i, l)| {
        let entetes: Vec<String> = l.champs.iter().map(|c| c.trim().to_string()).collect();
        let c = colonnes(&entetes);
        c.complet().then_some((i, c))
    })
}

/// Intérêts versés par la banque, reconnus au libellé.
pub fn est_interet(libelle: &str) -> bool {
    let n = normaliser(libelle);
    n.contains("interet") || n.contains("remuneration") || n.contains("capitalisation")
}

/// Opération lue dans un relevé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LigneReleve {
    /// Numéro de la ligne dans le fichier.
    pub numero: usize,
    pub date: Date,
    pub libelle: String,
    /// Positif : crédit ; négatif : débit.
    pub montant: Money,
    pub solde: Option<Money>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Releve {
    pub colonnes: Colonnes,
    pub lignes: Vec<LigneReleve>,
    /// Lignes sans date ou sans montant (titres, soldes, totaux).
    pub ignorees: usize,
    /// Montants illisibles : (numéro de ligne, message).
    pub erreurs: Vec<(usize, String)>,
}

/// Lit un relevé. `sep` : séparateur de champs du fichier (pour deviner le séparateur décimal).
pub fn lire(lignes: &[Enregistrement], sep: char) -> Result<Releve, String> {
    let (debut, c) = reconnaitre(lignes).ok_or(
        "Relevé non reconnu : il faut au moins une colonne de date et une colonne de montant (ou débit et crédit).",
    )?;
    let corps = &lignes[debut + 1..];
    let get = |l: &Enregistrement, i: Option<usize>| -> String {
        i.and_then(|i| l.champs.get(i)).map(|s| s.trim().to_string()).unwrap_or_default()
    };
    let numeriques: Vec<String> =
        corps.iter().flat_map(|l| [get(l, c.montant), get(l, c.debit), get(l, c.credit), get(l, c.solde)]).collect();
    let dec = detecter_decimale(numeriques.iter().map(String::as_str), sep);
    let mut res = Releve { colonnes: c, lignes: Vec::new(), ignorees: 0, erreurs: Vec::new() };
    for l in corps {
        let Some(date) = lire_date(&get(l, c.date())).or_else(|| lire_date(&get(l, c.date_operation))) else {
            res.ignorees += 1;
            continue;
        };
        let nombre = |i| lire_nombre(&get(l, i), dec, 2);
        let montant = match (c.montant, nombre(c.montant), nombre(c.debit), nombre(c.credit)) {
            (Some(_), Ok(Some(m)), _, _) => Ok(Some(m)),
            (Some(_), Err(e), _, _) => Err(e),
            (_, _, Err(e), _) | (_, _, _, Err(e)) => Err(e),
            (_, _, Ok(d), Ok(cr)) => {
                let total = cr.map_or(0, i64::abs) - d.map_or(0, i64::abs);
                Ok((d.is_some() || cr.is_some()).then_some(total))
            }
        };
        match montant {
            Err(e) => res.erreurs.push((l.ligne, e)),
            Ok(None) | Ok(Some(0)) => res.ignorees += 1,
            Ok(Some(m)) => res.lignes.push(LigneReleve {
                numero: l.ligne,
                date,
                libelle: get(l, c.libelle),
                montant: Money::from_cents(m),
                solde: nombre(c.solde).ok().flatten().map(Money::from_cents),
            }),
        }
    }
    Ok(res)
}

/// Solde avant la première opération, déduit de la colonne de solde : solde après la première opération (dans
/// l'ordre chronologique) − son montant. Un relevé peut être trié du plus récent au plus ancien : à date égale,
/// on suit l'ordre du fichier, retourné s'il est décroissant.
pub fn solde_de_depart(r: &Releve) -> Option<(Date, Money)> {
    let premiere = r.lignes.first()?;
    let derniere = r.lignes.last()?;
    let decroissant = premiere.date > derniere.date;
    let plus_ancienne = if decroissant {
        r.lignes.iter().rev().min_by_key(|l| l.date)?
    } else {
        r.lignes.iter().min_by_key(|l| l.date)?
    };
    let solde = plus_ancienne.solde?;
    let avant = solde - plus_ancienne.montant;
    (avant.cents() >= 0).then_some((plus_ancienne.date, avant))
}

fn montant_fr(m: Money) -> String {
    let c = m.cents().abs();
    format!("{},{:02}", c / 100, c % 100)
}

/// Relevé converti au format d'import d'€scarcell (en-tête compris, numéros de ligne d'origine conservés).
/// `solde_depart` : saisi par l'utilisateur ; sinon déduit du relevé quand c'est possible.
pub fn convertir(r: &Releve, compte: CompteImport, solde_depart: Option<Money>) -> Vec<Enregistrement> {
    let mut res = vec![Enregistrement {
        ligne: 0,
        champs: ["date", "compte", "type", "montant", "libelle"].iter().map(|s| s.to_string()).collect(),
    }];
    let premiere_date = r.lignes.iter().map(|l| l.date).min();
    let depart = match (solde_depart, premiere_date) {
        (Some(s), Some(d)) => Some((d, s)),
        (Some(_), None) => None,
        (None, _) => solde_de_depart(r),
    };
    if let Some((d, s)) = depart.filter(|(_, s)| s.cents() > 0) {
        res.push(Enregistrement {
            ligne: 0,
            champs: vec![
                d.to_string(),
                compte.libelle().into(),
                "solde".into(),
                montant_fr(s),
                "Solde avant la première opération du relevé".into(),
            ],
        });
    }
    for l in &r.lignes {
        let type_ = if est_interet(&l.libelle) {
            "interets"
        } else if l.montant.cents() > 0 {
            "versement"
        } else {
            "retrait"
        };
        res.push(Enregistrement {
            ligne: l.numero,
            champs: vec![
                l.date.to_string(),
                compte.libelle().into(),
                type_.into(),
                montant_fr(l.montant),
                l.libelle.clone(),
            ],
        });
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import_csv::{detecter_separateur, lire_csv};

    fn tableau(texte: &str) -> (Vec<Enregistrement>, char) {
        let sep = detecter_separateur(texte);
        (lire_csv(texte, sep), sep)
    }

    fn d(s: &str) -> Date {
        s.parse().unwrap()
    }

    /// Export de type BoursoBank : montant signé, solde, plus récent d'abord.
    #[test]
    fn montant_signe_et_solde() {
        let (t, sep) = tableau(
            "dateOp;dateVal;label;category;amount;accountbalance\n\
             2026-03-02;2026-03-02;VIR SEPA RETRAIT;Virement;-500,00;10 700,00\n\
             2025-12-31;2025-12-31;INTERETS 2025;Epargne;200,00;11 200,00\n\
             2025-06-10;2025-06-10;VIR SEPA M DUPONT;Virement;1 000,00;11 000,00\n",
        );
        let r = lire(&t, sep).unwrap();
        assert_eq!(r.colonnes.date_valeur, Some(1));
        assert_eq!(r.lignes.len(), 3);
        assert_eq!(r.lignes[0].montant, Money::from_cents(-50_000));
        assert_eq!(solde_de_depart(&r), Some((d("2025-06-10"), Money::from_euros(10_000))));
        let c = convertir(&r, CompteImport::LivretA, None);
        let types: Vec<&str> = c.iter().skip(1).map(|e| e.champs[2].as_str()).collect();
        assert_eq!(types, vec!["solde", "retrait", "interets", "versement"]);
        assert_eq!(
            c[1].champs,
            vec!["2025-06-10", "Livret A", "solde", "10000,00", "Solde avant la première opération du relevé"]
        );
        assert_eq!(c[2].champs[3], "500,00");
        assert_eq!(c[2].ligne, 2, "numéro de ligne d'origine conservé");
    }

    /// Export de type Fortuneo : lignes de titre, colonnes débit et crédit, date de valeur.
    #[test]
    fn debit_credit_et_lignes_de_titre() {
        let (t, sep) = tableau(
            "Livret A n° 123;;;;\n\
             Période du 01/01/2026 au 30/11/2026;;;;\n\
             Date opération;Date valeur;Libellé;Débit;Crédit\n\
             15/01/2026;16/01/2026;VIREMENT RECU;;1 500,00\n\
             03/02/2026;03/02/2026;VIREMENT EMIS;-200,00;\n\
             ;;Solde au 30/11/2026;;1 300,00\n",
        );
        let r = lire(&t, sep).unwrap();
        assert_eq!(r.lignes.len(), 2);
        assert_eq!(r.ignorees, 1);
        assert_eq!(r.lignes[0].date, d("2026-01-16"), "date de valeur");
        assert_eq!(r.lignes[1].montant, Money::from_cents(-20_000), "débit négatif ou positif : retrait");
        assert_eq!(solde_de_depart(&r), None, "pas de colonne de solde");
        // Solde de départ saisi : daté du jour de la première opération.
        let c = convertir(&r, CompteImport::Ldds, Some(Money::from_euros(3_000)));
        assert_eq!(c[1].champs[..4], ["2026-01-16", "LDDS", "solde", "3000,00"]);
    }

    #[test]
    fn non_reconnu_et_erreurs() {
        let (t, sep) = tableau("nom;prenom\na;b\n");
        assert!(lire(&t, sep).is_err());
        let (t, sep) = tableau("date;montant\n01/03/2026;abc\n02/03/2026;10,00\n");
        let r = lire(&t, sep).unwrap();
        assert_eq!(r.erreurs.len(), 1);
        assert_eq!(r.lignes.len(), 1);
        assert!(est_interet("Intérêts créditeurs 2025") && est_interet("REMUNERATION") && !est_interet("VIR SEPA"));
    }
}
