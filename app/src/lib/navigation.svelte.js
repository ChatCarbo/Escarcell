// Menu et navigation (0.6.5). Structure fixe : ni masquage ni réordonnancement par l'utilisateur.
// Chaque page a une adresse stable (#/identifiant) : elle sert à la recherche (Ctrl + K) et au retour sur la
// dernière page ouverte au redémarrage. Une fonction pas encore livrée n'a pas d'entrée.
import { api } from './api.js';

/** Groupes du menu, dans l'ordre d'affichage. `groupe` : titre discret (aucun pour le tableau de bord). */
export const MENU = [
  { groupe: null, entrees: [{ id: 'tableau', libelle: 'Tableau de bord', icone: 'accueil', synonymes: ['accueil', 'synthèse', 'mon épargne', 'résumé'] }] },
  {
    groupe: 'Patrimoine',
    entrees: [
      { id: 'livrets', libelle: 'Livrets', icone: 'livret', synonymes: ['épargne réglementée', 'quinzaines', 'virements'] },
      { id: 'pea', libelle: 'PEA', icone: 'pea', synonymes: ["plan d'épargne en actions", 'portefeuille', 'lignes', 'cours'] },
      { id: 'pea-pme', libelle: 'PEA-PME', icone: 'pme', synonymes: ['pme', 'eti'] },
      { id: 'positions', libelle: 'Positions', icone: 'positions', synonymes: ['toutes les lignes', 'lignes', 'portefeuille', 'titres', 'actions détenues'] },
    ],
  },
  {
    groupe: 'Analyses',
    entrees: [
      { id: 'analyse-actions', libelle: 'Analyse des actions', icone: 'analyse', synonymes: ['recherche', 'valeurs', 'euronext', 'fiche', 'critères', 'surveillance', 'éligibilité', 'fondamentaux', 'ratios'] },
      { id: 'repartition', libelle: 'Répartition', icone: 'repartition', synonymes: ['allocation', 'rééquilibrage', 'diversification', 'secteurs', 'pays'] },
      { id: 'dividendes', libelle: 'Dividendes', icone: 'dividendes', synonymes: ['calendrier', 'coupons', 'détachement', 'rendement'] },
      { id: 'evolution', libelle: 'Évolution du patrimoine', icone: 'evolution', synonymes: ['historique', 'courbe', 'valeurs passées', 'inflation', 'euros constants', 'repères', 'indices', 'cac 40', 'msci world', 's&p 500'] },
    ],
  },
  { groupe: 'Outils', entrees: [{ id: 'fiscalite', libelle: 'Fiscalité', icone: 'retrait', synonymes: ['retrait du PEA', 'impôt', 'prélèvements sociaux', 'clôture', 'simulateur', 'PER', "plan d'épargne retraite", 'tranche', 'défiscaliser', 'déduction'] }] },
];

/** Entrées du bas du menu. */
export const MENU_BAS = [
  { id: 'parametres', libelle: 'Paramètres', icone: 'parametres', synonymes: ['réglages', 'préférences', 'thème', 'retenues à la source'] },
  { id: 'sauvegarde', libelle: 'Sauvegarde', icone: 'sauvegarde', synonymes: ['restaurer', 'restauration', 'chiffrement', 'tout effacer'] },
  { id: 'aide', libelle: 'Aide et à propos', icone: 'aide', synonymes: ['version', 'nouvelle version', 'documentation', 'guide', 'licence'] },
];

export const PAGES = [...MENU.flatMap((g) => g.entrees), ...MENU_BAS];
const ACCUEIL = 'tableau';
/** Anciennes adresses (0.8 : « Retrait du PEA » devient un onglet de « Fiscalité »). */
const ALIAS = { 'retrait-pea': 'fiscalite' };
const existe = (id) => PAGES.some((p) => p.id === id);
const vraie = (id) => ALIAS[id] ?? id;
export const libellePage = (id) => PAGES.find((p) => p.id === id)?.libelle ?? '';

/** Page affichée, menu ouvert (petits écrans), enveloppe choisie pour Répartition, Dividendes et Retrait.
 *  Recherche globale (0.6.5) : fenêtre ouverte, fiche ouverte depuis un résultat ({ isin, analyse }), livret
 *  à montrer, texte à reprendre dans Analyse des actions, message de la dernière action rapide. */
export const navigation = $state({
  page: ACCUEIL,
  menuOuvert: false,
  enveloppe: 'PEA',
  /** Répartition (0.7.5) : tous les plans (par défaut) ou l'enveloppe choisie. */
  repartitionTous: true,
  /** Fiscalité (0.8) : onglet « retrait » ou « per ». */
  fiscalite: 'retrait',
  recherche: false,
  fiche: /** @type {{ isin: string, analyse: boolean } | null} */ (null),
  livret: /** @type {string | null} */ (null),
  requeteAnalyse: /** @type {string | null} */ (null),
  notice: /** @type {{ classe: string, texte: string, page?: string } | null} */ (null),
});

const depuisAdresse = () => {
  const id = vraie(location.hash.replace(/^#\/?/, ''));
  return existe(id) ? id : null;
};

/**
 * Ouvre une page. `enveloppe` : 'PEA' ou 'PEA_PME', pour les pages qui en dépendent.
 * @param {string} id
 * @param {{ enveloppe?: string, onglet?: string }} [options]
 */
export function aller(id, { enveloppe, onglet } = {}) {
  id = vraie(id);
  if (!existe(id)) return;
  if (id === 'fiscalite' && onglet) navigation.fiscalite = onglet;
  if (enveloppe === 'PEA' || enveloppe === 'PEA_PME') {
    navigation.enveloppe = enveloppe;
    navigation.repartitionTous = false; // arrivée depuis une page de plan : ce plan
  }
  navigation.menuOuvert = false;
  if (navigation.page !== id) {
    navigation.notice = null;
    navigation.page = id;
    if (depuisAdresse() !== id) history.pushState(null, '', `#/${id}`);
    window.scrollTo(0, 0);
    api.definirPreferenceInterface('page', id).catch(() => {
      // Dernière page non mémorisée : sans conséquence, l'application rouvrira le tableau de bord.
    });
  }
}

/** Au démarrage : adresse de la fenêtre, sinon dernière page ouverte, sinon le tableau de bord. */
export function initialiserNavigation(dernierePage) {
  const id = depuisAdresse() ?? (existe(vraie(dernierePage)) ? vraie(dernierePage) : ACCUEIL);
  navigation.page = id;
  history.replaceState(null, '', `#/${id}`);
  // Boutons Précédent et Suivant (souris, clavier) : la page suit l'adresse.
  window.addEventListener('popstate', () => {
    const p = depuisAdresse();
    if (p) {
      navigation.page = p;
      navigation.menuOuvert = false;
    }
  });
}
