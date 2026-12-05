<script>
  import EvolutionPatrimoine from '../lib/EvolutionPatrimoine.svelte';
  import Reperes from '../lib/Reperes.svelte';

  // Même période pour la courbe du patrimoine et les repères (0.7.5).
  let periode = $state('3a');
</script>

<header class="entete"><h1>Évolution du patrimoine</h1></header>
<EvolutionPatrimoine bind:periode />
<Reperes {periode} />
