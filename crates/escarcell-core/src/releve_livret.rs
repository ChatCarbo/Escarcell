//! Relevé de livret exporté par une banque (CSV ou classeur) : date, libellé et montant (signé, ou en colonnes
//! débit et crédit), parfois solde. Le relevé ne dit pas de quel livret il s'agit : l'utilisateur le choisit.
//!
//! Le relevé est converti au format d'import d'€scarcell (date, compte, type, montant, libellé), puis contrôlé
//! comme un import ordinaire (plafond, solde, doublons, copie de sécurité). Choix :
//! - date : la **date de valeur** si le relevé la donne (c'est celle que suit €scarcell), sinon la date
//!   d'opération ;
//! - un crédit est un versement, un débit un retrait ;
//! - les intérêts (libellé contenant « intérêt », « inter. bruts », « rémunération » ou « capitalisation », ou
//!   catégorie « revenus d'épargne ») sont reconnus : ils ne sont pas importés, €scarcell les calcule et les
//!   compare ;
//! - les lignes sans date ou sans montant (titres, soldes, totaux) sont ignorées ;
//! - solde de départ : saisi par l'utilisateur, sinon déduit de la colonne de solde du relevé (solde le plus
//!   récent − somme de toutes les opérations du relevé, intérêts compris) ;
//! - le livret est reconnu au nom du compte quand le relevé le donne (« LIVRET DEVELOPPEMENT DURABLE
//!   SOLIDAIRE » → LDDS) ;
//! - export BoursoBank en classeur, sans ligne d'en-tête : colonnes reconnues à leur position (date
//!   d'opération, date de valeur, libellé, …, catégorie parente, montant, …, nom du compte, solde).

use crate::import_csv::{
    detecter_decimale, lire_date, lire_nombre, normaliser, CompteImport, Decimale, Enregistrement,
};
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
    pub categorie: Option<usize>,
    /// Nom du compte (BoursoBank : « accountLabel »).
    pub compte: Option<usize>,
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
    let mut soldes = Vec::new();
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
            soldes.push(i);
        } else if compact == "accountlabel"
            || compact == "libellecompte"
            || compact == "compte"
            || compact.starts_with("libelleducompte")
            || compact.starts_with("intituleducompte")
            || compact.starts_with("nomducompte")
        {
            place(&mut c.compte);
        } else if compact.starts_with("categor") {
            place(&mut c.categorie);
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
    // Colonnes « solde » : la dernière est le solde du compte. Sans colonne de montant, deux colonnes « Solde »
    // (export Excel de BoursoBank, dont la colonne du montant s'intitule aussi « Solde ») : la première est le
    // montant de l'opération.
    match (c.montant, soldes.as_slice()) {
        (None, [m, .., s]) => {
            c.montant = Some(*m);
            c.solde = Some(*s);
        }
        (_, [.., s]) => c.solde = Some(*s),
        _ => {}
    }
    c
}

/// Export BoursoBank en classeur, sans en-tête : 12 colonnes (dateOp, dateVal, label, labelClean, category,
/// categoryParent, amount, comment, accountNum, accountLabel, accountBalance, pointé).
fn boursobank_sans_entete(l: &Enregistrement) -> Option<Colonnes> {
    let f = |i: usize| l.champs.get(i).map(|s| s.trim()).unwrap_or("");
    let nombre = |s: &str| !s.is_empty() && lire_nombre(s, Decimale::Virgule, 2).is_ok_and(|n| n.is_some());
    (l.champs.len() >= 11 && lire_date(f(0)).is_some() && lire_date(f(1)).is_some() && nombre(f(6)) && nombre(f(10)))
        .then_some(Colonnes {
            date_operation: Some(0),
            date_valeur: Some(1),
            libelle: Some(2),
            categorie: Some(5),
            montant: Some(6),
            compte: Some(9),
            solde: Some(10),
            ..Colonnes::default()
        })
}

/// Cherche l'en-tête d'un relevé dans les 30 premières lignes. Rend l'indice de la première ligne de données
/// et les colonnes.
pub fn reconnaitre(lignes: &[Enregistrement]) -> Option<(usize, Colonnes)> {
    let avec_entete = lignes.iter().take(30).enumerate().find_map(|(i, l)| {
        let entetes: Vec<String> = l.champs.iter().map(|c| c.trim().to_string()).collect();
        let c = colonnes(&entetes);
        c.complet().then_some((i + 1, c))
    });
    avec_entete.or_else(|| lignes.first().and_then(boursobank_sans_entete).map(|c| (0, c)))
}

