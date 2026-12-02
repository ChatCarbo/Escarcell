// Menu et navigation (0.6.5). Structure fixe : ni masquage ni réordonnancement par l'utilisateur.
// Chaque page a une adresse stable (#/identifiant) : elle sert à la recherche (Ctrl + K) et au retour sur la
// dernière page ouverte au redémarrage. Une fonction pas encore livrée n'a pas d'entrée.
import { api } from './api.js';

/** Groupes du menu, dans l'ordre d'affichage. `groupe` : titre discret (aucun pour le tableau de bord). */
export const MENU = [
  { groupe: null, entrees: [{ id: 'tableau', libelle: 'Tableau de bord', icone: 'accueil' }] },
  {
    groupe: 'Patrimoine',
    entrees: [
      { id: 'livrets', libelle: 'Livrets', icone: 'livret' },
      { id: 'pea', libelle: 'PEA', icone: 'pea' },
      { id: 'pea-pme', libelle: 'PEA-PME', icone: 'pme' },
    ],
  },
  {
    groupe: 'Analyses',
    entrees: [
      { id: 'analyse-actions', libelle: 'Analyse des actions', icone: 'analyse' },
      { id: 'repartition', libelle: 'Répartition', icone: 'repartition' },
      { id: 'dividendes', libelle: 'Dividendes', icone: 'dividendes' },
      { id: 'evolution', libelle: 'Évolution du patrimoine', icone: 'evolution' },
    ],
  },
  { groupe: 'Outils', entrees: [{ id: 'retrait-pea', libelle: 'Retrait du PEA', icone: 'retrait' }] },
];

/** Entrées du bas du menu. */
export const MENU_BAS = [
  { id: 'parametres', libelle: 'Paramètres', icone: 'parametres' },
  { id: 'sauvegarde', libelle: 'Sauvegarde', icone: 'sauvegarde' },
  { id: 'aide', libelle: 'Aide et à propos', icone: 'aide' },
];

export const PAGES = [...MENU.flatMap((g) => g.entrees), ...MENU_BAS];
const ACCUEIL = 'tableau';
const existe = (id) => PAGES.some((p) => p.id === id);
export const libellePage = (id) => PAGES.find((p) => p.id === id)?.libelle ?? '';

/** Page affichée, menu ouvert (petits écrans), enveloppe choisie pour Répartition, Dividendes et Retrait. */
export const navigation = $state({ page: ACCUEIL, menuOuvert: false, enveloppe: 'PEA' });

const depuisAdresse = () => {
  const id = location.hash.replace(/^#\/?/, '');
  return existe(id) ? id : null;
};

/**
 * Ouvre une page. `enveloppe` : 'PEA' ou 'PEA_PME', pour les pages qui en dépendent.
 * @param {string} id
 * @param {{ enveloppe?: string }} [options]
 */
export function aller(id, { enveloppe } = {}) {
  if (!existe(id)) return;
  if (enveloppe === 'PEA' || enveloppe === 'PEA_PME') navigation.enveloppe = enveloppe;
  navigation.menuOuvert = false;
  if (navigation.page !== id) {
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
  const id = depuisAdresse() ?? (existe(dernierePage) ? dernierePage : ACCUEIL);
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
