<script>
  import { onMount } from 'svelte';
  import { api, TYPES } from '../lib/api.js';
  import { euros, eurosSigne, pct, pctSigne } from '../lib/format.js';
  import { exporterCsv, eurosCsv } from '../lib/export.js';
  import VariationJour from '../lib/VariationJour.svelte';
  import { aller } from '../lib/navigation.svelte.js';
  import MonEpargne from '../lib/MonEpargne.svelte';
  import EvolutionPatrimoine from '../lib/EvolutionPatrimoine.svelte';
  import { affichage } from '../lib/affichage.svelte.js';
  import { tableauPrioritaire } from '../lib/tableauPrioritaire.js';

  let tdb = $state(null);
  let erreur = $state('');

  let messageExport = $state('');

  async function exporterComptes() {
    messageExport = '';
    const lignes = tdb.comptes.map((c) => [c.nom, TYPES[c.type] ?? c.type, eurosCsv(c.valeur_cents), eurosCsv(c.complement_cents)]);
    lignes.push(['Total', '', eurosCsv(tdb.total_cents), '']);
    try {
      const chemin = await exporterCsv('escarcell-tableau-de-bord', ['Compte', 'Type', 'Valeur (€)', 'Intérêts estimés / plus-value latente (€)'], lignes);
      if (chemin) messageExport = `Export enregistré : ${chemin}`;
    } catch (e) {
      erreur = String(e);
    }
  }

  // Masquer les montants : mémorisé, appliqué à toute l'application (les pourcentages restent visibles).
  async function basculerMasquage() {
    try {
      affichage.masquer = await api.definirMasquage(!affichage.masquer);
    } catch (e) {
      erreur = String(e);
    }
  }

  onMount(async () => {
    try {
      tdb = await api.tableauDeBord();
    } catch (e) {
      erreur = String(e);
    }
  });
</script>

