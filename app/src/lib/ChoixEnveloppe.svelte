<script>
  // Choix de l'enveloppe (PEA ou PEA-PME) des pages Répartition, Dividendes et Fiscalité (onglet Retrait du PEA).
  // Le choix est partagé entre ces pages, et repris quand on y arrive depuis la page PEA ou PEA-PME.
  import { navigation } from './navigation.svelte.js';
</script>

<div class="segments" role="group" aria-label="Enveloppe">
  {#each [['PEA', 'PEA'], ['PEA_PME', 'PEA-PME']] as [code, nom] (code)}
    <button class:actif={navigation.enveloppe === code} aria-pressed={navigation.enveloppe === code} onclick={() => (navigation.enveloppe = code)}>{nom}</button>
  {/each}
</div>
