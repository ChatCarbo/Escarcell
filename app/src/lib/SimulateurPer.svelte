<script>
  // Onglet PER de la page Fiscalité (0.8) : « si je verse X €, combien d'impôt en moins ? ». Des faits, jamais de
  // conseil ; rien n'est enregistré.
  import { api } from './api.js';
  import { euros, pct, versCents } from './format.js';

  let couple = $state(false);
  let parts = $state('1');
  let parentIsole = $state(false);
  let revenu = $state('');
  let avecAvis = $state(true);
  let plafond = $state('');
  let revenusPro = $state('');
  let versement = $state('');
  let moinsDe70 = $state(true);

  let s = $state(null);
  let erreur = $state('');
  let manque = $state('');

  function lireParts() {
    const n = Number(String(parts).replace(',', '.'));
    return Number.isFinite(n) && Number.isInteger(n * 2) ? n * 2 : null;
  }

  let minuterie;
  let demande = 0;
  $effect(() => {
    const d = {
      demi_parts: lireParts(),
      couple,
      parent_isole: parentIsole && !couple,
      revenu_cents: versCents(revenu),
      plafond_cents: avecAvis ? versCents(plafond) : null,
      revenus_pro_cents: avecAvis ? null : versCents(revenusPro),
      versement_cents: versCents(versement),
      moins_de_70_ans: moinsDe70,
    };
    clearTimeout(minuterie);
    s = null;
    erreur = '';
    if (d.demi_parts === null) return (manque = 'Nombre de parts : par demi-part (1 ; 1,5 ; 2…).');
    if (d.revenu_cents === null) return (manque = 'Indiquez le revenu net imposable du foyer.');
    if (avecAvis ? d.plafond_cents === null : d.revenus_pro_cents === null)
      return (manque = avecAvis ? 'Indiquez votre plafond épargne retraite (avis d\'impôt).' : 'Indiquez vos revenus professionnels nets de 2025.');
    if (d.versement_cents === null) return (manque = 'Indiquez le montant envisagé.');
    manque = '';
    const n = ++demande;
    minuterie = setTimeout(async () => {
      try {
        const r = await api.simulerPer(d);
        if (n === demande) s = r;
      } catch (e) {
        if (n === demande) erreur = String(e?.message ?? e);
      }
    }, 200);
  });
</script>

