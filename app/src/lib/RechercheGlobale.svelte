<script>
  // Recherche globale (Ctrl + K, 0.6.5) : pages, lignes détenues, livrets, valeurs du référentiel déjà téléchargé,
  // actions rapides. Uniquement locale : aucun appel réseau. Règles de recherche dans le cœur (recherche.rs).
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import { PAGES, navigation, aller } from './navigation.svelte.js';
  import { ouvrirFenetre } from './fenetres.js';
  import { theme, choisirTheme } from './theme.svelte.js';
  import Icone from './Icone.svelte';
  import { entrerDemo } from './demo.svelte.js';

  // Actions rapides.
  const ACTIONS = [
    { id: 'actualiser', libelle: 'Actualiser les cours', synonymes: ['mettre à jour les cours', 'rafraîchir'] },
    { id: 'sauvegarde', libelle: 'Faire une sauvegarde', synonymes: ['sauvegarder', 'chiffrer'] },
    { id: 'theme', libelle: 'Basculer le thème', synonymes: ['mode sombre', 'mode clair', 'nuit', 'jour'] },
    { id: 'demo', libelle: 'Ouvrir le mode démo', synonymes: ['démonstration', 'données fictives', 'essayer'] },
  ];
  const FIXES = [
    ...PAGES.map((p) => ({ categorie: 'page', id: p.id, libelle: p.libelle, synonymes: p.synonymes ?? [] })),
    ...ACTIONS.map((a) => ({ categorie: 'action', ...a })),
  ];
  const TITRES = { lignes: 'Mes lignes', pages: 'Pages', livrets: 'Mes livrets', valeurs: 'Valeurs', actions: 'Actions' };
  const ICONES = { lignes: 'pea', pages: 'accueil', livrets: 'livret', valeurs: 'analyse', actions: 'parametres' };

  let { fermer } = $props();
  let champ = $state(null);
  let requete = $state('');
  let r = $state(null); // { resultats, autres_valeurs }
  let erreur = $state('');
  let actif = $state(0);
  let numero = 0;

  onMount(() => {
    champ?.focus();
    return ouvrirFenetre(fermer);
  });

  // Une demande par frappe (la recherche est locale et rapide) ; seule la réponse à la dernière est gardée.
  $effect(() => {
    const q = requete;
    const n = ++numero;
    if (!q.trim()) {
      r = null;
      return;
    }
    api.rechercheGlobale(q, FIXES).then(
      (x) => {
        if (n !== numero) return;
        r = x;
        actif = 0;
        erreur = '';
      },
      (e) => {
        if (n === numero) erreur = String(e);
      },
    );
  });

  // Groupes dans l'ordre de leur premier résultat (le meilleur d'abord) ; indices continus pour le clavier.
  const groupes = $derived.by(() => {
    if (!r) return [];
    const g = [];
    r.resultats.forEach((x, i) => {
      let groupe = g.find((y) => y.categorie === x.categorie);
      if (!groupe) g.push((groupe = { categorie: x.categorie, elements: [] }));
      groupe.elements.push({ ...x, i });
    });
    return g;
  });
  const ordre = $derived(groupes.flatMap((g) => g.elements));

  async function executer(id) {
    if (id === 'demo') return entrerDemo();
    if (id === 'sauvegarde') return aller('sauvegarde');
    if (id === 'theme') return choisirTheme(theme.effectif === 'sombre' ? 'clair' : 'sombre').catch(() => {});
    if (id === 'actualiser') {
      navigation.notice = { classe: 'attention', texte: 'Actualisation des cours…' };
      try {
        const a = await api.actualiserCours('PEA');
        navigation.notice = a.erreurs.length
          ? { classe: 'attention', texte: `Cours actualisés, avec ${a.erreurs.length} erreur(s) : ${a.erreurs.join(' ; ')}` }
          : { classe: 'ok', texte: 'Cours du PEA et du PEA-PME actualisés.' };
      } catch (e) {
        navigation.notice = { classe: 'alerte', texte: String(e) };
      }
    }
  }

  function choisir(x) {
    fermer();
    const c = x.cible;
    if (c.type === 'page') aller(c.id);
    else if (c.type === 'livret') {
      aller('livrets');
      navigation.livret = c.livret;
    } else if (c.type === 'fiche') {
      if (c.analyse) aller('analyse-actions');
      navigation.fiche = { isin: c.isin, analyse: c.analyse };
    } else if (c.type === 'action') executer(c.id);
  }

  function voirTout() {
    navigation.requeteAnalyse = requete;
    fermer();
    aller('analyse-actions');
  }

  function clavier(e) {
    if (!ordre.length) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      actif = (actif + 1) % ordre.length;
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      actif = (actif - 1 + ordre.length) % ordre.length;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      choisir(ordre[actif]);
    }
  }

  // L'élément actif reste visible quand on descend dans la liste.
  $effect(() => {
    document.getElementById(`resultat-global-${actif}`)?.scrollIntoView({ block: 'nearest' });
  });
</script>

<div class="voile-recherche" role="presentation" onclick={fermer}></div>
<div class="fenetre-recherche" role="dialog" aria-modal="true" aria-label="Recherche">
  <div class="champ-recherche">
    <Icone nom="analyse" />
    <input bind:this={champ} bind:value={requete} onkeydown={clavier} type="search" autocomplete="off" spellcheck="false"
      placeholder="Page, ligne, livret, valeur (nom, mnémonique, ISIN) ou action"
      role="combobox" aria-expanded={!!ordre.length} aria-controls="resultats-recherche-globale" aria-autocomplete="list"
      aria-activedescendant={ordre.length ? `resultat-global-${actif}` : undefined} />
    <button class="discret" onclick={fermer} aria-label="Fermer la recherche"><Icone nom="fermer" taille={18} /></button>
  </div>

  {#if erreur}<p class="erreur">{erreur}</p>{/if}

  {#if r && !ordre.length}
    <p class="vide">Aucun résultat pour « {requete} ».</p>
  {:else if !r}
    <p class="discret petit aide-recherche">↑ ↓ pour choisir, Entrée pour ouvrir, Échap pour fermer. Recherche dans vos données, sans connexion.</p>
  {/if}

  {#if ordre.length}
    <ul id="resultats-recherche-globale" class="resultats-globaux" role="listbox" aria-label="Résultats">
      {#each groupes as g (g.categorie)}
        <li class="titre-groupe" role="presentation">{TITRES[g.categorie]}</li>
        {#each g.elements as x (x.i)}
          <li id="resultat-global-{x.i}" role="option" tabindex="-1" aria-selected={ordre[actif] === x} class:actif={ordre[actif] === x}
            onclick={() => choisir(x)} onmousemove={() => (actif = ordre.indexOf(x))} onkeydown={() => {}}>
            <Icone nom={ICONES[x.categorie]} taille={18} />
            <span class="libelle-resultat">{x.libelle}</span>
            {#if x.categorie === 'lignes' || x.categorie === 'valeurs'}<span class="discret petit">{x.detail}</span>{/if}
          </li>
        {/each}
      {/each}
    </ul>
  {/if}
  {#if r?.autres_valeurs}
    <p class="petit"><button class="lien" onclick={voirTout}>Voir tout dans Analyse des actions</button></p>
  {/if}
</div>
