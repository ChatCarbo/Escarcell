//! Répartition du PEA par axe (enveloppe, classe d'actifs, secteur, pays, ligne) et rééquilibrage vers une
//! allocation cible. Calcul d'aide à la décision : rien n'est transmis, rien n'est enregistré hors réglages.

use escarcell_core::repartition::{self as rep, Titre};
use escarcell_core::{Money, Rate};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::enveloppe::Enveloppe;
use crate::portefeuille::LigneDto;
use crate::store::Store;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

pub const INCONNU: &str = "Inconnu";
pub const NON_VENTILE: &str = "Non ventilé";
const AXES: [(&str, &str); 5] = [
    ("enveloppe", "Enveloppe"),
    ("classe", "Classe d'actifs"),
    ("secteur", "Secteur"),
    ("pays", "Pays"),
    ("ligne", "Ligne"),
];
/// Axes sur lesquels on peut fixer une cible : ceux du PEA.
const AXES_REEQUILIBRAGE: [&str; 4] = ["classe", "secteur", "pays", "ligne"];
const AXES_VENTILES: [&str; 2] = ["secteur", "pays"];

const AXE: &str = "axe";
const TOLERANCE: &str = "tolerance_micro";
const MASQUES: &str = "masquer_non_classes";

/// Clé d'un réglage de répartition : propre à chaque enveloppe (« repartition.* » pour le PEA, pour garder les
/// réglages de la 0.4 ; « repartition_pea_pme.* » pour le PEA-PME).
fn cle(env: Enveloppe, nom: &str) -> String {
    match env {
        Enveloppe::Pea => format!("repartition.{nom}"),
        Enveloppe::PeaPme => format!("repartition_pea_pme.{nom}"),
    }
}
const TOLERANCE_DEFAUT: i64 = 50_000;
/// Catégories hors cible et hors calcul des écarts.
const NEUTRES: [&str; 2] = [INCONNU, NON_VENTILE];

fn cle_cible(env: Enveloppe, axe: &str) -> String {
    cle(env, &format!("cible.{axe}"))
}

fn cle_ventilation(axe: &str, symbole: &str) -> String {
    format!("ventilation.{axe}.{symbole}")
}

