<script>
  import { onMount } from 'svelte';
  import { api } from './lib/api.js';
  import { ouvrirLien } from './lib/liens.js';
  import { affichage } from './lib/affichage.svelte.js';
  import { appliquerPreference } from './lib/theme.svelte.js';
  import { MENU, MENU_BAS, navigation, aller, initialiserNavigation, libellePage } from './lib/navigation.svelte.js';
  import Icone from './lib/Icone.svelte';
  import RechercheGlobale from './lib/RechercheGlobale.svelte';
  import FicheValeur from './lib/FicheValeur.svelte';
  import { ouvrirFenetre, gererEchap } from './lib/fenetres.js';
  import { demo, lireEtatDemo, entrerDemo, quitterDemo } from './lib/demo.svelte.js';
  import Tableau from './pages/Tableau.svelte';
  import Livrets from './pages/Livrets.svelte';
  import Portefeuille from './pages/Portefeuille.svelte';
  import Parametres from './pages/Parametres.svelte';
  import Recherche from './pages/Recherche.svelte';
  import PageRepartition from './pages/PageRepartition.svelte';
  import Positions from './pages/Positions.svelte';
  import PageDividendes from './pages/PageDividendes.svelte';
  import PageEvolution from './pages/PageEvolution.svelte';
  import PageFiscalite from './pages/PageFiscalite.svelte';
  import Sauvegarde from './pages/Sauvegarde.svelte';
  import Aide from './pages/Aide.svelte';

  let pret = $state(false);
  let maj = $state(null); // nouvelle version disponible
  let majFermee = $state(false);
  let debutGlissement = null; // abscisse du doigt au début d'un glissement sur le menu ouvert

  onMount(async () => {
    try {
      const p = await api.preferencesInterface();
      appliquerPreference(p.theme);
      initialiserNavigation(p.page);
    } catch {
      initialiserNavigation(null);
    }
    await lireEtatDemo();
    pret = true;
    // Échec de la sauvegarde automatique à la dernière fermeture : signalé une fois, au lancement (0.7).
    try {
      const s = await api.etatSauvegardeAuto();
      if (s.a_signaler && s.erreur) {
        navigation.notice = { classe: 'alerte', texte: `La sauvegarde automatique n'a pas pu être faite à la dernière fermeture : ${s.erreur}`, page: 'sauvegarde' };
        await api.acquitterSauvegardeAuto();
      }
    } catch {
      // Sans conséquence : l'état reste visible sur la page Sauvegarde.
    }
    affichage.masquer = await api.masquerMontants().catch(() => false);
    try {
      if (await api.verificationAuto(null)) {
        const r = await api.verifierMiseAJour();
        if (r.disponible) maj = r;
      }
    } catch {
      // Hors ligne ou GitHub indisponible : on réessaiera au prochain démarrage.
    }
  });

  // Menu ouvert sur petit écran : le focus va sur la page affichée, pour continuer au clavier.
  $effect(() => {
    if (navigation.menuOuvert) queueMicrotask(() => /** @type {HTMLElement | null} */ (document.querySelector('.menu .entree-menu.actif'))?.focus());
  });

  // Menu ouvert sur petit écran : Échap le ferme (s'il est la fenêtre la plus haute).
  $effect(() => {
    if (navigation.menuOuvert) return ouvrirFenetre(() => (navigation.menuOuvert = false));
  });

  // Ctrl + K (⌘ + K sur macOS) : recherche globale, depuis n'importe quelle page, même dans un champ.
  const macOS = /Mac|iPhone|iPad/.test(navigator.platform);
  function clavier(e) {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      navigation.menuOuvert = false;
      navigation.recherche = true;
    }
  }

  // Menu ouvert sur petit écran : un glissement vers la gauche le ferme.
  const toucher = (e) => (debutGlissement = e.touches[0]?.clientX ?? null);
  function relacher(e) {
    const fin = e.changedTouches[0]?.clientX;
    if (debutGlissement !== null && fin !== undefined && debutGlissement - fin > 50) navigation.menuOuvert = false;
    debutGlissement = null;
  }
</script>

<svelte:window onkeydown={clavier} onkeydowncapture={gererEchap} />

