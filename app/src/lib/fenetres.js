// Pile des fenêtres ouvertes (0.6.5) : menu sur petit écran, recherche, fiche d'une valeur, graphique agrandi.
// Échap ne concerne que la fenêtre la plus haute (correctif : en 0.6, Échap fermait aussi la fiche en dessous).
// Chaque fenêtre s'inscrit à son ouverture avec ce que fait Échap chez elle, et se retire à sa fermeture.

/** @type {{ echap: () => void }[]} */
const pile = [];

/**
 * Inscrit une fenêtre ; renvoie la fonction qui la retire (à appeler à sa fermeture).
 * @param {() => void} echap
 */
export function ouvrirFenetre(echap) {
  const f = { echap };
  pile.push(f);
  return () => {
    const i = pile.indexOf(f);
    if (i >= 0) pile.splice(i, 1);
  };
}

/** Écouteur d'Échap, en phase de capture sur la fenêtre de l'application (App.svelte). */
export function gererEchap(/** @type {KeyboardEvent} */ e) {
  if (e.key !== 'Escape' || !pile.length) return;
  e.preventDefault();
  e.stopPropagation();
  pile[pile.length - 1].echap();
}
