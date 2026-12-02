<script>
  // Simulation de l'impôt d'un retrait du PEA. Rien n'est enregistré.
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import { euros, pct, versCents, aujourdHui } from './format.js';

  // page : simulateur affiché seul sur sa page (0.6.5), ouvert d'emblée.
  let { enveloppe = 'PEA', page = false } = $props();

  let ouvert = $state(false);
  let montant = $state('');
  let tout = $state(false);
  let date = $state(aujourdHui());
  let valeur = $state('');
  let versements = $state('');
  let ouverture = $state('');
  let source = $state(null);
  let resultat = $state(null);
  let erreur = $state(null);
  let demande = 0;

  const texte = (c) => (c === null || c === undefined ? '' : (c / 100).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false }));
  const jour = (iso) => iso.split('-').reverse().join('/');

  async function ouvrir() {
    ouvert = !ouvert;
    if (!ouvert) return;
    try {
      const d = await api.donneesRetraitPea(enveloppe);
      valeur = texte(d.valeur_cents);
      versements = texte(d.versements_cents);
      source = d.versements_source;
      ouverture = d.ouverture ?? '';
      erreur = null;
    } catch (e) {
      erreur = String(e);
    }
  }

  onMount(() => {
    if (page) ouvrir();
  });

  async function simuler() {
    const n = ++demande;
    resultat = null;
    const v = versCents(valeur);
    const vers = versCents(versements);
    const m = tout ? v : versCents(montant);
    if (v === null || v <= 0) return (erreur = 'Indiquez la valeur du plan, en euros.');
    if (vers === null || vers < 0) return (erreur = 'Indiquez le total de vos versements nets, en euros.');
    if (m === null || m <= 0) return (erreur = 'Indiquez le montant à retirer, en euros.');
    if (!/^\d{4}-\d{2}-\d{2}$/.test(ouverture)) return (erreur = "Indiquez la date d'ouverture du plan.");
    try {
      const r = await api.simulerRetraitPea({ montant_cents: m, date, valeur_cents: v, versements_cents: vers, ouverture });
      if (n !== demande) return;
      resultat = r;
      erreur = null;
    } catch (e) {
      if (n === demande) erreur = String(e);
    }
  }
</script>

<section class="carte retrait-pea">
  <div class="entete-carte">
    <h2>Simuler un retrait</h2>
    {#if !page}<button onclick={ouvrir}>{ouvert ? 'Fermer' : 'Simuler…'}</button>{/if}
  </div>

  {#if ouvert}
    <p class="petit discret">Estimation de l'impôt et des prélèvements sociaux d'un retrait. Rien n'est enregistré.</p>
    <div class="grille-retrait">
      <label>Montant retiré (€)
        <input bind:value={montant} disabled={tout} inputmode="decimal" placeholder="5 000" />
      </label>
      <label class="case"><input type="checkbox" bind:checked={tout} /> Tout retirer (clôture)</label>
      <label>Date du retrait <input type="date" bind:value={date} /></label>
      <label>Valeur du plan (€)
        <input bind:value={valeur} inputmode="decimal" />
        <span class="petit discret">Valeur des titres ; ajoutez vos liquidités.</span>
      </label>
      <label>Versements nets (€)
        <input bind:value={versements} inputmode="decimal" />
        <span class="petit discret">
          {#if source === 'saisie'}Repris des réglages de « Mon épargne ».
          {:else if source === 'operations'}D'après vos opérations enregistrées.
          {:else if source === 'investi'}<span class="attention-texte">Estimé avec le montant investi (quantité × PRU) : remplacez-le par le total réellement versé, indiqué par votre courtier.</span>
          {:else}Total versé, moins le capital des retraits passés.{/if}
        </span>
      </label>
      <label>Ouverture du plan <input type="date" bind:value={ouverture} /></label>
    </div>
    <button class="principal" onclick={simuler}>Calculer</button>

    {#if erreur}<p class="erreur">{erreur}</p>{/if}

    {#if resultat}
      <table class="resultat-retrait">
        <tbody>
          <tr><th>Montant retiré</th><td>{euros(resultat.retrait_cents)}</td></tr>
          <tr><th>Gain du plan</th><td class={resultat.gain_du_plan_cents < 0 ? 'negatif' : ''}>{euros(resultat.gain_du_plan_cents)}</td></tr>
          <tr><th>Part de gain dans le retrait</th><td>{euros(resultat.part_de_gain_cents)}</td></tr>
          <tr><th>Impôt sur le revenu ({pct(resultat.taux_ir_micro, 1)})</th><td>{euros(resultat.impot_revenu_cents)}</td></tr>
          <tr><th>Prélèvements sociaux ({pct(resultat.taux_ps_micro, 1)})</th><td>{euros(resultat.prelevements_sociaux_cents)}</td></tr>
          <tr class="total"><th>Net perçu</th><td class="positif">{euros(resultat.net_cents)}</td></tr>
        </tbody>
      </table>

      <ul class="petit notes-retrait">
        {#if resultat.part_de_gain_cents === 0}
          <li>Le plan n'est pas en gain : aucun prélèvement.</li>
        {/if}
        {#if resultat.cinq_ans}
          <li>Plan de plus de 5 ans : gain exonéré d'impôt sur le revenu, seuls les prélèvements sociaux sont dus.
            {resultat.cloture ? 'Le retrait de toute la valeur clôture le plan.' : 'Le plan reste ouvert ; vous pouvez continuer à verser.'}</li>
        {:else}
          <li class="attention">Plan de moins de 5 ans (5 ans le {jour(resultat.date_cinq_ans)}) : un retrait <strong>clôture le plan</strong>,
            sauf création ou reprise d'entreprise, licenciement, invalidité ou mise à la retraite anticipée.</li>
          <li>Calcul au prélèvement forfaitaire unique. Vous pouvez opter pour le barème progressif de l'impôt sur le revenu
            dans votre déclaration (option globale, non calculée ici).</li>
        {/if}
        {#if resultat.approximatif}
          <li>Plan ouvert avant 2018 : une partie des gains relève des taux historiques des prélèvements sociaux. Calcul au taux actuel : <strong>approximatif</strong>.</li>
        {/if}
        <li class="discret">Règles et taux en vigueur au 28/11/2026 : prélèvements sociaux 18,6 % depuis le 01/01/2026 (17,2 % avant),
          impôt sur le revenu 12,8 % avant 5 ans. Sources : impots.gouv.fr, service-public.gouv.fr (F2385), BOFiP BOI-RPPM-RCM-40-50.</li>
      </ul>
    {/if}
  {/if}
</section>
