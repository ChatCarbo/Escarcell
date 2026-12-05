<script>
  // Icônes du menu et du bandeau (0.6.5), dessinées pour €scarcell : traits de 1,8 px dans un carré de 24,
  // couleur du texte. Décoratives : le libellé est toujours affiché à côté, ou porté par le bouton.
  let { nom, taille = 20 } = $props();

  const TRACES = {
    accueil: ['M3 11 12 4l9 7', 'M5 10v10h5v-6h4v6h5V10'],
    livret: ['M4 7h16v12H4z', 'M4 7l2-3h12l2 3', 'M9 12h6'],
    pea: ['M3 8h18v12H3z', 'M8 8V5h8v3', 'M3 13h18'],
    pme: ['M4 20V10l5 3V10l5 3V6l6 3v11z', 'M8 17h2M13 17h2'],
    positions: ['M4 5h16v14H4z', 'M4 9.5h16M4 14h16', 'M10 5v14'],
    analyse: ['M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13z', 'M15.5 15.5 21 21', 'M7.5 12.5l2-2.5 2 1.5 2-3'],
    repartition: ['M12 3a9 9 0 1 0 9 9h-9z', 'M15 3.5A9 9 0 0 1 20.5 9H15z'],
    dividendes: ['M4 5h16v15H4z', 'M4 10h16', 'M8 3v4M16 3v4', 'M9.5 15.5h5'],
    evolution: ['M3 20h18', 'M4 16l5-5 4 3 7-8', 'M15 6h5v5'],
    retrait: ['M5 12v8h14v-8', 'M12 15V3', 'M8 7l4-4 4 4'],
    parametres: ['M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z', 'M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1'],
    sauvegarde: ['M12 3 5 6v5c0 4.5 3 8.3 7 10 4-1.7 7-5.5 7-10V6z', 'M9 12l2 2 4-4'],
    aide: ['M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z', 'M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .9-1 1.7', 'M12 17h.01'],
    menu: ['M4 6h16M4 12h16M4 18h16'],
    fermer: ['M6 6l12 12M18 6 6 18'],
  };
</script>

<svg viewBox="0 0 24 24" width={taille} height={taille} aria-hidden="true" class="icone">
  {#each TRACES[nom] ?? [] as d (d)}
    <path {d} fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
  {/each}
</svg>
