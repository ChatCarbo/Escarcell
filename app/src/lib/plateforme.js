// Plateforme (0.6.5) : indicateur unique, lu une fois au démarrage.
// outilsTrace : les outils de tracé existent sur PC (Windows, Linux), dans le graphique agrandi ; ils sont absents
// de la version Android, où les tracés faits sur PC restent affichés en lecture seule. C'est la seule différence
// d'interface qui dépend de la plateforme et non de la largeur de la fenêtre.
const android = typeof navigator !== 'undefined' && /android/i.test(navigator.userAgent);

export const plateforme = Object.freeze({ android, outilsTrace: !android });