/// Intérêts versés par la banque, reconnus au libellé ou à la catégorie.
pub fn est_interet(libelle: &str, categorie: &str) -> bool {
    let n: String = normaliser(libelle).chars().filter(|c| *c != '_').collect();
    let c: String = normaliser(categorie).chars().filter(|c| *c != '_').collect();
    n.contains("interet")
        || n.contains("interbrut")
        || n.contains("remuneration")
        || n.contains("capitalisation")
        || (c.contains("revenu") && c.contains("epargne"))
}

/// Livret reconnu au nom du compte.
pub fn livret_du_nom(nom: &str) -> Option<CompteImport> {
    let n: String = normaliser(nom).chars().filter(|c| *c != '_').collect();
    if n.contains("livreta") {
        Some(CompteImport::LivretA)
    } else if n.contains("developpementdurable") || n == "ldds" || n == "ldd" {
        Some(CompteImport::Ldds)
    } else if n.contains("epargnepopulaire") || n == "lep" {
        Some(CompteImport::Lep)
    } else {
        None
    }
}

/// Opération lue dans un relevé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LigneReleve {
    /// Numéro de la ligne dans le fichier.
    pub numero: usize,
    pub date: Date,
    pub libelle: String,
    pub categorie: String,
    /// Nom du compte, si le relevé le donne.
    pub compte: String,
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
    let (debut, c) = reconnaitre(lignes).ok_or_else(|| {
        let premiere = lignes.first().map(|l| l.champs.join(" | ")).unwrap_or_default();
        format!(
            "Relevé non reconnu : il faut au moins une colonne de date et une colonne de montant (ou débit et crédit). Première ligne lue : « {} ».",
            premiere.chars().take(200).collect::<String>()
        )
    })?;
    let corps = &lignes[debut.min(lignes.len())..];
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
                categorie: get(l, c.categorie),
                compte: get(l, c.compte),
                montant: Money::from_cents(m),
                solde: nombre(c.solde).ok().flatten().map(Money::from_cents),
            }),
        }
    }
    Ok(res)
}

/// Solde avant la première opération, déduit de la colonne de solde : solde le plus récent − somme de toutes
/// les opérations du relevé (intérêts compris). Le solde le plus récent est celui de la ligne la plus récente
/// (à date égale : la première du fichier s'il est trié du plus récent au plus ancien, la dernière sinon).
/// Rend la date de la première opération et le solde.
pub fn solde_de_depart(r: &Releve) -> Option<(Date, Money)> {
    let premiere = r.lignes.first()?;
    let derniere = r.lignes.last()?;
    let decroissant = premiere.date > derniere.date;
    let recente = if decroissant {
        r.lignes.iter().rev().max_by_key(|l| l.date)?
    } else {
        r.lignes.iter().max_by_key(|l| l.date)?
    };
    let total: i64 = r.lignes.iter().map(|l| l.montant.cents()).sum();
    let avant = Money::from_cents(recente.solde?.cents() - total);
    let date = r.lignes.iter().map(|l| l.date).min()?;
    (avant.cents() >= 0).then_some((date, avant))
}

