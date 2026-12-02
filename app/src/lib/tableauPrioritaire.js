// Tableaux à colonnes prioritaires (0.6.5, lot 2). Utilitaire commun, sans code propre au mobile dans les pages.
//
// Usage : <table use:tableauPrioritaire> et, sur chaque <th> de l'en-tête, data-priorite="1", "2" ou "3"
// (1 par défaut). Sous 640 px, seules les colonnes de priorité 1 restent visibles (app.css) ; un appui sur la
// ligne, ou Entrée quand elle a le focus, déplie les autres colonnes en dessous, avec le libellé de leur en-tête.
// Au-delà, toutes les colonnes sont affichées et la première reste visible quand le tableau défile.
//
// Les attributs sont recalculés à chaque changement des lignes (ajout, suppression, édition en place).
// L'état déplié est porté par aria-expanded, et non par une classe, pour ne pas gêner les classes de Svelte.

const PETIT = '(max-width: 639.98px)';
const INTERACTIF = 'a, button, input, select, textarea, label, summary';

/** @param {HTMLTableElement} table */
export function tableauPrioritaire(table) {
  const media = window.matchMedia(PETIT);
  table.dataset.prioritaire = '';
  let prevu = false;

  function appliquer() {
    prevu = false;
    const entetes = /** @type {HTMLTableCellElement[]} */ ([...table.querySelectorAll(':scope > thead > tr > th')]);
    const priorites = entetes.map((th) => {
      const p = ['1', '2', '3'].includes(th.dataset.priorite ?? '') ? th.dataset.priorite : '1';
      th.dataset.priorite = p;
      return p;
    });
    const nbVisibles = Math.max(1, priorites.filter((p) => p === '1').length);
    // Première colonne visible extensible, les autres à la largeur de leur contenu.
    table.style.setProperty('--colonnes-p1', `minmax(0, 1fr)${' auto'.repeat(nbVisibles - 1)}`);
    const petit = media.matches;
    for (const tr of /** @type {NodeListOf<HTMLTableRowElement>} */ (table.querySelectorAll(':scope > tbody > tr'))) {
      const cellules = /** @type {HTMLTableCellElement[]} */ ([...tr.children]);
      let colonne = 0;
      let depliable = false;
      for (const td of cellules) {
        if (td.colSpan > 1 || (cellules.length === 1 && entetes.length > 1)) {
          // Cellule fusionnée (formulaire, détail) : toujours visible, sur toute la largeur.
          td.dataset.priorite = '1';
          td.dataset.pleine = '';
        } else {
          const p = priorites[colonne] ?? '1';
          td.dataset.priorite = p;
          td.dataset.libelle = entetes[colonne]?.textContent?.trim() ?? '';
          delete td.dataset.pleine;
          if (p !== '1') depliable = true;
        }
        colonne += td.colSpan;
      }
      if (depliable) {
        tr.dataset.depliable = '';
        if (petit) {
          tr.tabIndex = 0;
          if (!tr.hasAttribute('aria-expanded')) tr.setAttribute('aria-expanded', 'false');
        } else {
          tr.removeAttribute('tabindex');
          tr.removeAttribute('aria-expanded');
        }
      } else {
        delete tr.dataset.depliable;
        tr.removeAttribute('tabindex');
        tr.removeAttribute('aria-expanded');
      }
    }
  }

  const planifier = () => {
    if (prevu) return;
    prevu = true;
    queueMicrotask(appliquer);
  };

  /** @param {HTMLElement} tr */
  function basculer(tr) {
    tr.setAttribute('aria-expanded', tr.getAttribute('aria-expanded') === 'true' ? 'false' : 'true');
  }

  /** @param {MouseEvent} e */
  function clic(e) {
    if (!media.matches) return;
    const cible = /** @type {HTMLElement} */ (e.target);
    if (cible.closest(INTERACTIF)) return; // un bouton de la ligne garde son rôle
    const tr = cible.closest('tr[data-depliable]');
    if (tr && table.contains(tr)) basculer(/** @type {HTMLElement} */ (tr));
  }

  /** @param {KeyboardEvent} e */
  function touche(e) {
    if (!media.matches || (e.key !== 'Enter' && e.key !== ' ')) return;
    const tr = /** @type {HTMLElement} */ (e.target);
    if (tr.tagName !== 'TR' || !tr.hasAttribute('data-depliable')) return;
    e.preventDefault();
    basculer(tr);
  }

  appliquer();
  const observateur = new MutationObserver(planifier);
  observateur.observe(table, { childList: true, subtree: true });
  table.addEventListener('click', clic);
  table.addEventListener('keydown', touche);
  media.addEventListener('change', appliquer);

  return {
    destroy() {
      observateur.disconnect();
      table.removeEventListener('click', clic);
      table.removeEventListener('keydown', touche);
      media.removeEventListener('change', appliquer);
    },
  };
}