<header class="entete">
  <h1>Tableau de bord</h1>
  {#if tdb}<span class="discret">au {new Date(tdb.date + 'T00:00:00').toLocaleDateString('fr-FR')}</span>{/if}
  {#if tdb}
    <div class="boutons">
      <button onclick={basculerMasquage} aria-pressed={affichage.masquer} title="Remplace tous les montants par « •••• € » (capture d'écran, écran partagé)">{affichage.masquer ? 'Afficher les montants' : 'Masquer les montants'}</button>
      <button onclick={exporterComptes} disabled={!tdb.comptes.length}>Exporter en CSV</button>
    </div>
  {/if}
</header>
{#if messageExport}<p class="discret petit">{messageExport}</p>{/if}

{#if erreur}<p class="erreur">{erreur}</p>{/if}

{#if tdb}
  <div class="kpis chiffres-cles">
    <div class="kpi" title="Soldes des livrets et valeur des titres du PEA et du PEA-PME, au dernier cours connu.">
      <span>Patrimoine</span><strong>{euros(tdb.total_cents)}</strong>
      <span class="petit">Livrets {euros(tdb.livrets_cents)} · titres {euros(tdb.titres_cents)}</span>
    </div>
    <div class="kpi" title="Coût d'acquisition des titres : quantité × prix de revient unitaire. Ce n'est pas le total de vos versements, qui compte aussi les liquidités et les dividendes réinvestis.">
      <span>Investi dans les titres</span><strong>{euros(tdb.investi_cents)}</strong>
      <span class="petit">Quantité × PRU, PEA et PEA-PME</span>
    </div>
    <div class="kpi" title="Valeur des titres moins le montant investi.">
      <span>Plus-value latente</span>
      <strong class:positif={tdb.pv_latente_cents > 0} class:negatif={tdb.pv_latente_cents < 0}>
        {eurosSigne(tdb.pv_latente_cents)}{#if tdb.investi_cents > 0} <span class="taux">({pctSigne(tdb.pv_latente_micro)})</span>{/if}
      </strong>
      <span class="petit">Sur le montant investi</span>
    </div>
    <div class="kpi" title="Écart entre le dernier cours et la clôture de la séance précédente, lus dans la même réponse de Yahoo Finance. Les livrets ne varient pas d'un jour à l'autre.">
      <span>Variation du jour</span>
      <VariationJour v={tdb.variation_jour} />
    </div>
  </div>

  {#if tdb.cartes.length}
    <div class="enveloppes">
      {#each tdb.cartes as c (c.code)}
        <button class="enveloppe" style="--accent: {c.couleur}" onclick={() => aller(c.page)} title="Ouvrir la page {c.libelle}">
          <span class="nom">{c.libelle} <span class="discret petit">{pct(c.part_micro, 1)} du patrimoine</span></span>
          <strong>{euros(c.valeur_cents)}</strong>
          {#if c.interets_estimes_cents !== null}
            <span class="petit">Intérêts estimés cette année : {euros(c.interets_estimes_cents)}</span>
          {:else}
            <span class="petit">
              Plus-value <b class:positif={c.pv_cents > 0} class:negatif={c.pv_cents < 0}>{eurosSigne(c.pv_cents)} ({pctSigne(c.pv_micro)})</b>
            </span>
            {#if c.dividendes_nets_cents}
              <span class="petit">Dividendes nets sur 12 mois : {euros(c.dividendes_nets_cents)}</span>
            {/if}
            <span class="petit jour">Aujourd'hui : <VariationJour v={c.variation_jour} detail={false} /></span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}

  <MonEpargne />

  {#if tdb.alertes.length}
    <section class="carte">
      <h3>À venir (45 jours)</h3>
      {#each tdb.alertes as a}
        <div class="alerte-ligne">
          <span class="badge {a.type === 'dividende' ? 'positif' : 'attention'}">{a.type === 'dividende' ? 'Dividende' : a.type === 'ag' ? 'AG' : 'Événement'}</span>
          <div>
            <b>{new Date(a.date + 'T00:00:00').toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' })}</b> · {a.titre}
            {#if a.enveloppe}<span class="discret petit">({a.enveloppe})</span>{/if}
            <br /><span class="discret">{a.message}</span>
          </div>
        </div>
      {/each}
    </section>
  {/if}

  <EvolutionPatrimoine reduite />

  <section class="carte">
    <h3>Comptes</h3>
    {#if tdb.comptes.length === 0}
      <p class="vide">Aucun compte. Commencez par la page Livrets ou PEA.</p>
    {:else}
      <div class="defilement"><table use:tableauPrioritaire>
        <thead><tr><th>Compte</th><th data-priorite="3">Type</th><th class="nombre">Valeur</th><th class="nombre" data-priorite="2">Intérêts estimés / PV latente</th></tr></thead>
        <tbody>
          {#each tdb.comptes as c (`${c.type}-${c.id}`)}
            <tr>
              <td>{c.nom}</td>
              <td>{TYPES[c.type] ?? c.type}</td>
              <td class="nombre">{euros(c.valeur_cents)}</td>
              <td class="nombre">{c.complement_cents ? euros(c.complement_cents) : '—'}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
    {/if}
  </section>

{/if}

<style>
  .chiffres-cles .taux { font-size: 0.7em; font-weight: 500; }
  .chiffres-cles .petit { color: var(--discret); }
  .enveloppes { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; margin: 12px 0; }
  .enveloppe {
    display: flex; flex-direction: column; align-items: flex-start; gap: 4px; text-align: left;
    background: var(--surface); color: inherit; font: inherit;
    border: 1px solid var(--bord); border-left: 4px solid var(--accent); border-radius: 10px; padding: 12px 16px; cursor: pointer;
  }
  .enveloppe:hover, .enveloppe:focus-visible { border-color: var(--accent); }
  .enveloppe .nom { font-weight: 600; }
  .enveloppe strong { font-size: 20px; font-variant-numeric: tabular-nums; }
  .enveloppe .jour :global(strong) { font-size: inherit; }
</style>