<section class="carte simulateur-per">
  <h2>Verser sur un PER</h2>
  <p class="petit discret">Combien d'impôt en moins pour un versement volontaire sur un plan d'épargne retraite. Rien n'est enregistré.</p>

  <div class="champs">
    <label>Situation
      <select bind:value={couple} onchange={() => { if (couple && Number(String(parts).replace(',', '.')) < 2) parts = '2'; }}>
        <option value={false}>personne seule</option>
        <option value={true}>couple (imposition commune)</option>
      </select>
    </label>
    <label>Nombre de parts (avis d'impôt) <input inputmode="decimal" bind:value={parts} /></label>
    {#if !couple}<label class="case"><input type="checkbox" bind:checked={parentIsole} /> Parent isolé (case T)</label>{/if}
    <label>Revenu net imposable du foyer (€) <input inputmode="decimal" bind:value={revenu} placeholder="40 000" /></label>
  </div>
  <div class="champs">
    {#if avecAvis}
      <label>Plafond épargne retraite disponible (€) <input inputmode="decimal" bind:value={plafond} placeholder="avis d'impôt" /></label>
    {:else}
      <label>Revenus professionnels nets de 2025 (€) <input inputmode="decimal" bind:value={revenusPro} /></label>
    {/if}
    <label class="case"><input type="checkbox" checked={!avecAvis} onchange={(e) => (avecAvis = !e.currentTarget.checked)} /> Je n'ai pas mon avis d'impôt</label>
  </div>
  <div class="champs">
    <label>Montant envisagé (€) <input inputmode="decimal" bind:value={versement} placeholder="3 000" /></label>
    <label class="case"><input type="checkbox" bind:checked={moinsDe70} /> J'aurai moins de 70 ans au moment du versement</label>
  </div>

  <div class="reponse" aria-live="polite">
    {#if manque}
      <p class="discret">{manque}</p>
    {:else if erreur}
      <p class="message attention">{erreur}</p>
    {:else if s}
      <p>
        Sur ce versement de {euros(s.deductible_cents + s.non_deductible_cents)}, <strong>{euros(s.deductible_cents)}</strong> {s.deductible_cents > 1 ? 'sont déductibles' : 'est déductible'}{#if s.non_deductible_cents}, {euros(s.non_deductible_cents)} ne le {s.non_deductible_cents > 1 ? 'sont' : 'est'} pas ({moinsDe70 ? `au-delà du plafond de ${euros(s.plafond_cents)}` : 'versement après 70 ans'}){/if}.
      </p>
      {#if s.plafond_indicatif}
        <p class="message attention">Plafond indicatif de {euros(s.plafond_cents)} : 10 % de vos revenus professionnels, sans les plafonds non utilisés des années précédentes. Celui de votre avis d'impôt fait foi.</p>
      {/if}
      <p>
        Impôt estimé : {euros(s.avant.a_payer_cents)} sans versement, {euros(s.apres.a_payer_cents)} avec, soit
        <strong>{euros(s.economie_cents)} de moins</strong>. Coût net du versement : {euros(s.cout_net_cents)}.
      </p>
      <p>
        Tranche du revenu : {pct(s.avant.tranche_micro, 0)}{#if s.apres.tranche_micro !== s.avant.tranche_micro}, puis {pct(s.apres.tranche_micro, 0)} après le versement{:else}, inchangée après le versement{/if}.
        {#if s.avant.tranche_micro > 0}Jusqu'à {euros(s.reste_dans_la_tranche_cents)} déduits, votre revenu reste dans la tranche à {pct(s.avant.tranche_micro, 0)}.{/if}
      </p>
      {#if s.apres.decote_cents > s.avant.decote_cents}
        <p class="petit">La décote augmente avec le versement : l'impôt baisse plus que la seule tranche ne le laisse penser.</p>
      {/if}
      {#if s.apres.non_recouvre}<p class="petit">Après le versement, l'impôt est sous 61 € : il n'est pas recouvré.</p>{/if}
      <details>
        <summary class="petit">Détail du calcul</summary>
        <table>
          <thead><tr><th></th><th class="nombre">Sans versement</th><th class="nombre">Avec</th></tr></thead>
          <tbody>
            <tr><td>Impôt du barème (quotient familial plafonné)</td><td class="nombre">{euros(s.avant.brut_cents)}</td><td class="nombre">{euros(s.apres.brut_cents)}</td></tr>
            <tr><td>Décote</td><td class="nombre">{euros(s.avant.decote_cents)}</td><td class="nombre">{euros(s.apres.decote_cents)}</td></tr>
            <tr><td>Impôt à payer</td><td class="nombre">{euros(s.avant.a_payer_cents)}</td><td class="nombre">{euros(s.apres.a_payer_cents)}</td></tr>
          </tbody>
        </table>
      </details>
      <p class="message">
        <strong>À la sortie</strong> : la déduction est un report d'impôt. En capital, les versements déduits sont ajoutés aux revenus
        de l'année de sortie et imposés au barème ; les gains sont taxés à {pct(s.pfu_sortie_micro, 1)}. €scarcell ne calcule pas
        la sortie : vos revenus futurs ne sont pas connus.
      </p>
      <p class="petit discret">
        Barème des revenus {s.bareme_revenus}, le dernier publié : celui des revenus de l'année du versement sera fixé par la
        prochaine loi de finances. Non pris en compte : réductions et crédits d'impôt, contribution sur les hauts revenus,
        demi-parts spéciales, résidence alternée, mise en commun des plafonds d'un couple. Sources : {s.source_bareme} ; {s.source_per}.
        Simulation indicative, pas un conseil.
      </p>
    {/if}
  </div>
</section>

<style>
  .champs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    margin-bottom: 0.5rem;
    align-items: flex-end;
  }
  .reponse {
    border-top: 1px solid var(--bord);
    margin-top: 0.75rem;
    padding-top: 0.5rem;
  }
</style>
