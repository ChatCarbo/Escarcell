<script>
  // Page Fiscalité (0.8) : onglets « Retrait du PEA » (page de la 0.4, déplacée) et « PER ».
  import { navigation } from '../lib/navigation.svelte.js';
  import ChoixEnveloppe from '../lib/ChoixEnveloppe.svelte';
  import RetraitPea from '../lib/RetraitPea.svelte';
  import SimulateurPer from '../lib/SimulateurPer.svelte';

  const ONGLETS = [['retrait', 'Retrait du PEA'], ['per', 'PER']];
</script>

<header class="entete">
  <h1>Fiscalité</h1>
  <div class="segments" role="group" aria-label="Simulateurs">
    {#each ONGLETS as [code, nom] (code)}
      <button class:actif={navigation.fiscalite === code} aria-pressed={navigation.fiscalite === code} onclick={() => (navigation.fiscalite = code)}>{nom}</button>
    {/each}
  </div>
</header>
{#if navigation.fiscalite === 'per'}
  <SimulateurPer />
{:else}
  <ChoixEnveloppe />
  {#key navigation.enveloppe}<RetraitPea enveloppe={navigation.enveloppe} page />{/key}
{/if}
