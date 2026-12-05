<script>
  // Toutes les positions (0.7.5) : les lignes du PEA et du PEA-PME dans un seul tableau, en lecture seule. Une ligne
  // se modifie sur la page de son plan.
  import { onMount } from 'svelte';
  import { api } from '../lib/api.js';
  import { euros, eurosSigne, pct, pctSigne, microVersTexte } from '../lib/format.js';
  import { exporterCsv, eurosCsv, microCsv } from '../lib/export.js';
  import { aller, navigation } from '../lib/navigation.svelte.js';
  import { tableauPrioritaire } from '../lib/tableauPrioritaire.js';
  import VariationJour from '../lib/VariationJour.svelte';

  const NOM_ENV = { PEA: 'PEA', PEA_PME: 'PEA-PME' };

  let p = $state(null);
  let erreur = $state('');
  let message = $state('');
  let filtre = $state('TOUS');
  let tri = $state({ cle: 'valeur', sens: -1 });

  // Colonnes triables : valeur de tri de chaque ligne.
  const TRIS = {
    nom: (l) => l.nom.toLocaleLowerCase('fr'),
    enveloppe: (l) => l.enveloppe,
    valeur: (l) => l.valeur_cents,
    pv: (l) => l.pv_micro,
    jour: (l) => l.variation_jour_micro ?? -Infinity,
    secteur: (l) => (l.etf ? 'ETF' : (l.secteur ?? '~')),
  };

  onMount(async () => {
    try {
      p = await api.positionsTousPlans();
    } catch (e) {
      erreur = String(e);
    }
  });

  const lignes = $derived.by(() => {
    if (!p) return [];
    const f = p.lignes.filter((l) => filtre === 'TOUS' || l.enveloppe === filtre);
    const cle = TRIS[tri.cle];
    return [...f].sort((a, b) => {
      const x = cle(a);
      const y = cle(b);
      return (x < y ? -1 : x > y ? 1 : 0) * tri.sens || a.nom.localeCompare(b.nom, 'fr');
    });
  });
  // Totaux de la sélection (filtre) : sommes exactes des lignes affichées.
  const totaux = $derived.by(() => {
    const valeur = lignes.reduce((s, l) => s + l.valeur_cents, 0);
    const investi = lignes.reduce((s, l) => s + l.investi_cents, 0);
    return { valeur, investi, pv: valeur - investi, pvMicro: investi > 0 ? Math.trunc(((valeur - investi) * 1e6) / investi) : 0 };
  });

  function trier(cle) {
    tri = tri.cle === cle ? { cle, sens: -tri.sens } : { cle, sens: cle === 'nom' || cle === 'enveloppe' || cle === 'secteur' ? 1 : -1 };
  }
  const fleche = (cle) => (tri.cle === cle ? (tri.sens > 0 ? ' ▲' : ' ▼') : '');
  const ariaTri = (cle) => (tri.cle === cle ? (tri.sens > 0 ? 'ascending' : 'descending') : 'none');

  function ouvrirFiche(l) {
    if (l.isin) navigation.fiche = { isin: l.isin, analyse: false };
  }

  async function exporter() {
    message = '';
    const entetes = ['Titre', 'Enveloppe', 'Symbole', 'ISIN', 'Secteur', 'Pays', 'Quantité', 'PRU (€)', 'Cours (€)', 'Source du cours',
      'Valeur (€)', 'Poids dans les titres (%)', 'Poids dans le patrimoine (%)', 'Investi (€)', 'Plus-value (€)', 'Plus-value (%)',
      'Variation du jour (€)', 'Variation du jour (%)'];
    const rangs = lignes.map((l) => [
      l.nom, NOM_ENV[l.enveloppe], l.symbole, l.isin ?? '', l.etf ? 'ETF' : (l.secteur ?? ''), l.pays_nom ?? '',
      microCsv(l.quantite_micro), microCsv(l.pru_micro), microCsv(l.cours_micro), l.cours_source ?? '', eurosCsv(l.valeur_cents),
      microCsv(l.poids_titres_micro * 100, 2), microCsv(l.poids_patrimoine_micro * 100, 2), eurosCsv(l.investi_cents),
      eurosCsv(l.pv_cents), microCsv(l.pv_micro * 100, 2), eurosCsv(l.variation_jour_cents),
      microCsv(l.variation_jour_micro === null ? null : l.variation_jour_micro * 100, 2),
    ]);
    rangs.push(['Total', '', '', '', '', '', '', '', '', '', eurosCsv(totaux.valeur), '', '', eurosCsv(totaux.investi), eurosCsv(totaux.pv),
      microCsv(totaux.pvMicro * 100, 2), '', '']);
    try {
      const chemin = await exporterCsv('escarcell-positions', entetes, rangs);
      if (chemin) message = `Export enregistré : ${chemin}`;
    } catch (e) {
      erreur = String(e);
    }
  }
</script>

