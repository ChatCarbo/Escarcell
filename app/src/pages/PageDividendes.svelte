<script>
  import { navigation } from '../lib/navigation.svelte.js';
  import ChoixEnveloppe from '../lib/ChoixEnveloppe.svelte';
  import PortefeuilleEnveloppe from '../lib/PortefeuilleEnveloppe.svelte';
  import CalendrierDividendes from '../lib/CalendrierDividendes.svelte';
</script>

<header class="entete">
  <h1>Dividendes</h1>
  <ChoixEnveloppe />
</header>
{#key navigation.enveloppe}
  <PortefeuilleEnveloppe enveloppe={navigation.enveloppe}>
    {#snippet contenu(pf)}<CalendrierDividendes {pf} enveloppe={navigation.enveloppe} />{/snippet}
  </PortefeuilleEnveloppe>
{/key}
