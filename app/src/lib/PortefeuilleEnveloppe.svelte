<script>
  // Charge les lignes de l'enveloppe choisie (PEA ou PEA-PME) et les passe au contenu de la page (0.6.5).
  // Les cours ne sont pas actualisés ici : ils le sont sur la page de l'enveloppe.
  import { api } from './api.js';
  import { aller } from './navigation.svelte.js';

  /** enveloppe : 'PEA' ou 'PEA_PME' ; contenu : snippet recevant le portefeuille. */
  let { enveloppe, contenu } = $props();

  let pf = $state(null);
  let erreur = $state(null);
  let demande = 0;
  const nom = $derived(enveloppe === 'PEA_PME' ? 'PEA-PME' : 'PEA');

  $effect(() => {
    const env = enveloppe;
    const n = ++demande;
    pf = null;
    erreur = null;
    api.positions(env).then(
      (r) => { if (n === demande) pf = r; },
      (e) => { if (n === demande) erreur = String(e); },
    );
  });
</script>

{#if erreur}
  <p class="erreur">{erreur}</p>
{:else if pf && !pf.lignes.length}
  <p class="vide">
    Aucune ligne dans le {nom}.
    <button class="lien" onclick={() => aller(enveloppe === 'PEA_PME' ? 'pea-pme' : 'pea')}>Ajouter des lignes sur la page {nom}</button>
  </p>
{:else if pf}
  {@render contenu(pf)}
{/if}