/// Livret reconnu au nom du compte des lignes du relevé (le même pour toutes).
pub fn livret_detecte(r: &Releve) -> Option<CompteImport> {
    let mut noms = r.lignes.iter().map(|l| l.compte.as_str()).filter(|n| !n.is_empty());
    let premier = noms.next()?;
    let livret = livret_du_nom(premier)?;
    noms.all(|n| livret_du_nom(n) == Some(livret)).then_some(livret)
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
        let type_ = if est_interet(&l.libelle, &l.categorie) {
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
        assert!(
            est_interet("Intérêts créditeurs 2025", "")
                && est_interet("REMUNERATION", "")
                && !est_interet("VIR SEPA", "")
        );
        assert!(est_interet("*INTER.BRUTS 31/12/25", "") && est_interet("Divers", "Revenus d'épargne"));
        assert_eq!(livret_du_nom("LIVRET DEVELOPPEMENT DURABLE SOLIDAIRE"), Some(CompteImport::Ldds));
        assert_eq!(livret_du_nom("Livret A"), Some(CompteImport::LivretA));
        assert_eq!(livret_du_nom("Compte courant"), None);
    }

    /// Export BoursoBank en classeur (cellules converties en texte), sans en-tête : soldes de fin de journée,
    /// deux opérations le premier jour, intérêts au 31/12, plus récent d'abord.
    #[test]
    fn boursobank_classeur_sans_entete() {
        let l = |n: usize, op: &str, val: &str, lib: &str, parent: &str, m: &str, solde: &str| Enregistrement {
            ligne: n,
            champs: [
                op,
                val,
                lib,
                lib,
                "cat",
                parent,
                m,
                "",
                "00020680814",
                "LIVRET DEVELOPPEMENT DURABLE SOLIDAIRE",
                solde,
                "Non",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        };
        let t = vec![
            l(
                1,
                "2026-10-28",
                "2026-10-28",
                "VIR Virement depuis Compte Courant",
                "Mouvements internes créditeurs",
                "1400",
                "11000",
            ),
            l(2, "2026-01-02", "2025-12-31", "*INTER.BRUTS 31/12/25", "Revenus d'épargne", "248,06", "9600"),
            l(
                3,
                "2025-03-10",
                "2025-03-10",
                "VIR Virement depuis LIVRET DEVELOPPEMEN",
                "Mouvements internes débiteurs",
                "-2648,06",
                "9351,94",
            ),
            l(
                4,
                "2022-03-01",
                "2022-03-01",
                "VIR Versement initial LDD",
                "Mouvements internes créditeurs",
                "10",
                "12000",
            ),
            l(
                5,
                "2022-03-01",
                "2022-03-01",
                "VIR Virement de Jerome CUVILLIER",
                "Mouvements internes créditeurs",
                "11990",
                "12000",
            ),
        ];
        let (debut, c) = reconnaitre(&t).unwrap();
        assert_eq!((debut, c.montant, c.solde, c.compte), (0, Some(6), Some(10), Some(9)));
        let r = lire(&t, ';').unwrap();
        assert_eq!(r.lignes.len(), 5);
        assert_eq!(r.lignes[1].date, d("2025-12-31"), "intérêts à la date de valeur");
        assert_eq!(livret_detecte(&r), Some(CompteImport::Ldds));
        // 11 000 − (1 400 + 248,06 − 2 648,06 + 10 + 11 990) = 0 : livret ouvert par ce relevé.
        assert_eq!(solde_de_depart(&r), Some((d("2022-03-01"), Money::ZERO)));
        let conv = convertir(&r, CompteImport::Ldds, None);
        let types: Vec<&str> = conv.iter().skip(1).map(|e| e.champs[2].as_str()).collect();
        assert_eq!(types, vec!["versement", "interets", "retrait", "versement", "versement"]);
    }

    /// En-tête réel de l'export Excel BoursoBank : deux colonnes « Solde », la première étant le montant.
    #[test]
    fn boursobank_deux_colonnes_solde() {
        let entete = "Date Opération;Date Valeur;Libellé;Libellé Suggéré;Catégorie;Catégorie Parente;Solde;Commentaire;Numéro Compte;Libellé Compte;Solde;Pointage";
        let (t, sep) = tableau(&format!(
            "{entete}\n\
             2026-10-28;2026-10-28;VIR Virement depuis Compte Courant;Vir;Mouvements internes créditeurs;Mouvements internes créditeurs;1400;;00020680814;LIVRET DEVELOPPEMENT DURABLE SOLIDAIRE;11000;Non\n\
             2026-01-02;2025-12-31;*INTER.BRUTS 31/12/25;Intérêts Bruts;Revenus épargne bancaire (Livret A, PEL…);Revenus d'épargne;248,06;;00020680814;LIVRET DEVELOPPEMENT DURABLE SOLIDAIRE;9600;Non\n"
        ));
        let (debut, c) = reconnaitre(&t).unwrap();
        assert_eq!(debut, 1);
        assert_eq!(
            (c.montant, c.solde, c.compte, c.libelle, c.categorie),
            (Some(6), Some(10), Some(9), Some(2), Some(4))
        );
        let r = lire(&t, sep).unwrap();
        assert_eq!(r.lignes[0].montant, Money::from_euros(1_400));
        assert_eq!(livret_detecte(&r), Some(CompteImport::Ldds));
        assert!(est_interet(&r.lignes[1].libelle, &r.lignes[1].categorie));
    }
}
