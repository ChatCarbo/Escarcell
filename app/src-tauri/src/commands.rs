//! Commandes générales appelées par l'interface : virements des livrets et tableau de bord.
//! Tous les calculs passent par `escarcell-core`. Montants en centimes, taux en millionièmes.

use std::time::{SystemTime, UNIX_EPOCH};

use escarcell_core::{Date, Money};
use serde::Serialize;
use tauri::State;

use crate::enveloppe::Enveloppe;
use crate::store::Operation;
use crate::Etat;

type Resultat<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Date du jour (UTC), sans dépendance externe.
pub fn aujourd_hui() -> Date {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    Date::depuis_jours_unix(secs.div_euclid(86_400))
}

fn date(s: &str) -> Resultat<Date> {
    s.parse().map_err(err)
}

// ---------- Virements des livrets ----------

#[tauri::command]
pub fn ajouter_operation(etat: State<'_, Etat>, mut operation: Operation) -> Resultat<i64> {
    let d = date(&operation.date)?;
    let debut = escarcell_core::params::embarque::debut();
    if d < debut {
        return Err(format!(
            "€scarcell connaît les taux des livrets depuis le {:02}/{:02}/{} : saisissez le solde à cette date plutôt que les opérations plus anciennes.",
            debut.day(),
            debut.month(),
            debut.year()
        ));
    }
    if d.jours_unix() > aujourd_hui().jours_unix() + 366 {
        return Err("La date est à plus d'un an dans le futur.".into());
    }
    operation.date = d.to_string();
    // VALORISATION : solde de départ lu sur un relevé (un seul par livret, daté avant les autres opérations).
    if !["VERSEMENT", "RETRAIT", "VALORISATION"].contains(&operation.type_.as_str()) {
        return Err(format!("type d'opération inconnu : {}", operation.type_));
    }
    if !operation.montant_cents.is_some_and(|m| m > 0) {
        return Err("Le montant doit être positif.".into());
    }
    if operation.montant_cents.is_some_and(|m| m > escarcell_core::livret::MONTANT_MAX.cents()) {
        return Err("Le montant ne peut pas dépasser 10 000 000 €.".into());
    }
    // Plafond et solde contrôlés à la date de valeur, avec toutes les opérations du livret.
    let db = etat.db();
    let type_ = type_livret(&db, operation.compte_id)?;
    // Un solde de départ ne dépasse le plafond que des intérêts capitalisés : au-delà d'une fois et demie le
    // plafond, c'est presque sûrement une erreur de saisie (un zéro de trop).
    if operation.type_ == "VALORISATION" {
        let plafond = crate::livrets::params(&type_).plafond;
        let max = plafond.cents() / 2 * 3;
        if operation.montant_cents.unwrap_or(0) > max {
            return Err(format!(
                "Un solde de départ ne peut dépasser le plafond ({plafond}) que des intérêts capitalisés : au-delà de {}, vérifiez le montant.",
                escarcell_core::Money::from_cents(max)
            ));
        }
    }
    let avant = db.operations(operation.compte_id).map_err(err)?;
    let releves = db.interets_releves(operation.compte_id).map_err(err)?;
    let mut apres = avant.clone();
    apres.push(Operation { id: 0, ..operation.clone() });
    crate::livrets::verifier_modification(&type_, &avant, &apres, &releves, true)?;
    db.ajouter_operation(&operation).map_err(err)
}

/// Type (LIVRET_A, LDDS, LEP) du compte.
fn type_livret(db: &crate::store::Store, compte_id: i64) -> Resultat<String> {
    db.comptes()
        .map_err(err)?
        .into_iter()
        .find(|c| c.id == compte_id)
        .map(|c| c.type_)
        .ok_or_else(|| "Livret introuvable.".to_string())
}

#[tauri::command]
pub fn supprimer_operation(etat: State<'_, Etat>, id: i64) -> Resultat<()> {
    let db = etat.db();
    // Retrouver le livret de l'opération, pour vérifier que sa suppression ne rend pas un retrait impossible.
    for c in db.comptes().map_err(err)? {
        let avant = db.operations(c.id).map_err(err)?;
        if avant.iter().any(|o| o.id == id) {
            let apres: Vec<Operation> = avant.iter().filter(|o| o.id != id).cloned().collect();
            let releves = db.interets_releves(c.id).map_err(err)?;
            crate::livrets::verifier_modification(&c.type_, &avant, &apres, &releves, false)?;
        }
    }
    db.supprimer_operation(id).map_err(err)
}

// ---------- Tableau de bord ----------

#[derive(Serialize)]
pub struct LigneCompte {
    pub id: i64,
    pub nom: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub valeur_cents: i64,
    /// Intérêts estimés de l'année (livrets) ou plus-value latente (PEA).
    pub complement_cents: i64,
}

/// Carte d'une enveloppe sous le bandeau (0.7.5) : remplace le camembert par enveloppe.
#[derive(Serialize)]
pub struct CarteEnveloppe {
    /// « LIVRETS », « PEA » ou « PEA_PME ».
    pub code: String,
    pub libelle: String,
    /// Page de l'interface ouverte par la carte.
    pub page: String,
    pub couleur: String,
    pub valeur_cents: i64,
    /// Part du patrimoine, en millionièmes.
    pub part_micro: i64,
    /// Livrets : intérêts estimés de l'année.
    pub interets_estimes_cents: Option<i64>,
    /// PEA, PEA-PME : plus-value latente (euros et millionièmes de l'investi), dividendes nets sur 12 mois,
    /// variation du jour.
    pub pv_cents: Option<i64>,
    pub pv_micro: Option<i64>,
    pub dividendes_nets_cents: Option<i64>,
    pub variation_jour: Option<crate::variation_jour::VariationJourDto>,
}

