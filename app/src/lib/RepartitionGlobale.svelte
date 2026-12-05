<script>
  // Répartition de tous les plans (0.7.5) : PEA et PEA-PME ensemble, livrets en option. Lecture seule : la cible et
  // le rééquilibrage restent par plan, car un versement se fait dans un plan précis.
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import Donut from './Donut.svelte';
  import { euros, pct } from './format.js';
  import { aller } from './navigation.svelte.js';

  const PALETTE = [1, 2, 3, 4, 5, 6, 7].map((i) => `var(--serie-${i})`);
  const RESERVES = ['Inconnu', 'Non ventilé'];
  const LIVRETS = 'Livrets réglementés';

  let r = $state(null);
  let erreur = $state(null);
  let axe = $state('classe');
  let avecLivrets = $state(false);
  let demande = 0;

  async function charger() {
    const n = ++demande;
    try {
      const d = await api.repartitionGlobale(avecLivrets);
      if (n !== demande) return;
      r = d;
      erreur = null;
    } catch (e) {
      if (n === demande) erreur = String(e);
    }
  }

  onMount(charger);

  const axeCourant = $derived(r?.axes.find((a) => a.axe === axe) ?? null);
  const parts = $derived(
    (axeCourant?.categories ?? []).map((c, i) => ({
      cle: c.cle,
      libelle: c.libelle,
      montant_cents: c.valeur_cents,
      couleur: RESERVES.includes(c.cle) ? 'var(--serie-reserve)' : c.cle === LIVRETS ? 'var(--env-livret-a)' : PALETTE[i % PALETTE.length],
    })),
  );
</script>

<section class="carte repartition">
  <h2>Tous les plans</h2>
  {#if erreur}<p class="erreur">{erreur}</p>{/if}

  {#if r}
    {#if r.titres_cents === 0}
      <p class="vide">Aucune ligne dans le PEA ni le PEA-PME.</p>
    {:else}
      <p class="petit discret">
        Titres du PEA et du PEA-PME : {euros(r.titres_cents)}{#if r.avec_livrets}, plus les livrets : {euros(r.livrets_cents)}{/if}.
      </p>
      <div class="barre-outils">
        <div class="segments" role="group" aria-label="Axe">
          {#each r.axes as a (a.axe)}
            <button class:actif={axe === a.axe} aria-pressed={axe === a.axe} onclick={() => (axe = a.axe)}>{a.libelle}</button>
          {/each}
        </div>
        <label class="case">
          <input type="checkbox" bind:checked={avecLivrets} onchange={charger} disabled={!r.livrets_cents} />
          Inclure les livrets
        </label>
      </div>

      <div class="repartition-vue">
        <Donut titre={axeCourant?.libelle ?? ''} {parts} />
        <table class="table-repartition">
          <thead><tr><th>{axe === 'entreprise' ? 'Entreprise' : 'Catégorie'}</th><th>Valeur</th><th>Part</th></tr></thead>
          <tbody>
            {#each axeCourant?.categories ?? [] as c (c.cle)}
              <tr class:discret={RESERVES.includes(c.cle)}>
                <td>{c.libelle}</td>
                <td class="nombre">{euros(c.valeur_cents)}</td>
                <td class="nombre">{pct(c.part_micro, 1)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>

      {#if axe === 'entreprise'}
        {#if r.concentration}
          <h3>Concentration des titres</h3>
          <ul class="faits">
            <li>Première entreprise : <b>{r.concentration.premiere}</b>, {pct(r.concentration.premiere_micro, 1)} des titres.</li>
            <li>Les {Math.min(5, r.concentration.nombre)} premières : {pct(r.concentration.cinq_premieres_micro, 1)} des titres.</li>
            <li>{r.concentration.pour_moitie} entreprise{r.concentration.pour_moitie > 1 ? 's font' : ' fait'} la moitié des titres, sur {r.concentration.nombre}.</li>
          </ul>
          <p class="petit discret">Calculée sur les titres seuls, livrets exclus. Des faits, pas un jugement.</p>
        {/if}
        {#if r.etfs}
          <p class="petit discret">Un ETF compte pour une seule entreprise, à son nom : son contenu n'est pas détaillé. Une même société détenue dans le PEA et le PEA-PME est additionnée.</p>
        {:else}
          <p class="petit discret">Une même société détenue dans le PEA et le PEA-PME est additionnée.</p>
        {/if}
      {:else if axe === 'secteur' || axe === 'pays'}
        <p class="petit discret">Mêmes règles que la répartition de chaque plan : un ETF est compté selon sa ventilation, sinon « non ventilé » ; « Inconnu » est toujours montré.</p>
      {/if}

      <p class="petit discret">
        Lecture seule. Pour fixer une cible et préparer un versement, choisissez
        <button class="lien petit" onclick={() => aller('repartition', { enveloppe: 'PEA' })}>PEA</button> ou
        <button class="lien petit" onclick={() => aller('repartition', { enveloppe: 'PEA_PME' })}>PEA-PME</button>.
      </p>
    {/if}
  {/if}
</section>

<style>
  .barre-outils { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; }
  .barre-outils .segments { margin-bottom: 0; }
  .case { display: inline-flex; align-items: center; gap: 6px; }
  .faits { margin: 4px 0; padding-left: 20px; }
</style>
