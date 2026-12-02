<script>
  import { navigation } from '../lib/navigation.svelte.js';
  import ChoixEnveloppe from '../lib/ChoixEnveloppe.svelte';
  import RetraitPea from '../lib/RetraitPea.svelte';
</script>

<header class="entete">
  <h1>Retrait du PEA</h1>
  <ChoixEnveloppe />
</header>
{#key navigation.enveloppe}<RetraitPea enveloppe={navigation.enveloppe} page />{/key}
