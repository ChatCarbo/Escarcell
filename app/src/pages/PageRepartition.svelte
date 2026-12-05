<script>
  import { navigation } from '../lib/navigation.svelte.js';
  import PortefeuilleEnveloppe from '../lib/PortefeuilleEnveloppe.svelte';
  import Repartition from '../lib/Repartition.svelte';
  import RepartitionGlobale from '../lib/RepartitionGlobale.svelte';

  // 0.7.5 : « Tous les plans » (lecture seule) par défaut ; PEA ou PEA-PME pour la cible et le rééquilibrage.
  const CHOIX = [['TOUS', 'Tous les plans'], ['PEA', 'PEA'], ['PEA_PME', 'PEA-PME']];
  const actif = $derived(navigation.repartitionTous ? 'TOUS' : navigation.enveloppe);

  function choisir(code) {
    navigation.repartitionTous = code === 'TOUS';
    if (code !== 'TOUS') navigation.enveloppe = code;
  }
</script>

<header class="entete">
  <h1>Répartition</h1>
  <div class="segments" role="group" aria-label="Plans">
    {#each CHOIX as [code, nom] (code)}
      <button class:actif={actif === code} aria-pressed={actif === code} onclick={() => choisir(code)}>{nom}</button>
    {/each}
  </div>
</header>
{#if navigation.repartitionTous}
  <RepartitionGlobale />
{:else}
  {#key navigation.enveloppe}
    <PortefeuilleEnveloppe enveloppe={navigation.enveloppe}>
      {#snippet contenu(pf)}<Repartition {pf} enveloppe={navigation.enveloppe} />{/snippet}
    </PortefeuilleEnveloppe>
  {/key}
{/if}