<header class="entete">
  <h1>Positions</h1>
  {#if p?.lignes.length}
    <div class="boutons"><button onclick={exporter}>Exporter en CSV</button></div>
  {/if}
</header>
{#if message}<p class="discret petit">{message}</p>{/if}
{#if erreur}<p class="erreur">{erreur}</p>{/if}

{#if p}
  {#if p.lignes.length === 0}
    <section class="carte">
      <p class="vide">Aucune ligne. Ajoutez vos titres sur la page
        <button class="lien" onclick={() => aller('pea')}>PEA</button> ou
        <button class="lien" onclick={() => aller('pea-pme')}>PEA-PME</button>.</p>
    </section>
  {:else}
    <div class="kpis">
      <div class="kpi"><span>Valeur des titres</span><strong>{euros(p.valeur_cents)}</strong>
        <span class="petit discret">{pct(p.patrimoine_cents ? Math.trunc((p.valeur_cents * 1e6) / p.patrimoine_cents) : 0, 1)} du patrimoine</span></div>
      <div class="kpi"><span>Investi</span><strong>{euros(p.investi_cents)}</strong><span class="petit discret">Quantité × PRU</span></div>
      <div class="kpi"><span>Plus-value latente</span>
        <strong class:positif={p.pv_cents > 0} class:negatif={p.pv_cents < 0}>{eurosSigne(p.pv_cents)}</strong>
        <span class="petit discret">{pctSigne(p.pv_micro)} sur l'investi</span></div>
      <div class="kpi"><span>Variation du jour</span><VariationJour v={p.variation_jour} /></div>
    </div>

    <section class="carte">
      <div class="segments" role="group" aria-label="Enveloppe">
        {#each [['TOUS', 'Tous les plans'], ['PEA', 'PEA'], ['PEA_PME', 'PEA-PME']] as [code, nom] (code)}
          <button class:actif={filtre === code} aria-pressed={filtre === code} onclick={() => (filtre = code)}>{nom}</button>
        {/each}
      </div>
      <div class="defilement"><table use:tableauPrioritaire>
        <thead>
          <tr>
            <th aria-sort={ariaTri('nom')}><button class="tri" onclick={() => trier('nom')}>Titre{fleche('nom')}</button></th>
            <th data-priorite="2" aria-sort={ariaTri('enveloppe')}><button class="tri" onclick={() => trier('enveloppe')}>Plan{fleche('enveloppe')}</button></th>
            <th class="nombre" data-priorite="2">Quantité</th>
            <th class="nombre" data-priorite="2">PRU</th>
            <th class="nombre" data-priorite="2">Cours</th>
            <th class="nombre" aria-sort={ariaTri('valeur')}><button class="tri" onclick={() => trier('valeur')}>Valeur{fleche('valeur')}</button></th>
            <th class="nombre" aria-sort={ariaTri('pv')}><button class="tri" onclick={() => trier('pv')}>+/− value{fleche('pv')}</button></th>
            <th class="nombre" data-priorite="2" aria-sort={ariaTri('jour')}><button class="tri" onclick={() => trier('jour')}>Jour{fleche('jour')}</button></th>
            <th data-priorite="3" aria-sort={ariaTri('secteur')}><button class="tri" onclick={() => trier('secteur')}>Secteur, pays{fleche('secteur')}</button></th>
          </tr>
        </thead>
        <tbody>
          {#each lignes as l (`${l.enveloppe}-${l.id}`)}
            <tr>
              <td>
                {#if l.isin}<button class="lien" onclick={() => ouvrirFiche(l)} title="Ouvrir la fiche">{l.nom}</button>{:else}{l.nom}{/if}
                <div class="discret petit">{l.symbole} · {NOM_ENV[l.enveloppe]}</div>
              </td>
              <td><button class="lien" onclick={() => aller(l.enveloppe === 'PEA' ? 'pea' : 'pea-pme')} title="Modifier sur la page {NOM_ENV[l.enveloppe]}">{NOM_ENV[l.enveloppe]}</button></td>
              <td class="nombre">{microVersTexte(l.quantite_micro)}</td>
              <td class="nombre">{microVersTexte(l.pru_micro)} €</td>
              <td class="nombre">
                {#if l.cours_micro !== null}
                  {microVersTexte(l.cours_micro)} €
                  {#if l.cours_source === 'saisie manuelle'}<div class="discret petit">saisi</div>{/if}
                {:else}<span class="discret">—</span>{/if}
              </td>
              <td class="nombre">{euros(l.valeur_cents)}<div class="discret petit">{pct(l.poids_titres_micro, 1)} des titres</div></td>
              <td class="nombre" class:positif={l.pv_cents > 0} class:negatif={l.pv_cents < 0}>
                {eurosSigne(l.pv_cents)}<div class="petit">{pctSigne(l.pv_micro)}</div>
              </td>
              <td class="nombre" class:positif={l.variation_jour_cents > 0} class:negatif={l.variation_jour_cents < 0}>
                {#if l.variation_jour_cents !== null}
                  {eurosSigne(l.variation_jour_cents)}<div class="petit">{pctSigne(l.variation_jour_micro)}</div>
                {:else}<span class="discret" title={l.variation_jour_exclusion ?? ''}>—</span>{/if}
              </td>
              <td>{l.etf ? 'ETF' : (l.secteur ?? 'Secteur inconnu')}<div class="discret petit">{l.pays_nom ?? 'Pays inconnu'}</div></td>
            </tr>
          {/each}
        </tbody>
      </table></div>
      <p class="total">
        Total{filtre !== 'TOUS' ? ` ${NOM_ENV[filtre]}` : ''} ({lignes.length} ligne{lignes.length > 1 ? 's' : ''}) : <b>{euros(totaux.valeur)}</b>,
        plus-value <b class:positif={totaux.pv > 0} class:negatif={totaux.pv < 0}>{eurosSigne(totaux.pv)} ({pctSigne(totaux.pvMicro)})</b>
      </p>
      <p class="petit discret">Lecture seule : cliquez sur le plan d'une ligne pour la modifier sur sa page. Secteur et pays sont ceux de la répartition ; un ETF est ventilé dans la page Répartition.</p>
    </section>
  {/if}
{/if}

<style>
  .tri { background: none; border: 0; padding: 0; font: inherit; color: inherit; cursor: pointer; text-align: inherit; }
  .total { margin: 8px 0 4px; }
</style>
