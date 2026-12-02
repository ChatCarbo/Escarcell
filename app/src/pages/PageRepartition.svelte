<script>
  import { navigation } from '../lib/navigation.svelte.js';
  import ChoixEnveloppe from '../lib/ChoixEnveloppe.svelte';
  import PortefeuilleEnveloppe from '../lib/PortefeuilleEnveloppe.svelte';
  import Repartition from '../lib/Repartition.svelte';
</script>

<header class="entete">
  <h1>Répartition</h1>
  <ChoixEnveloppe />
</header>
{#key navigation.enveloppe}
  <PortefeuilleEnveloppe enveloppe={navigation.enveloppe}>
    {#snippet contenu(pf)}<Repartition {pf} enveloppe={navigation.enveloppe} />{/snippet}
  </PortefeuilleEnveloppe>
{/key}