/// Nom français d'un code pays ; le code lui-même s'il n'est pas dans la liste.
pub fn nom_pays(code: &str) -> String {
    let n = match code {
        "FR" => "France",
        "US" => "États-Unis",
        "DE" => "Allemagne",
        "NL" => "Pays-Bas",
        "IT" => "Italie",
        "ES" => "Espagne",
        "BE" => "Belgique",
        "LU" => "Luxembourg",
        "IE" => "Irlande",
        "PT" => "Portugal",
        "AT" => "Autriche",
        "FI" => "Finlande",
        "SE" => "Suède",
        "DK" => "Danemark",
        "NO" => "Norvège",
        "CH" => "Suisse",
        "GB" => "Royaume-Uni",
        "JP" => "Japon",
        "CN" => "Chine",
        "CA" => "Canada",
        "GR" => "Grèce",
        "PL" => "Pologne",
        "AU" => "Australie",
        "HK" => "Hong Kong",
        "IL" => "Israël",
        "NZ" => "Nouvelle-Zélande",
        "SG" => "Singapour",
        _ => return code.to_string(),
    };
    n.to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PartDto {
    pub categorie: String,
    pub part_micro: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CibleAxeDto {
    pub axe: String,
    pub parts: Vec<PartDto>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ReglagesRepartition {
    pub axe: String,
    pub cibles: Vec<CibleAxeDto>,
    pub tolerance_micro: i64,
    /// Axes dont l'affichage masque « Inconnu » et « Non ventilé » (parts calculées sur le reste).
    #[serde(default)]
    pub masquer_non_classes: Vec<String>,
}

fn lire_parts(texte: &str) -> Vec<PartDto> {
    texte
        .lines()
        .filter_map(|l| {
            let (c, m) = l.split_once('\t')?;
            Some(PartDto { categorie: c.to_string(), part_micro: m.trim().parse().ok()? })
        })
        .collect()
}

fn ecrire_parts(parts: &[PartDto]) -> String {
    parts.iter().map(|p| format!("{}\t{}", p.categorie, p.part_micro)).collect::<Vec<_>>().join("\n")
}

fn entier(db: &Store, cle: &str) -> Resultat<Option<i64>> {
    Ok(db.parametre(cle).map_err(err)?.and_then(|v| v.parse().ok()))
}

pub(crate) fn lire_reglages(db: &Store, env: Enveloppe) -> Resultat<ReglagesRepartition> {
    let axe = db.parametre(&cle(env, AXE)).map_err(err)?.filter(|a| AXES_REEQUILIBRAGE.contains(&a.as_str()));
    let mut cibles = Vec::new();
    for a in AXES_REEQUILIBRAGE {
        if let Some(t) = db.parametre(&cle_cible(env, a)).map_err(err)? {
            let parts = lire_parts(&t);
            if !parts.is_empty() {
                cibles.push(CibleAxeDto { axe: a.to_string(), parts });
            }
        }
    }
    Ok(ReglagesRepartition {
        axe: axe.unwrap_or_else(|| "classe".into()),
        cibles,
        tolerance_micro: entier(db, &cle(env, TOLERANCE))?.unwrap_or(TOLERANCE_DEFAUT),
        masquer_non_classes: db
            .parametre(&cle(env, MASQUES))
            .map_err(err)?
            .map(|t| t.split(',').filter(|a| AXES_VENTILES.contains(a)).map(String::from).collect())
            .unwrap_or_default(),
    })
}

fn nom_reserve(c: &str) -> bool {
    c.eq_ignore_ascii_case(INCONNU) || c.eq_ignore_ascii_case(NON_VENTILE)
}

/// Contrôle et normalise une liste de parts : catégories non vides (60 caractères au plus), sans doublon,
/// parts de 0 à 100 %. `somme_exacte` : la somme doit faire 100 % (cible) ; sinon au plus 100 % (ventilation).
fn normaliser(parts: &[PartDto], somme_exacte: bool, quoi: &str) -> Resultat<Vec<PartDto>> {
    let mut res: Vec<PartDto> = Vec::new();
    for p in parts {
        let c: String = p.categorie.trim().chars().take(60).collect();
        if p.part_micro == 0 && c.is_empty() {
            continue;
        }
        if c.is_empty() {
            return Err(format!("{quoi} : chaque part doit avoir un nom."));
        }
        if nom_reserve(&c) {
            return Err(format!("{quoi} : « {c} » est réservé à ce qui n'est pas classé."));
        }
        if !(0..=1_000_000).contains(&p.part_micro) {
            return Err(format!("{quoi} : chaque part va de 0 à 100 %."));
        }
        if res.iter().any(|r| r.categorie.to_lowercase() == c.to_lowercase()) {
            return Err(format!("{quoi} : « {c} » apparaît deux fois."));
        }
        if p.part_micro > 0 {
            res.push(PartDto { categorie: c, part_micro: p.part_micro });
        }
    }
    let somme: i64 = res.iter().map(|p| p.part_micro).sum();
    if somme_exacte && !res.is_empty() && somme != 1_000_000 {
        return Err(format!("{quoi} : le total doit faire 100 % (actuellement {:.2} %).", somme as f64 / 1e4));
    }
    if !somme_exacte && somme > 1_000_000 {
        return Err(format!("{quoi} : le total dépasse 100 %."));
    }
    Ok(res)
}

fn ecrire_reglages(db: &Store, env: Enveloppe, r: &ReglagesRepartition) -> Resultat<()> {
    if !AXES_REEQUILIBRAGE.contains(&r.axe.as_str()) {
        return Err("Axe de rééquilibrage inconnu.".into());
    }
    if !(0..=500_000).contains(&r.tolerance_micro) {
        return Err("Tolérance : de 0 à 50 points.".into());
    }
    let mut cibles = Vec::new();
    for c in &r.cibles {
        if !AXES_REEQUILIBRAGE.contains(&c.axe.as_str()) {
            return Err("Axe de cible inconnu.".into());
        }
        cibles.push((c.axe.clone(), normaliser(&c.parts, true, "Allocation cible")?));
    }
    db.definir_parametre(&cle(env, AXE), &r.axe).map_err(err)?;
    db.definir_parametre(&cle(env, TOLERANCE), &r.tolerance_micro.to_string()).map_err(err)?;
    let masques: Vec<&str> =
        r.masquer_non_classes.iter().map(String::as_str).filter(|a| AXES_VENTILES.contains(a)).collect();
    db.definir_parametre(&cle(env, MASQUES), &masques.join(",")).map_err(err)?;
    for (axe, parts) in cibles {
        if parts.is_empty() {
            db.supprimer_parametre(&cle_cible(env, &axe)).map_err(err)?;
        } else {
            db.definir_parametre(&cle_cible(env, &axe), &ecrire_parts(&parts)).map_err(err)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn definir_reglages_repartition(
    etat: State<'_, Etat>,
    reglages: ReglagesRepartition,
    enveloppe: Option<String>,
) -> Resultat<()> {
    ecrire_reglages(&etat.db(), Enveloppe::lire(enveloppe.as_deref())?, &reglages)
}

pub(crate) fn ecrire_ventilation(db: &Store, symbole: &str, axe: &str, parts: &[PartDto]) -> Resultat<()> {
    if !AXES_VENTILES.contains(&axe) {
        return Err("Seuls le secteur et le pays se ventilent.".into());
    }
    let parts = normaliser(parts, false, "Ventilation")?;
    let cle = cle_ventilation(axe, symbole);
    if parts.is_empty() {
        db.supprimer_parametre(&cle).map_err(err)
    } else {
        db.definir_parametre(&cle, &ecrire_parts(&parts)).map_err(err)
    }
}

#[tauri::command]
pub fn definir_ventilation(etat: State<'_, Etat>, symbole: String, axe: String, parts: Vec<PartDto>) -> Resultat<()> {
    let db = etat.db();
    ecrire_ventilation(&db, &symbole, &axe, &parts)?;
    // Saisie libre (0.8) : la provenance d'une saisie guidée ne vaut plus.
    db.definir_parametre(&crate::expositions::cle_source(&symbole), "saisie libre").map_err(err)?;
    db.supprimer_parametre(&crate::expositions::cle_date(&symbole)).map_err(err)
}

/// Ligne du PEA réduite à ce dont la répartition a besoin.
#[derive(Clone, Debug)]
pub struct Ligne {
    pub isin: Option<String>,
    pub symbole: String,
    pub nom: String,
    pub pays: Option<String>,
    pub quantite_micro: i64,
    /// Prix d'un titre, en millionièmes d'euro (dernier cours, sinon PRU).
    pub prix_micro: i64,
    pub valeur_cents: i64,
}

impl From<&LigneDto> for Ligne {
    fn from(l: &LigneDto) -> Self {
        Ligne {
            isin: l.isin.clone(),
            symbole: l.symbole.clone(),
            nom: l.nom.clone(),
            pays: l.pays.clone(),
            quantite_micro: l.quantite_micro,
            prix_micro: l.cours_micro.unwrap_or(l.pru_micro),
            valeur_cents: l.valeur_cents,
        }
    }
}

pub(crate) fn est_etf(db: &Store, l: &Ligne) -> Resultat<bool> {
    let p = db.profil(&l.symbole).map_err(err)?.unwrap_or_default();
    Ok(match p.type_.as_deref() {
        Some(t) => t == "ETF",
        None => crate::synthese::type_d_apres_le_nom(&l.nom) == "ETF",
    })
}

/// Ventilation d'une ligne sur un axe du PEA (la somme fait exactement 100 %).
fn parts(db: &Store, l: &Ligne, axe: &str) -> Resultat<Vec<(String, Rate)>> {
    let etf = est_etf(db, l)?;
    let seule = |c: String| vec![(c, Rate::from_micro(1_000_000))];
    Ok(match axe {
        "classe" => seule(if etf { "ETF".into() } else { "Actions".into() }),
        "ligne" => seule(l.symbole.clone()),
        // Même société dans le PEA et le PEA-PME : même ISIN, une seule entreprise.
        "entreprise" => seule(cle_entreprise(l)),
        "secteur" | "pays" if etf => {
            let v = db
                .parametre(&cle_ventilation(axe, &l.symbole))
                .map_err(err)?
                .map(|t| lire_parts(&t))
                .unwrap_or_default();
            let mut res: Vec<(String, Rate)> = v
                .into_iter()
                .filter(|p| p.part_micro > 0)
                .map(|p| (p.categorie, Rate::from_micro(p.part_micro)))
                .collect();
            let somme: i64 = res.iter().map(|p| p.1.micro()).sum();
            if somme > 1_000_000 {
                return Ok(seule(NON_VENTILE.into()));
            }
            if somme < 1_000_000 {
                res.push((NON_VENTILE.into(), Rate::from_micro(1_000_000 - somme)));
            }
            res
        }
        "secteur" => {
            let p = db.profil(&l.symbole).map_err(err)?.unwrap_or_default();
            seule(p.secteur_manuel.or(p.secteur).unwrap_or_else(|| INCONNU.into()))
        }
        "pays" => seule(l.pays.as_deref().map(nom_pays).unwrap_or_else(|| INCONNU.into())),
        _ => return Err("Axe inconnu.".into()),
    })
}

fn titres(db: &Store, lignes: &[Ligne], axe: &str) -> Resultat<Vec<Titre>> {
    lignes
        .iter()
        .map(|l| {
            Ok(Titre {
                valeur: Money::from_cents(l.valeur_cents.max(0)),
                prix: Money::from_cents((l.prix_micro.max(0) + 5_000) / 10_000),
                quantite: l.quantite_micro.max(0) / 1_000_000,
                parts: parts(db, l, axe)?,
            })
        })
        .collect()
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct CategorieDto {
    pub cle: String,
    pub libelle: String,
    pub valeur_cents: i64,
    pub part_micro: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct AxeDto {
    pub axe: String,
    pub libelle: String,
    pub categories: Vec<CategorieDto>,
    pub reequilibrable: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EtfDto {
    pub symbole: String,
    pub nom: String,
    pub secteur: Vec<PartDto>,
    pub pays: Vec<PartDto>,
    /// Provenance de la ventilation (0.8) : « MSCI World Index (MSCI), saisie », « saisie libre »…
    pub source: Option<String>,
    /// Date des données de l'indice (AAAA-MM-JJ).
    pub date: Option<String>,
    /// Plus de 6 mois : à mettre à jour (mention, sans notification).
    pub ancienne: bool,
    /// ETF conseillé dont l'indice a une saisie guidée.
    pub guidee: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct EcartDto {
    pub cle: String,
    pub libelle: String,
    pub valeur_cents: i64,
    pub part_micro: i64,
    pub cible_micro: i64,
    pub ecart_micro: i64,
    pub hors_tolerance: bool,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct RepartitionDto {
    pub axes: Vec<AxeDto>,
    pub etfs: Vec<EtfDto>,
    pub reglages: ReglagesRepartition,
    /// Écarts à la cible de l'axe choisi, s'il a une cible.
    pub ecarts: Option<Vec<EcartDto>>,
}

fn cle_entreprise(l: &Ligne) -> String {
    l.isin.clone().unwrap_or_else(|| l.symbole.clone())
}

fn libelle(lignes: &[Ligne], axe: &str, cle: &str) -> String {
    let nom = |f: &dyn Fn(&Ligne) -> bool| lignes.iter().find(|l| f(l)).map(|l| l.nom.clone());
    match axe {
        "ligne" => nom(&|l| l.symbole == cle),
        "entreprise" => nom(&|l| cle_entreprise(l) == cle),
        _ => None,
    }
    .unwrap_or_else(|| cle.to_string())
}

fn categories(total: i64, valeurs: Vec<(String, Money)>, lignes: &[Ligne], axe: &str) -> Vec<CategorieDto> {
    let mut c: Vec<CategorieDto> = valeurs
        .into_iter()
        .map(|(cle, v)| CategorieDto {
            libelle: libelle(lignes, axe, &cle),
            part_micro: if total > 0 { (v.cents() as i128 * 1_000_000 / total as i128) as i64 } else { 0 },
            valeur_cents: v.cents(),
            cle,
        })
        .collect();
    c.sort_by(|a, b| nom_reserve(&a.cle).cmp(&nom_reserve(&b.cle)).then(b.valeur_cents.cmp(&a.valeur_cents)));
    if ["secteur", "pays"].contains(&axe) && !c.iter().any(|x| x.cle == INCONNU) {
        // La part « inconnu » est toujours montrée.
        c.push(CategorieDto { cle: INCONNU.into(), libelle: INCONNU.into(), valeur_cents: 0, part_micro: 0 });
    }
    c
}

fn cible_de(r: &ReglagesRepartition, axe: &str) -> Option<Vec<(String, Rate)>> {
    r.cibles
        .iter()
        .find(|c| c.axe == axe)
        .map(|c| c.parts.iter().map(|p| (p.categorie.clone(), Rate::from_micro(p.part_micro))).collect())
}

fn ecarts_dto(lignes: &[Ligne], axe: &str, e: Vec<rep::Ecart>) -> Vec<EcartDto> {
    e.into_iter()
        .map(|x| EcartDto {
            libelle: libelle(lignes, axe, &x.categorie),
            cle: x.categorie,
            valeur_cents: x.valeur.cents(),
            part_micro: x.part.micro(),
            cible_micro: x.cible.micro(),
            ecart_micro: x.ecart,
            hors_tolerance: x.hors_tolerance,
        })
        .collect()
}

/// Calcul à partir des lignes de l'enveloppe et des valeurs de toutes les enveloppes (livrets, PEA, PEA-PME).
pub fn calculer(db: &Store, env: Enveloppe, lignes: &[Ligne], enveloppes: &[(&str, i64)]) -> Resultat<RepartitionDto> {
    let r = lire_reglages(db, env)?;
    let mut axes = Vec::new();
    for (axe, lib) in AXES {
        let cats = if axe == "enveloppe" {
            let v: Vec<(String, Money)> =
                enveloppes.iter().map(|(n, c)| (n.to_string(), Money::from_cents((*c).max(0)))).collect();
            categories(v.iter().map(|(_, m)| m.cents()).sum(), v, lignes, axe)
        } else {
            let mut v = rep::repartir(&titres(db, lignes, axe)?).map_err(err)?;
            let masquer = r.masquer_non_classes.iter().any(|a| a == axe);
            if masquer {
                v.retain(|(c, _)| !nom_reserve(c));
            }
            let total = v.iter().map(|(_, m)| m.cents()).sum();
            let mut c = categories(total, v, lignes, axe);
            if masquer {
                c.retain(|x| !nom_reserve(&x.cle));
            }
            c
        };
        axes.push(AxeDto {
            axe: axe.into(),
            libelle: lib.into(),
            categories: cats,
            reequilibrable: AXES_REEQUILIBRAGE.contains(&axe),
        });
    }
    let mut etfs = Vec::new();
    for l in lignes {
        if est_etf(db, l)? {
            let v = |axe| -> Resultat<Vec<PartDto>> {
                Ok(db
                    .parametre(&cle_ventilation(axe, &l.symbole))
                    .map_err(err)?
                    .map(|t| lire_parts(&t))
                    .unwrap_or_default())
            };
            let (source, date, ancienne) =
                crate::expositions::provenance(db, &l.symbole, crate::commands::aujourd_hui())?;
            etfs.push(EtfDto {
                symbole: l.symbole.clone(),
                nom: l.nom.clone(),
                secteur: v("secteur")?,
                pays: v("pays")?,
                source,
                date,
                ancienne,
                guidee: l.isin.as_deref().and_then(escarcell_core::expositions::etf).is_some(),
            });
        }
    }
    let ecarts = match cible_de(&r, &r.axe) {
        Some(c) => {
            let v = rep::repartir(&titres(db, lignes, &r.axe)?).map_err(err)?;
            Some(ecarts_dto(
                lignes,
                &r.axe,
                rep::ecarts(&v, &c, Rate::from_micro(r.tolerance_micro), &NEUTRES).map_err(err)?,
            ))
        }
        None => None,
    };
    Ok(RepartitionDto { axes, etfs, reglages: r, ecarts })
}

fn lignes_de(etat: &Etat, env: Enveloppe) -> Resultat<Vec<Ligne>> {
    Ok(crate::portefeuille::portefeuille(etat, env)?.lignes.iter().map(Ligne::from).collect())
}

/// Répartition d'un plan, avec la cible et le rééquilibrage.
pub fn par_plan(etat: &Etat, enveloppe: Option<String>) -> Resultat<RepartitionDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    let lignes = lignes_de(etat, env)?;
    let mut enveloppes = vec![("Livrets", total_livrets(etat)?)];
    for e in [Enveloppe::Pea, Enveloppe::PeaPme] {
        let v = crate::portefeuille::portefeuille(etat, e)?.valeur_cents;
        if e == Enveloppe::Pea || v > 0 {
            enveloppes.push((e.libelle(), v));
        }
    }
    calculer(&etat.db(), env, &lignes, &enveloppes)
}

#[tauri::command]
pub fn repartition_pea(etat: State<'_, Etat>, enveloppe: Option<String>) -> Resultat<RepartitionDto> {
    par_plan(&etat, enveloppe)
}

// ---------- Tous les plans (0.7.5) ----------

/// Axes de la répartition de tous les plans, en lecture seule : la cible et le rééquilibrage restent par enveloppe,
/// car un versement se fait dans un plan précis.
const AXES_GLOBAUX: [(&str, &str); 4] =
    [("classe", "Classe d'actifs"), ("secteur", "Secteur"), ("pays", "Pays"), ("entreprise", "Entreprise")];
/// Catégorie ajoutée sur chaque axe quand on inclut les livrets.
pub const LIVRETS: &str = "Livrets réglementés";

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct ConcentrationDto {
    /// Entreprise la plus présente et sa part des titres.
    pub premiere: String,
    pub premiere_micro: i64,
    pub cinq_premieres_micro: i64,
    /// Nombre d'entreprises qui font la moitié des titres.
    pub pour_moitie: usize,
    pub nombre: usize,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct RepartitionGlobaleDto {
    pub axes: Vec<AxeDto>,
    pub titres_cents: i64,
    pub livrets_cents: i64,
    pub avec_livrets: bool,
    /// Concentration des titres par entreprise (livrets jamais compris).
    pub concentration: Option<ConcentrationDto>,
    /// Nombre d'ETF détenus : chacun compte pour une seule « entreprise ».
    pub etfs: usize,
}

/// Répartition de toutes les lignes du PEA et du PEA-PME, avec ou sans les livrets.
pub fn calculer_globale(
    db: &Store,
    lignes: &[Ligne],
    livrets_cents: i64,
    avec_livrets: bool,
) -> Resultat<RepartitionGlobaleDto> {
    let livrets_cents = livrets_cents.max(0);
    let mut axes = Vec::new();
    let mut concentration = None;
    for (axe, lib) in AXES_GLOBAUX {
        let mut v = rep::repartir(&titres(db, lignes, axe)?).map_err(err)?;
        if axe == "entreprise" {
            let c = rep::concentration(&v.iter().map(|(_, m)| *m).collect::<Vec<_>>());
            concentration = c.map(|c| {
                let premiere =
                    v.iter().max_by_key(|(_, m)| *m).map(|(k, _)| libelle(lignes, axe, k)).unwrap_or_default();
                ConcentrationDto {
                    premiere,
                    premiere_micro: c.premiere.micro(),
                    cinq_premieres_micro: c.cinq_premieres.micro(),
                    pour_moitie: c.pour_moitie,
                    nombre: c.nombre,
                }
            });
        }
        if avec_livrets && livrets_cents > 0 {
            v.push((LIVRETS.into(), Money::from_cents(livrets_cents)));
        }
        let total = v.iter().map(|(_, m)| m.cents()).sum();
        axes.push(AxeDto {
            axe: axe.into(),
            libelle: lib.into(),
            categories: categories(total, v, lignes, axe),
            reequilibrable: false,
        });
    }
    let mut etfs = 0;
    for l in lignes {
        if est_etf(db, l)? {
            etfs += 1;
        }
    }
    Ok(RepartitionGlobaleDto {
        axes,
        titres_cents: lignes.iter().map(|l| l.valeur_cents.max(0)).sum(),
        livrets_cents,
        avec_livrets,
        concentration,
        etfs,
    })
}

/// Total des livrets (comptes ouverts).
pub(crate) fn total_livrets(etat: &Etat) -> Resultat<i64> {
    Ok(crate::livrets::tous(etat)?.iter().filter(|l| l.compte_id.is_some()).map(|l| l.solde_cents).sum())
}

/// Répartition de tous les plans. Chaque accès à la base est pris puis rendu avant le suivant : le total des livrets
/// est calculé avant de verrouiller la base pour la répartition (un second verrou bloquerait l'application).
pub fn globale(etat: &Etat, avec_livrets: bool) -> Resultat<RepartitionGlobaleDto> {
    let mut lignes = lignes_de(etat, Enveloppe::Pea)?;
    lignes.extend(lignes_de(etat, Enveloppe::PeaPme)?);
    let livrets = total_livrets(etat)?;
    calculer_globale(&etat.db(), &lignes, livrets, avec_livrets)
}

#[tauri::command]
pub fn repartition_globale(etat: State<'_, Etat>, avec_livrets: bool) -> Resultat<RepartitionGlobaleDto> {
    globale(&etat, avec_livrets)
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct OrdreDto {
    pub symbole: String,
    pub nom: String,
    /// Positif : achat ; négatif : vente.
    pub quantite: i64,
    pub prix_cents: i64,
    pub montant_cents: i64,
    pub frais_cents: i64,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct PropositionDto {
    pub axe: String,
    pub ordres: Vec<OrdreDto>,
    pub achats_cents: i64,
    pub ventes_cents: i64,
    pub frais_cents: i64,
    pub reste_cents: i64,
    pub sans_titre: Vec<String>,
    pub ecarts_avant: Vec<EcartDto>,
    pub ecarts_apres: Vec<EcartDto>,
    /// Versements connus + montant au-delà du plafond de 150 000 €.
    pub depasse_plafond: bool,
    /// Formule de courtage utilisée (0.8).
    pub formule: String,
    /// Lignes écartées : leur ordre n'atteignait pas le montant minimal d'un ordre chez le courtier.
    pub exclus_minimum: Vec<String>,
    /// Ordre qui serait gratuit s'il est passé en premier dans le mois (formule avec ordre gratuit).
    pub ordre_gratuit: Option<OrdreGratuitDto>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
pub struct OrdreGratuitDto {
    pub symbole: String,
    pub nom: String,
    /// Frais évités, déjà comptés dans les totaux.
    pub economie_cents: i64,
}

/// Proposition pour l'axe choisi dans les réglages de l'enveloppe. `reste` : versements encore possibles sous
/// les plafonds (PEA 150 000 €, PEA + PEA-PME 225 000 €), si les versements sont connus.
pub fn proposer(
    db: &Store,
    env: Enveloppe,
    lignes: &[Ligne],
    montant_cents: i64,
    avec_ventes: bool,
    reste: Option<i64>,
) -> Resultat<PropositionDto> {
    if !(0..=crate::synthese::PLAFOND_PEA.cents()).contains(&montant_cents) {
        return Err("Montant à investir : de 0 à 150 000 €.".into());
    }
    let r = lire_reglages(db, env)?;
    let cible = cible_de(&r, &r.axe).ok_or("Fixez d'abord une allocation cible sur cet axe.")?;
    let t = titres(db, lignes, &r.axe)?;
    let tol = Rate::from_micro(r.tolerance_micro);
    let (frais, formule) = crate::courtage::frais(db, env)?;
    let p =
        rep::proposer(&t, &cible, tol, Money::from_cents(montant_cents), frais, avec_ventes, &NEUTRES).map_err(err)?;
    let avant = rep::ecarts(&rep::repartir(&t).map_err(err)?, &cible, tol, &NEUTRES).map_err(err)?;
    let apres = rep::ecarts(&p.repartition_apres, &cible, tol, &NEUTRES).map_err(err)?;
    Ok(PropositionDto {
        axe: r.axe.clone(),
        ordres: p
            .ordres
            .iter()
            .map(|o| OrdreDto {
                symbole: lignes[o.titre].symbole.clone(),
                nom: lignes[o.titre].nom.clone(),
                quantite: o.quantite,
                prix_cents: t[o.titre].prix.cents(),
                montant_cents: o.montant.cents(),
                frais_cents: o.frais.cents(),
            })
            .collect(),
        achats_cents: p.achats.cents(),
        ventes_cents: p.ventes.cents(),
        frais_cents: p.frais.cents(),
        reste_cents: p.reste.cents(),
        sans_titre: p.sans_titre.iter().map(|c| libelle(lignes, &r.axe, c)).collect(),
        ecarts_avant: ecarts_dto(lignes, &r.axe, avant),
        ecarts_apres: ecarts_dto(lignes, &r.axe, apres),
        depasse_plafond: reste.is_some_and(|r| montant_cents > r),
        formule,
        exclus_minimum: p.exclus_minimum.iter().map(|&k| lignes[k].nom.clone()).collect(),
        ordre_gratuit: p.ordre_gratuit.map(|i| {
            let o = &p.ordres[i];
            OrdreGratuitDto {
                symbole: lignes[o.titre].symbole.clone(),
                nom: lignes[o.titre].nom.clone(),
                economie_cents: o.frais.cents(),
            }
        }),
    })
}

#[tauri::command]
pub fn proposer_reequilibrage(
    etat: State<'_, Etat>,
    montant_cents: i64,
    avec_ventes: bool,
    enveloppe: Option<String>,
) -> Resultat<PropositionDto> {
    reequilibrage(&etat, montant_cents, avec_ventes, enveloppe)
}

pub fn reequilibrage(
    etat: &Etat,
    montant_cents: i64,
    avec_ventes: bool,
    enveloppe: Option<String>,
) -> Resultat<PropositionDto> {
    let env = Enveloppe::lire(enveloppe.as_deref())?;
    let lignes = lignes_de(etat, env)?;
    let db = etat.db();
    // Plafond jugé seulement si les versements de l'enveloppe sont connus.
    let reste = match crate::enveloppe::versements(&db, env)? {
        Some(_) => {
            let p = crate::enveloppe::plafonds(&db, crate::commands::aujourd_hui())?;
            Some(match env {
                Enveloppe::Pea => p.reste_pea.cents(),
                Enveloppe::PeaPme => p.reste_pme.cents(),
            })
        }
        None => None,
    };
    proposer(&db, env, &lignes, montant_cents, avec_ventes, reste)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(symbole: &str, nom: &str, pays: Option<&str>, quantite: i64, prix: i64) -> Ligne {
        Ligne {
            isin: None,
            symbole: symbole.into(),
            nom: nom.into(),
            pays: pays.map(String::from),
            quantite_micro: quantite * 1_000_000,
            prix_micro: prix * 1_000_000,
            valeur_cents: quantite * prix * 100,
        }
    }

    fn part(c: &str, pct: i64) -> PartDto {
        PartDto { categorie: c.into(), part_micro: pct * 10_000 }
    }

    fn total(l: &[Ligne]) -> i64 {
        l.iter().map(|x| x.valeur_cents).sum()
    }

    fn base() -> (Store, Vec<Ligne>) {
        let db = Store::en_memoire().unwrap();
        let l = vec![
            ligne("CW8.PA", "Amundi MSCI World UCITS ETF", None, 10, 500),
            ligne("TTE.PA", "TotalEnergies", Some("FR"), 50, 60),
            ligne("AI.PA", "Air Liquide", Some("FR"), 10, 170),
        ];
        (db, l)
    }

    fn axe<'a>(r: &'a RepartitionDto, a: &str) -> &'a AxeDto {
        r.axes.iter().find(|x| x.axe == a).unwrap()
    }

    #[test]
    fn axes_inconnu_et_ventilation() {
        let (db, l) = base();
        let r = calculer(&db, Enveloppe::Pea, &l, &[("Livrets", 1_000_000), ("PEA", total(&l))]).unwrap();
        let classe = axe(&r, "classe");
        assert_eq!(classe.categories[0].cle, "ETF");
        assert_eq!(classe.categories[0].valeur_cents, 500_000);
        assert_eq!(classe.categories[1].valeur_cents, 470_000);
        // Secteurs sans profil : inconnus ; l'ETF n'est pas ventilé.
        let s = axe(&r, "secteur");
        assert!(s.categories.iter().any(|c| c.cle == NON_VENTILE && c.valeur_cents == 500_000));
        assert!(s.categories.iter().any(|c| c.cle == INCONNU && c.valeur_cents == 470_000));
        let p = axe(&r, "pays");
        assert!(p.categories.iter().any(|c| c.cle == "France" && c.valeur_cents == 470_000));
        assert!(p.categories.iter().any(|c| c.cle == INCONNU && c.valeur_cents == 0), "« Inconnu » toujours montré");
        assert_eq!(axe(&r, "enveloppe").categories.iter().map(|c| c.valeur_cents).sum::<i64>(), 1_970_000);
        assert_eq!(r.etfs.len(), 1);

        // Ventilation de l'ETF : 70 % États-Unis, 15 % Europe ; le reste non ventilé.
        ecrire_ventilation(&db, "CW8.PA", "pays", &[part("États-Unis", 70), part("Europe", 15)]).unwrap();
        let r = calculer(&db, Enveloppe::Pea, &l, &[("Livrets", 0), ("PEA", total(&l))]).unwrap();
        let p = axe(&r, "pays");
        let v = |c: &str| p.categories.iter().find(|x| x.cle == c).map(|x| x.valeur_cents);
        assert_eq!((v("États-Unis"), v("Europe"), v(NON_VENTILE)), (Some(350_000), Some(75_000), Some(75_000)));
        assert_eq!(r.etfs[0].pays.len(), 2);
        // « Non ventilé » masqué sur l'axe pays : parts calculées sur le reste.
        let mut reg = lire_reglages(&db, Enveloppe::Pea).unwrap();
        reg.masquer_non_classes = vec!["pays".into(), "classe".into()];
        ecrire_reglages(&db, Enveloppe::Pea, &reg).unwrap();
        assert_eq!(lire_reglages(&db, Enveloppe::Pea).unwrap().masquer_non_classes, vec!["pays".to_string()]);
        let r = calculer(&db, Enveloppe::Pea, &l, &[("Livrets", 0), ("PEA", total(&l))]).unwrap();
        let p = axe(&r, "pays");
        assert!(p.categories.iter().all(|c| !nom_reserve(&c.cle)));
        assert!((999_990..=1_000_000).contains(&p.categories.iter().map(|c| c.part_micro).sum::<i64>()));
        // Ventilation vidée : supprimée.
        ecrire_ventilation(&db, "CW8.PA", "pays", &[]).unwrap();
        assert!(calculer(&db, Enveloppe::Pea, &l, &[("Livrets", 0), ("PEA", total(&l))]).unwrap().etfs[0]
            .pays
            .is_empty());
    }

    #[test]
    fn controles_des_saisies() {
        let (db, _) = base();
        assert!(ecrire_ventilation(&db, "CW8.PA", "pays", &[part("US", 80), part("Europe", 30)])
            .unwrap_err()
            .contains("dépasse"));
        assert!(ecrire_ventilation(&db, "CW8.PA", "pays", &[part("Inconnu", 10)]).unwrap_err().contains("réservé"));
        assert!(ecrire_ventilation(&db, "CW8.PA", "classe", &[part("A", 10)]).is_err());
        let mut r = lire_reglages(&db, Enveloppe::Pea).unwrap();
        assert_eq!((r.axe.as_str(), r.tolerance_micro), ("classe", 50_000));
        r.cibles = vec![CibleAxeDto { axe: "classe".into(), parts: vec![part("ETF", 80), part("Actions", 10)] }];
        assert!(ecrire_reglages(&db, Enveloppe::Pea, &r).unwrap_err().contains("100 %"));
        r.cibles[0].parts = vec![part("ETF", 50), part("etf", 50)];
        assert!(ecrire_reglages(&db, Enveloppe::Pea, &r).unwrap_err().contains("deux fois"));
        r.cibles[0].parts = vec![part(" ETF ", 80), part("Actions", 20)];
        ecrire_reglages(&db, Enveloppe::Pea, &r).unwrap();
        let lu = lire_reglages(&db, Enveloppe::Pea).unwrap();
        assert_eq!(lu.cibles[0].parts, vec![part("ETF", 80), part("Actions", 20)]);
    }

    #[test]
    fn proposition_sur_la_classe() {
        let (db, l) = base();
        assert!(proposer(&db, Enveloppe::Pea, &l, 100_000, false, None).unwrap_err().contains("cible"));
        let mut r = lire_reglages(&db, Enveloppe::Pea).unwrap();
        r.cibles = vec![CibleAxeDto { axe: "classe".into(), parts: vec![part("ETF", 50), part("Actions", 50)] }];
        ecrire_reglages(&db, Enveloppe::Pea, &r).unwrap();
        // 5 000 € d'ETF, 4 700 € d'actions, 300 € à investir : la cible demande 5 000 € d'actions.
        let p = proposer(&db, Enveloppe::Pea, &l, 30_000, false, Some(10_000)).unwrap();
        assert!(p.ordres.iter().all(|o| o.symbole != "CW8.PA" && o.quantite > 0));
        assert_eq!(p.achats_cents + p.frais_cents + p.reste_cents, 30_000);
        assert!(p.depasse_plafond);
        assert!(!p.ecarts_avant[0].hors_tolerance);
        let ecart = |v: &[EcartDto]| v.iter().map(|e| e.ecart_micro.abs()).sum::<i64>();
        assert!(ecart(&p.ecarts_apres) <= ecart(&p.ecarts_avant));
        assert!(proposer(&db, Enveloppe::Pea, &l, -1, false, None).is_err());
        assert_eq!(p.formule, "Personnalisée");
        // Formule Fortuneo Starter (0.8) : 0,35 % par ordre, et un ordre d'au plus 500 € gratuit s'il est le premier du
        // mois ; les totaux ne comptent pas cette gratuité.
        crate::courtage::definir(&db, Enveloppe::Pea, "fortuneo_starter", &[], 0).unwrap();
        let p = proposer(&db, Enveloppe::Pea, &l, 30_000, false, None).unwrap();
        assert_eq!(p.formule, "Fortuneo — Starter");
        assert!(p.frais_cents > 0);
        assert_eq!(p.achats_cents + p.frais_cents + p.reste_cents, 30_000);
        let g = p.ordre_gratuit.expect("ordre gratuit possible");
        assert_eq!(g.economie_cents, p.ordres.iter().find(|o| o.symbole == g.symbole).unwrap().frais_cents);
    }

    #[test]
    fn tous_les_plans_entreprise_et_concentration() {
        let (db, mut l) = base();
        // Air Liquide aussi dans le PEA-PME (même ISIN) : une seule entreprise.
        l[2].isin = Some("FR0000120073".into());
        let mut pme = ligne("AI.PA", "Air Liquide", Some("FR"), 5, 170);
        pme.isin = Some("FR0000120073".into());
        l.push(pme);
        let r = calculer_globale(&db, &l, 1_000_000, false).unwrap();
        let e = r.axes.iter().find(|a| a.axe == "entreprise").unwrap();
        assert_eq!(e.categories.len(), 3);
        let ai = e.categories.iter().find(|c| c.cle == "FR0000120073").unwrap();
        assert_eq!((ai.libelle.as_str(), ai.valeur_cents), ("Air Liquide", 255_000));
        assert!(e.categories.iter().all(|c| c.cle != INCONNU), "pas de « Inconnu » sur l'axe entreprise");
        assert!(r.axes.iter().all(|a| !a.reequilibrable));
        assert_eq!((r.titres_cents, r.livrets_cents, r.etfs), (1_055_000, 1_000_000, 1));
        // 5 000 € d'ETF sur 10 550 € : 47,4 % ; il faut l'ETF et TotalEnergies pour atteindre la moitié.
        let c = r.concentration.as_ref().unwrap();
        assert_eq!((c.premiere.as_str(), c.premiere_micro), ("Amundi MSCI World UCITS ETF", 473_933));
        assert_eq!((c.cinq_premieres_micro, c.pour_moitie, c.nombre), (1_000_000, 2, 3));
        // Avec les livrets : une catégorie de plus sur chaque axe, la concentration ne change pas.
        let r2 = calculer_globale(&db, &l, 1_000_000, true).unwrap();
        for a in &r2.axes {
            let liv = a.categories.iter().find(|c| c.cle == LIVRETS).unwrap();
            assert_eq!(liv.valeur_cents, 1_000_000, "{}", a.axe);
            assert_eq!(a.categories.iter().map(|c| c.valeur_cents).sum::<i64>(), 2_055_000, "{}", a.axe);
        }
        assert_eq!(r2.concentration, r.concentration);
        // Sans titres : pas de concentration.
        assert_eq!(calculer_globale(&db, &[], 1_000_000, true).unwrap().concentration, None);
    }
}
