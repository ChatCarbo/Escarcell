// Mode démo (0.6.5) : base séparée, données fictives, aucun accès réseau, ni sauvegarde ni restauration.
// La base de démo est recréée à chaque entrée ; la base réelle reste fermée jusqu'à la sortie.
import { api } from './api.js';
import { navigation, aller } from './navigation.svelte.js';
import { appliquerPreference } from './theme.svelte.js';

export const INDISPONIBLE = 'Indisponible en mode démo';

/** actif : démo ouverte ; premierLancement : base réelle vide, la démo est proposée ; version : change à chaque
 *  bascule, pour recharger toutes les pages sur la nouvelle base. */
export const demo = $state({ actif: false, premierLancement: false, enCours: false, version: 0 });

export async function lireEtatDemo() {
  try {
    const e = await api.etatDemo();
    demo.actif = e.actif;
    demo.premierLancement = e.base_vide;
  } catch {
    // État inconnu : l'application démarre normalement, sur la base réelle.
  }
}

/** Ouvre (ou recrée) la démo. */
export async function entrerDemo() {
  if (demo.enCours) return;
  demo.enCours = true;
  try {
    await api.entrerDemo();
    demo.actif = true;
    demo.premierLancement = false;
    navigation.fiche = null;
    aller('tableau');
    demo.version++;
    navigation.notice = {
      classe: 'attention',
      texte:
        'Mode démo : toutes les données sont fictives et recréées à chaque entrée. Vos modifications seront perdues en quittant la démo. ' +
        "Votre base réelle n'est pas ouverte pendant la démo.",
    };
  } catch (e) {
    navigation.notice = { classe: 'alerte', texte: `Démo impossible : ${e}` };
  } finally {
    demo.enCours = false;
  }
}

/** Revient à la base réelle, sur le tableau de bord. */
export async function quitterDemo() {
  if (demo.enCours) return;
  demo.enCours = true;
  try {
    await api.quitterDemo();
    demo.actif = false;
    navigation.fiche = null;
    aller('tableau');
    navigation.notice = null;
    demo.version++;
    const p = await api.preferencesInterface().catch(() => null);
    if (p) appliquerPreference(p.theme);
  } catch (e) {
    navigation.notice = { classe: 'alerte', texte: `Sortie de la démo impossible : ${e}` };
  } finally {
    demo.enCours = false;
  }
}
