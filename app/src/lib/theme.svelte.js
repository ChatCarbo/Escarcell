// Thèmes jour et nuit (0.6.5). Choix : « systeme » (par défaut, suit Windows), « clair » ou « sombre ».
// Le choix est enregistré dans la base (préférence interface.theme) et recopié dans le stockage local du
// navigateur intégré, pour appliquer le bon thème dès l'affichage de la fenêtre, avant la lecture de la base.
import { api } from './api.js';

export const THEMES = [
  { id: 'systeme', libelle: 'Système' },
  { id: 'clair', libelle: 'Clair' },
  { id: 'sombre', libelle: 'Sombre' },
];
const CACHE = 'escarcell.theme';
const valide = (t) => THEMES.some((x) => x.id === t);

// Couleurs proposées pour les tracés : contraste d'au moins 3:1 sur les fonds clair et sombre (WCAG 1.4.11).
// Ce sont des données enregistrées avec chaque tracé : une couleur déjà enregistrée n'est jamais modifiée.
export const COULEURS_TRACE = ['#2f6fe4', '#e0443e', '#16a05a', '#d27a0a', '#8b5cf6', '#788aa3'];

export const theme = $state({ choix: 'systeme', effectif: 'clair' });

const media = typeof matchMedia === 'function' ? matchMedia('(prefers-color-scheme: dark)') : null;

function appliquer() {
  theme.effectif = theme.choix === 'systeme' ? (media?.matches ? 'sombre' : 'clair') : theme.choix;
  document.documentElement.dataset.theme = theme.effectif;
}

function memoriser(c) {
  try {
    localStorage.setItem(CACHE, c);
  } catch {
    // Stockage local indisponible : le thème sera relu dans la base au prochain démarrage.
  }
}

/** Au démarrage, avant le premier affichage : thème mémorisé, sinon celui du système. */
export function initialiserTheme() {
  try {
    const c = localStorage.getItem(CACHE);
    if (valide(c)) theme.choix = c;
  } catch {
    // Pas de stockage local : thème du système.
  }
  appliquer();
  media?.addEventListener('change', () => {
    if (theme.choix === 'systeme') appliquer();
  });
}

/** Choix enregistré dans la base : il fait foi. */
export function appliquerPreference(c) {
  if (!valide(c) || c === theme.choix) return;
  theme.choix = c;
  memoriser(c);
  appliquer();
}

/** Changement à chaud depuis Paramètres. */
export async function choisirTheme(c) {
  if (!valide(c)) return;
  theme.choix = c;
  memoriser(c);
  appliquer();
  await api.definirPreferenceInterface('theme', c);
}
