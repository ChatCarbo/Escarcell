<script>
  // Variation du jour (0.7.5) : exacte ou « indisponible », toujours avec sa séance et les lignes écartées.
  import { eurosSigne, pctSigne } from './format.js';

  /** @type {{ v: any, detail?: boolean }} */
  let { v, detail = true } = $props();

  const seance = $derived(
    v?.seance
      ? new Date(v.seance + 'T00:00:00').toLocaleDateString('fr-FR', { weekday: 'long', day: '2-digit', month: '2-digit' })
      : '',
  );
  const heure = $derived(
    v?.horodatage ? new Date(v.horodatage * 1000).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }).replace(':', '\u00a0h\u00a0') : '',
  );
  const ecartees = $derived((v?.exclues ?? []).map((e) => `${e.nom} : ${e.raison}`).join('\n'));
</script>

{#if v && v.cents !== null && v.cents !== undefined}
  <strong class:positif={v.cents > 0} class:negatif={v.cents < 0}>
    {eurosSigne(v.cents)}{#if v.micro !== null && v.micro !== undefined} <span class="taux">({pctSigne(v.micro)})</span>{/if}
  </strong>
  {#if detail}
    <span class="discret petit">
      Séance du {seance}{#if heure}, cours de {heure}{/if}
      {#if v.retenues < v.total}
        · <span class="souligne" title={ecartees}>sur {v.retenues} ligne{v.retenues > 1 ? 's' : ''} sur {v.total}</span>
      {/if}
    </span>
  {/if}
{:else}
  <strong class="discret">indisponible</strong>
  {#if detail}
    <span class="discret petit" title={ecartees}>
      {#if !v || v.total === 0}Aucune ligne de titres.{:else}Actualisez les cours du PEA : aucune ligne n'a de cours et de clôture de la même séance.{/if}
    </span>
  {/if}
{/if}

<style>
  .taux { font-size: 0.8em; font-weight: 500; }
  .souligne { text-decoration: underline dotted; cursor: help; }
</style>