{#snippet entree(p)}
  <a href="#/{p.id}" class="entree-menu" class:actif={navigation.page === p.id} aria-current={navigation.page === p.id ? 'page' : undefined}
    onclick={(e) => { e.preventDefault(); aller(p.id); }}>
    <Icone nom={p.icone} />
    <span>{p.libelle}</span>
  </a>
{/snippet}

<div class="application">
  {#if navigation.menuOuvert}
    <div class="voile-menu" role="presentation" onclick={() => (navigation.menuOuvert = false)}></div>
  {/if}

  <nav class="menu" class:ouvert={navigation.menuOuvert} aria-label="Menu principal" ontouchstart={toucher} ontouchend={relacher}>
    <div class="marque">
      <svg viewBox="0 0 128 128" width="28" height="28" aria-hidden="true" class="logo">
        <path d="M64 8L112 25.5V62C112 94 91.8 117.2 64 125C36.2 117.2 16 94 16 62V25.5L64 8Z" />
        <rect x="37" y="70" width="14" height="28" rx="3" class="logo-bleu" />
        <rect x="57" y="55" width="14" height="43" rx="3" class="logo-blanc" />
        <rect x="77" y="38" width="14" height="60" rx="3" class="logo-rouge" />
      </svg>
      <span>€scarcell</span>
      <button class="fermer-menu" onclick={() => (navigation.menuOuvert = false)} aria-label="Fermer le menu"><Icone nom="fermer" /></button>
    </div>
    {#each MENU as g (g.groupe ?? 'accueil')}
      <div class="groupe-menu">
        {#if g.groupe}<p class="titre-groupe">{g.groupe}</p>{/if}
        {#each g.entrees as p (p.id)}{@render entree(p)}{/each}
      </div>
    {/each}
    <div class="groupe-menu bas-menu">
      {#each MENU_BAS as p (p.id)}{@render entree(p)}{/each}
      <p class="mention">Simulations à titre informatif. Ne remplace ni un conseiller (CIF) ni l'administration fiscale.</p>
    </div>
  </nav>

  <div class="zone-contenu">
    <header class="bandeau">
      <button class="bouton-menu" onclick={() => (navigation.menuOuvert = true)} aria-label="Ouvrir le menu" aria-expanded={navigation.menuOuvert}>
        <Icone nom="menu" />
      </button>
      <span class="titre-bandeau">{libellePage(navigation.page)}</span>
      {#if demo.actif}
        <span class="bandeau-demo" role="status">
          <b>Mode démo</b><span class="masque-etroit"> — données fictives</span>
          <button onclick={quitterDemo} disabled={demo.enCours}>Quitter la démo</button>
        </span>
      {/if}
      <button class="bouton-recherche" onclick={() => (navigation.recherche = true)} aria-label="Rechercher"
        title="Rechercher ({macOS ? '⌘' : 'Ctrl'} + K)">
        <Icone nom="analyse" /><span class="raccourci">{macOS ? '⌘' : 'Ctrl'} + K</span>
      </button>
    </header>
    <main>
      {#if maj && !majFermee}
        <p class="message ok bandeau-maj">
          €scarcell {maj.derniere_version} est disponible (vous avez la {maj.version_actuelle}).
          <a href={maj.url} onclick={(e) => ouvrirLien(e, maj.url)}>Voir la nouvelle version</a>
          <button class="discret" onclick={() => (majFermee = true)} aria-label="Fermer">✕</button>
        </p>
      {/if}
      {#if navigation.notice}
        <p class="message {navigation.notice.classe} bandeau-maj">
          {navigation.notice.texte}
          {#if navigation.notice.page}<button class="lien" onclick={() => aller(navigation.notice.page)}>Ouvrir la page {libellePage(navigation.notice.page)}</button>{/if}
          <button class="discret" onclick={() => (navigation.notice = null)} aria-label="Fermer">✕</button>
        </p>
      {/if}
      {#if pret && demo.premierLancement && !demo.actif}
        <section class="carte accueil">
          <h1>Bienvenue dans €scarcell</h1>
          <p>Vos livrets, votre PEA et votre PEA-PME, suivis sur votre ordinateur : pas de compte, pas de serveur, pas de connexion à votre banque.</p>
          <p>Vous pouvez commencer tout de suite avec vos propres données, ou découvrir l'application avec des données fictives (votre base reste vide et intacte).</p>
          <div class="actions">
            <button class="principal" onclick={() => (demo.premierLancement = false)}>Commencer</button>
            <button onclick={entrerDemo} disabled={demo.enCours}>{demo.enCours ? 'Préparation…' : 'Découvrir avec des données fictives'}</button>
          </div>
        </section>
      {:else if pret}
        {#key demo.version}
        {#if navigation.page === 'tableau'}
          <Tableau />
        {:else if navigation.page === 'livrets'}
          <Livrets />
        {:else if navigation.page === 'pea'}
          {#key navigation.page}<Portefeuille enveloppe="PEA" />{/key}
        {:else if navigation.page === 'pea-pme'}
          {#key navigation.page}<Portefeuille enveloppe="PEA_PME" />{/key}
        {:else if navigation.page === 'positions'}
          <Positions />
        {:else if navigation.page === 'analyse-actions'}
          <Recherche />
        {:else if navigation.page === 'repartition'}
          <PageRepartition />
        {:else if navigation.page === 'dividendes'}
          <PageDividendes />
        {:else if navigation.page === 'evolution'}
          <PageEvolution />
        {:else if navigation.page === 'fiscalite'}
          <PageFiscalite />
        {:else if navigation.page === 'parametres'}
          <Parametres />
        {:else if navigation.page === 'sauvegarde'}
          <Sauvegarde />
        {:else if navigation.page === 'aide'}
          <Aide />
        {/if}
        {/key}
      {/if}
    </main>
  </div>
</div>

{#if navigation.fiche}
  {#key navigation.fiche.isin}
    <FicheValeur isin={navigation.fiche.isin} outilsTrace={navigation.fiche.analyse} fermer={() => (navigation.fiche = null)} />
  {/key}
{/if}
{#if navigation.recherche}
  <RechercheGlobale fermer={() => (navigation.recherche = false)} />
{/if}
