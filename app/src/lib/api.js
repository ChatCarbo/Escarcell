import { invoke } from '@tauri-apps/api/core';

// Tauri v2 : les noms d'arguments des commandes passent en camelCase côté JavaScript ;
// les champs des structures restent en snake_case.
export const api = {
  ajouterOperation: (operation) => invoke('ajouter_operation', { operation }),
  supprimerOperation: (id) => invoke('supprimer_operation', { id }),
  tableauDeBord: () => invoke('tableau_de_bord'),
  // Livrets
  livrets: () => invoke('livrets'),
  ouvrirLivret: (typeLivret) => invoke('ouvrir_livret', { typeLivret }),
  supprimerInteretsReleve: (compteId, annee) => invoke('supprimer_interets_releve', { compteId, annee }),
  conseilLivret: (typeLivret, sens, date, montantCents) => invoke('conseil_livret', { typeLivret, sens, date, montantCents }),
  repartirLivrets: (sens, montantCents) => invoke('repartir_livrets', { sens, montantCents }),
  // PEA : suivi de lignes
  // enveloppe : 'PEA' (par défaut) ou 'PEA_PME'.
  positions: (enveloppe = 'PEA') => invoke('positions', { enveloppe }),
  ajouterPosition: (saisie) => invoke('ajouter_position', { saisie }),
  modifierPosition: (id, quantiteMicro, pruMicro, pays) => invoke('modifier_position', { id, quantiteMicro, pruMicro, pays }),
  supprimerPosition: (id) => invoke('supprimer_position', { id }),
  actualiserCours: (enveloppe = 'PEA') => invoke('actualiser_cours', { enveloppe }),
  saisirCours: (symbole, coursMicro, enveloppe = 'PEA') => invoke('saisir_cours', { symbole, coursMicro, enveloppe }),
  chercherTitres: (requete) => invoke('chercher_titres', { requete }),
  analyseTitre: (symbole, periode, intervalle) => invoke('analyse_titre', { symbole, periode, intervalle }),
  retenues: () => invoke('retenues'),
  definirRetenue: (pays, tauxMicro) => invoke('definir_retenue', { pays, tauxMicro }),
  // Alertes et événements
  evenements: () => invoke('evenements'),
  ajouterEvenement: (saisie) => invoke('ajouter_evenement', { saisie }),
  supprimerEvenement: (id) => invoke('supprimer_evenement', { id }),
  // Nouvelles versions
  verifierMiseAJour: () => invoke('verifier_mise_a_jour'),
  verificationAuto: (activer) => invoke('verification_auto', { activer }),
  // Préférences d'affichage (0.6.5) : { theme, page }
  preferencesInterface: () => invoke('preferences_interface'),
  definirPreferenceInterface: (cle, valeur) => invoke('definir_preference_interface', { cle, valeur }),
  // Recherche globale (Ctrl + K) : locale ; fixes = pages du menu et actions rapides.
  rechercheGlobale: (requete, fixes) => invoke('recherche_globale', { requete, fixes }),
  // Mode démo (0.6.5)
  etatDemo: () => invoke('etat_demo'),
  entrerDemo: () => invoke('entrer_demo'),
  quitterDemo: () => invoke('quitter_demo'),
  // Sauvegarde automatique (0.7)
  etatSauvegardeAuto: () => invoke('etat_sauvegarde_auto'),
  verifierDossierAuto: (dossier) => invoke('verifier_dossier_auto', { dossier }),
  activerSauvegardeAuto: (dossier, motDePasse) => invoke('activer_sauvegarde_auto', { dossier, motDePasse }),
  changerMotDePasseAuto: (motDePasse) => invoke('changer_mot_de_passe_auto', { motDePasse }),
  desactiverSauvegardeAuto: () => invoke('desactiver_sauvegarde_auto'),
  acquitterSauvegardeAuto: () => invoke('acquitter_sauvegarde_auto'),
  restaurerPointAuto: (fichier, motDePasse) => invoke('restaurer_point_auto', { fichier, motDePasse }),
  // Réglages
  emplacementDonnees: () => invoke('emplacement_donnees'),
  sauvegarder: (chemin) => invoke('sauvegarder', { chemin }),
  restaurer: (chemin, motDePasse) => invoke('restaurer', { chemin, motDePasse: motDePasse || null }),
  sauvegarderChiffre: (chemin, motDePasse) => invoke('sauvegarder_chiffre', { chemin, motDePasse }),
  lireSauvegarde: (chemin, motDePasse) => invoke('lire_sauvegarde', { chemin, motDePasse: motDePasse || null }),
  toutEffacer: (confirmation) => invoke('tout_effacer', { confirmation }),
  // Import CSV
  champsImport: () => invoke('champs_import'),
  // releve : { livret, solde_depart_cents } pour un relevé de livret exporté par une banque, sinon null.
  analyserImport: (chemin, correspondance, inclureDoublons, releve = null) =>
    invoke('analyser_import', { chemin, correspondance: correspondance ?? null, inclureDoublons: !!inclureDoublons, releve }),
  importer: (chemin, correspondance, inclureDoublons, releve = null) =>
    invoke('importer', { chemin, correspondance: correspondance ?? null, inclureDoublons: !!inclureDoublons, releve }),
  correspondances: () => invoke('correspondances'),
  enregistrerCorrespondance: (nom, colonnes) => invoke('enregistrer_correspondance', { nom, colonnes }),
  supprimerCorrespondance: (nom) => invoke('supprimer_correspondance', { nom }),
  enregistrerModele: (chemin) => invoke('enregistrer_modele', { chemin }),
  calendrierDividendes: (annee, enveloppe = 'PEA') => invoke('calendrier_dividendes', { annee: annee ?? null, enveloppe }),
  enregistrerDividende: (symbole, date, montantCents, enveloppe = 'PEA') =>
    invoke('enregistrer_dividende', { symbole, date, montantCents, enveloppe }),
  ignorerDividende: (symbole, date) => invoke('ignorer_dividende', { symbole, date }),
  supprimerDividende: (id) => invoke('supprimer_dividende', { id }),
  syntheseEpargne: () => invoke('synthese_epargne'),
  // Évolution du patrimoine : periode '1a', '3a', '5a' ou 'tout'.
  evolutionPatrimoine: (periode) => invoke('evolution_patrimoine', { periode }),
  ajouterValorisation: (date, enveloppe, valeurCents, periode) =>
    invoke('ajouter_valorisation', { date, enveloppe, valeurCents, periode }),
  supprimerValorisation: (date, enveloppe, periode) => invoke('supprimer_valorisation', { date, enveloppe, periode }),
  // Référentiel des valeurs Euronext (0.6)
  etatReferentiel: () => invoke('etat_referentiel'),
  importerReferentiel: (chemin) => invoke('importer_referentiel', { chemin }),
  telechargerReferentiel: () => invoke('telecharger_referentiel'),
  importerListePeaPme: (chemin) => invoke('importer_liste_pea_pme', { chemin }),
  rechercherValeurs: (requete) => invoke('rechercher_valeurs', { requete }),
  // plan : 'pea' ou 'pme' ; valeur : 'oui', 'non' ou null (retour au calcul)
  forcerEligibilite: (isin, plan, valeur) => invoke('forcer_eligibilite', { isin, plan, valeur }),
  // Fiche d'une valeur (0.6)
  ficheValeur: (isin, actualiser = false, horsLigne = false) => invoke('fiche_valeur', { isin, actualiser, horsLigne }),
  enregistrerExercice: (isin, saisie) => invoke('enregistrer_exercice', { isin, saisie }),
  supprimerExercice: (isin, annee) => invoke('supprimer_exercice', { isin, annee }),
  enregistrerNotes: (isin, these, avantages) => invoke('enregistrer_notes', { isin, these, avantages }),
  enregistrerProfilSociete: (isin, profilSaisi) => invoke('enregistrer_profil_societe', { isin, profilSaisi }),
  // Critères personnels et liste de surveillance (0.6)
  catalogueMesures: () => invoke('catalogue_mesures'),
  criteres: () => invoke('criteres'),
  ajouterCritere: (critere) => invoke('ajouter_critere', { critere }),
  activerCritere: (id, actif) => invoke('activer_critere', { id, actif }),
  supprimerCritere: (id) => invoke('supprimer_critere', { id }),
  ajouterSurveillance: (isin, mic) => invoke('ajouter_surveillance', { isin, mic }),
  retirerSurveillance: (isin) => invoke('retirer_surveillance', { isin }),
  tableauSuivi: () => invoke('tableau_suivi'),
  // Simulation d'un achat et plan de versements (0.6)
  simulerAchat: (isin, enveloppe, montantCents, financement) =>
    invoke('simuler_achat', { isin, enveloppe, montantCents, financement }),
  planVersements: (enveloppe) => invoke('plan_versements', { enveloppe }),
  apercuPlanVersements: (enveloppe, plan, cibles, planProgramme) =>
    invoke('apercu_plan_versements', { enveloppe, plan, cibles, planProgramme }),
  enregistrerMonPlan: (enveloppe, plan, cibles, planProgramme) =>
    invoke('enregistrer_mon_plan', { enveloppe, plan, cibles, planProgramme }),
  // Tracés sur les graphiques (0.6)
  tracesGraphique: (cle, tsBougies) => invoke('traces_graphique', { cle, tsBougies }),
  ajouterTrace: (cle, outil, unite, points, tsBougies, couleur, epaisseur) =>
    invoke('ajouter_trace', { cle, outil, unite, points, tsBougies, couleur, epaisseur }),
  modifierStyleTrace: (id, couleur, epaisseur) => invoke('modifier_style_trace', { id, couleur, epaisseur }),
  supprimerTrace: (id) => invoke('supprimer_trace', { id }),
  aimanter: (ouverture, haut, bas, cloture, curseur) => invoke('aimanter', { ouverture, haut, bas, cloture, curseur }),
  repartitionPea: (enveloppe = 'PEA') => invoke('repartition_pea', { enveloppe }),
  repartitionGlobale: (avecLivrets = false) => invoke('repartition_globale', { avecLivrets }),
  positionsTousPlans: () => invoke('positions_tous_plans'),
  reperes: (periode) => invoke('reperes', { periode }),
  choisirReperes: (codes, periode) => invoke('choisir_reperes', { codes, periode }),
  actualiserReperes: (periode) => invoke('actualiser_reperes', { periode }),
  definirReglagesRepartition: (reglages, enveloppe = 'PEA') => invoke('definir_reglages_repartition', { reglages, enveloppe }),
  definirVentilation: (symbole, axe, parts) => invoke('definir_ventilation', { symbole, axe, parts }),
  guideExposition: (symbole) => invoke('guide_exposition', { symbole }),
  enregistrerExposition: (symbole, date, pays, secteurs, appliquerA) =>
    invoke('enregistrer_exposition', { symbole, date, pays, secteurs, appliquerA }),
  courtage: (enveloppe = 'PEA') => invoke('courtage', { enveloppe }),
  definirCourtage: (enveloppe, formule, tranches = null, ordreMinimumCents = null) =>
    invoke('definir_courtage', { enveloppe, formule, tranches, ordreMinimumCents }),
  proposerReequilibrage: (montantCents, avecVentes, enveloppe = 'PEA') =>
    invoke('proposer_reequilibrage', { montantCents, avecVentes, enveloppe }),
  donneesRetraitPea: (enveloppe = 'PEA') => invoke('donnees_retrait_pea', { enveloppe }),
  simulerPer: (demande) => invoke('simuler_per', { demande }),
  simulerRetraitPea: (demande) => invoke('simuler_retrait_pea', { demande }),
  reglagesSynthese: () => invoke('reglages_synthese'),
  definirReglagesSynthese: (reglages) => invoke('definir_reglages_synthese', { reglages }),
  masquerMontants: () => invoke('masquer_montants'),
  definirMasquage: (masquer) => invoke('definir_masquage', { masquer }),
  corrigerTitre: (symbole, secteur, etfLarge) => invoke('corriger_titre', { symbole, secteur: secteur ?? null, etfLarge: etfLarge ?? null }),
  analyserFichier: (chemin, enveloppe = 'PEA') => invoke('analyser_fichier', { chemin, enveloppe }),
  importerPositions: (chemin, supprimerAbsentes, enveloppe = 'PEA') =>
    invoke('importer_positions', { chemin, supprimerAbsentes: !!supprimerAbsentes, enveloppe }),
};

export const TYPES = {
  LIVRET_A: 'Livret A',
  LDDS: 'LDDS',
  LEP: 'LEP',
  PEA: 'PEA',
  PEA_PME: 'PEA-PME',
};

/** Pays des sociétés (retenue à la source sur les dividendes), dans l'ordre de l'écran Paramètres. */
export const PAYS = {
  FR: 'France', DE: 'Allemagne', AT: 'Autriche', BE: 'Belgique', DK: 'Danemark', ES: 'Espagne', FI: 'Finlande',
  IE: 'Irlande', IT: 'Italie', LU: 'Luxembourg', NL: 'Pays-Bas', NO: 'Norvège', PL: 'Pologne', PT: 'Portugal',
  CZ: 'Tchéquie', SE: 'Suède', GR: 'Grèce',
};