#[derive(Serialize)]
pub struct TableauDeBord {
    pub date: String,
    /// Patrimoine : livrets + titres.
    pub total_cents: i64,
    pub livrets_cents: i64,
    /// Valeur des titres du PEA et du PEA-PME.
    pub titres_cents: i64,
    /// Coût d'acquisition des titres (quantité × PRU), ce n'est pas le total des versements.
    pub investi_cents: i64,
    pub interets_estimes_cents: i64,
    pub pv_latente_cents: i64,
    /// Plus-value latente en millionièmes de l'investi.
    pub pv_latente_micro: i64,
    /// Dividendes annuels estimés du PEA et du PEA-PME, nets de retenues.
    pub dividendes_nets_cents: i64,
    /// Variation du jour de tous les titres.
    pub variation_jour: crate::variation_jour::VariationJourDto,
    pub cartes: Vec<CarteEnveloppe>,
    pub comptes: Vec<LigneCompte>,
    pub alertes: Vec<crate::alertes::AlerteDto>,
}

fn part(valeur: i64, total: i64) -> i64 {
    if total > 0 {
        (valeur as i128 * 1_000_000 / total as i128) as i64
    } else {
        0
    }
}

#[tauri::command]
pub fn tableau_de_bord(etat: State<'_, Etat>) -> Resultat<TableauDeBord> {
    tableau(&etat)
}

pub fn tableau(etat: &Etat) -> Resultat<TableauDeBord> {
    let jour = aujourd_hui();
    let comptes = etat.db().comptes().map_err(err)?;
    let mut lignes = Vec::new();
    let (mut livrets, mut interets) = (Money::ZERO, Money::ZERO);

    for c in &comptes {
        if !["LIVRET_A", "LDDS", "LEP"].contains(&c.type_.as_str()) {
            continue;
        }
        let ops = etat.db().operations(c.id).map_err(err)?;
        let releves = etat.db().interets_releves(c.id).map_err(err)?;
        let (v, i) = crate::livrets::valoriser(&c.type_, &ops, &releves, jour)?;
        livrets += v;
        interets += i;
        lignes.push(LigneCompte {
            id: c.id,
            nom: c.nom.clone(),
            type_: c.type_.clone(),
            valeur_cents: v.cents(),
            complement_cents: i.cents(),
        });
    }

    // PEA et PEA-PME : suivi de lignes, sans établissement.
    let (mut titres, mut investi, mut dividendes_nets) = (0i64, 0i64, 0i64);
    let mut plans = Vec::new();
    for (env, id, page, couleur) in
        [(Enveloppe::Pea, -1, "pea", "var(--env-pea)"), (Enveloppe::PeaPme, -2, "pea-pme", "var(--env-pea-pme)")]
    {
        let p = crate::portefeuille::portefeuille(etat, env)?;
        dividendes_nets += p.div_net_cents;
        if p.lignes.is_empty() {
            continue;
        }
        titres += p.valeur_cents;
        investi += p.investi_cents;
        lignes.push(LigneCompte {
            // Identifiant négatif : il ne peut pas se confondre avec un compte de livret (l'interface s'en sert
            // comme clé de liste).
            id,
            nom: env.libelle().into(),
            type_: env.code().into(),
            valeur_cents: p.valeur_cents,
            complement_cents: p.pv_cents,
        });
        plans.push((env, page, couleur, p));
    }
    let total = livrets.cents() + titres;

    let mut cartes = Vec::new();
    if lignes.iter().any(|l| l.id > 0) {
        cartes.push(CarteEnveloppe {
            code: "LIVRETS".into(),
            libelle: "Livrets réglementés".into(),
            page: "livrets".into(),
            couleur: "var(--env-livret-a)".into(),
            valeur_cents: livrets.cents(),
            part_micro: part(livrets.cents(), total),
            interets_estimes_cents: Some(interets.cents()),
            pv_cents: None,
            pv_micro: None,
            dividendes_nets_cents: None,
            variation_jour: None,
        });
    }
    for (env, page, couleur, p) in plans {
        cartes.push(CarteEnveloppe {
            code: env.code().into(),
            libelle: env.libelle().into(),
            page: page.into(),
            couleur: couleur.into(),
            valeur_cents: p.valeur_cents,
            part_micro: part(p.valeur_cents, total),
            interets_estimes_cents: None,
            pv_cents: Some(p.pv_cents),
            pv_micro: Some(p.pv_micro),
            dividendes_nets_cents: Some(p.div_net_cents),
            variation_jour: Some(p.variation_jour),
        });
    }

    let variation_jour = {
        let db = etat.db();
        let ids: Vec<i64> = db.toutes_positions().map_err(err)?.iter().map(|p| p.id).collect();
        crate::variation_jour::Variations::calculer(&db)?.ensemble(ids)
    };
    let alertes = crate::alertes::calculer(etat)?;

    Ok(TableauDeBord {
        date: jour.to_string(),
        total_cents: total,
        livrets_cents: livrets.cents(),
        titres_cents: titres,
        investi_cents: investi,
        interets_estimes_cents: interets.cents(),
        pv_latente_cents: titres - investi,
        pv_latente_micro: part(titres - investi, investi),
        dividendes_nets_cents: dividendes_nets,
        variation_jour,
        cartes,
        comptes: lignes,
        alertes,
    })
}
