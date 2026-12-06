<script>
  // « Mon versement » (0.8) : trois questions (combien et à quel rythme, quoi acheter, chez quel courtier), puis la
  // réponse en phrases. Calcul au cours du jour, frais du courtier compris ; jamais de vente ; rien n'est enregistré
  // dans le portefeuille ; rien sur le moment d'acheter.
  import { untrack } from 'svelte';
  import { api } from './api.js';
  import { euros, pct, versCents, pctVersMicro } from './format.js';
  import Courtier from './Courtier.svelte';

  let { enveloppe = 'PEA', pf = null } = $props();

  let plan = $state(null); // plan enregistré
  let reponse = $state(null); // plan calculé sur la saisie en cours
  let erreur = $state('');
  let message = $state('');
  let montant = $state('');
  let rythme = $state('mensuel');
  let lignes = $state([]); // { isin, nom, texte }
  let planProgramme = $state(false);
  let tolerance = $state('1');
  let minimumPlan = $state('');
  let voirCourtier = $state(false);
  let recherche = $state('');
  let resultats = $state([]);

  const texteEuros = (c) => (c ? (c / 100).toLocaleString('fr-FR', { maximumFractionDigits: 2, useGrouping: false }) : '');
  const textePct = (m) => (m / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: 4 });
  const points = (m) => (m / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  const dateFr = (iso) => (iso ? iso.split('-').reverse().join('/') : '');
  const RYTHMES = { mensuel: 'chaque mois', trimestriel: 'chaque trimestre', unique: 'une seule fois' };

  function appliquer(p) {
    plan = p;
    if (p.reglages) {
      montant = texteEuros(p.reglages.montant_cents);
      rythme = p.reglages.frequence;
      tolerance = points(p.reglages.tolerance_micro);
      minimumPlan = texteEuros(p.reglages.ordre_min_cents);
    }
    planProgramme = p.plan_programme;
    const source = p.cibles.length ? p.cibles : p.proportions_actuelles;
    lignes = source.map((c) => ({ isin: c.isin, nom: c.nom, texte: textePct(c.poids_micro) }));
  }

  async function charger() {
    try {
      appliquer(await api.planVersements(enveloppe));
      erreur = '';
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }

  // Rechargé quand on change de plan seulement : une actualisation des cours ne doit pas effacer la saisie.
  $effect(() => {
    enveloppe;
    untrack(charger);
  });

  // Après un changement de formule : le plan enregistré est relu (nom de la formule), la saisie est gardée et la
  // réponse recalculée.
  let tour = $state(0);
  async function apresCourtier() {
    try {
      const p = await api.planVersements(enveloppe);
      plan = p;
      if (!p.plan_programme_possible) planProgramme = false;
      tour++;
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }

  const total = $derived(lignes.reduce((s, l) => s + (pctVersMicro(l.texte) ?? 0), 0));
  const totalTexte = $derived(
    total === 1e6 ? '100 % ✓' : total < 1e6 ? `il manque ${pct(1e6 - total, 2)}` : `${pct(total - 1e6, 2)} de trop`,
  );

  // Saisie lue : null si incomplète, avec la raison.
  function saisie() {
    const m = versCents(montant);
    if (!m || m <= 0) return { manque: 'Indiquez le montant du versement.' };
    if (!lignes.length) return { manque: 'Ajoutez au moins une valeur à acheter.' };
    const cibles = [];
    for (const l of lignes) {
      const p = pctVersMicro(l.texte);
      if (p === null || p <= 0) return { manque: `Proportion de ${l.nom} : indiquez un pourcentage (ou retirez la ligne).` };
      cibles.push({ isin: l.isin, poids_micro: p });
    }
    if (total !== 1e6) return { manque: 'Complétez les proportions jusqu\'à 100 % pour voir la réponse.' };
    const t = pctVersMicro(tolerance);
    const min = minimumPlan.trim() === '' ? 0 : versCents(minimumPlan);
    if (t === null || t <= 0 || min === null || min < 0) return { manque: 'Réglages avancés : indiquez des nombres positifs.' };
    return { plan: { montant_cents: m, frequence: rythme, ordre_min_cents: min, tolerance_micro: t }, cibles };
  }

  // La réponse se recalcule à chaque changement (sans rien enregistrer).
  let minuterie;
  let demande = 0;
  $effect(() => {
    const s = saisie();
    const prog = planProgramme;
    tour;
    pf;
    clearTimeout(minuterie);
    if (s.manque) {
      reponse = null;
      return;
    }
    const n = ++demande;
    minuterie = setTimeout(async () => {
      try {
        const r = await api.apercuPlanVersements(enveloppe, s.plan, s.cibles, prog);
        if (n === demande) reponse = r;
      } catch (e) {
        if (n === demande) reponse = { erreur: String(e?.message ?? e), ordres: [] };
      }
    }, 250);
  });
  const manque = $derived(saisie().manque ?? null);

  async function enregistrer() {
    message = '';
    const s = saisie();
    if (s.manque) return (message = s.manque);
    try {
      appliquer(await api.enregistrerMonPlan(enveloppe, s.plan, s.cibles, planProgramme));
      message = 'Plan enregistré.';
    } catch (e) {
      message = String(e?.message ?? e);
    }
  }

  function repartirDuPortefeuille() {
    if (!plan) return;
    lignes = plan.proportions_actuelles.map((c) => ({ isin: c.isin, nom: c.nom, texte: textePct(c.poids_micro) }));
  }

  function ajouter(isin, nom) {
    if (!lignes.some((l) => l.isin === isin)) lignes = [...lignes, { isin, nom, texte: '' }];
    recherche = '';
    resultats = [];
  }

  let minuterieRecherche;
  $effect(() => {
    const q = recherche;
    clearTimeout(minuterieRecherche);
    if (!q.trim()) {
      resultats = [];
      return;
    }
    minuterieRecherche = setTimeout(async () => {
      try {
        resultats = (await api.rechercherValeurs(q)).slice(0, 8);
      } catch {
        resultats = [];
      }
    }, 300);
  });

  const achats = $derived((reponse?.ordres ?? []).filter((o) => o.actions > 0));
  const detenuesHors = $derived(
    (plan?.proportions_actuelles ?? []).filter((c) => !lignes.some((l) => l.isin === c.isin)),
  );
</script>

<section class="carte mon-versement">
  <h3>Mon versement</h3>
  <p class="petit discret">Combien acheter de chaque valeur à votre prochain versement, frais compris. Sans vente.</p>
  {#if erreur}<p class="message alerte">{erreur}</p>{/if}

  <ol class="etapes">
    <li>
      <h4>Combien, et à quel rythme ?</h4>
      <div class="champs">
        <label>Montant (€) <input inputmode="decimal" bind:value={montant} placeholder="500" /></label>
        <label>Rythme
          <select bind:value={rythme}>
            {#each Object.entries(RYTHMES) as [v, t] (v)}<option value={v}>{t}</option>{/each}
          </select>
        </label>
      </div>
    </li>

    <li>
      <h4>Quoi acheter, et dans quelles proportions ?</h4>
      {#if lignes.length}
        <table class="table-proportions">
          <thead><tr><th>Valeur</th><th class="nombre">Proportion (%)</th><th></th></tr></thead>
          <tbody>
            {#each lignes as l, i (l.isin)}
              <tr>
                <td>{l.nom}</td>
                <td class="nombre"><input class="poids-cible" inputmode="decimal" bind:value={lignes[i].texte} aria-label="Proportion de {l.nom}" /></td>
                <td><button class="lien petit" title="Retirer" onclick={() => (lignes = lignes.filter((x) => x.isin !== l.isin))}>✕</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class:positif={total === 1e6} class:negatif={total !== 1e6}><strong>Total : {totalTexte}</strong></p>
      {:else}
        <p class="discret">Ajoutez les valeurs à acheter, avec leur proportion.</p>
      {/if}
      <p class="petit">
        {#if plan?.proportions_actuelles.length}<button class="lien" onclick={repartirDuPortefeuille}>Reprendre les proportions actuelles du portefeuille</button>{/if}
        {#each detenuesHors as c (c.isin)} · <button class="lien" onclick={() => ajouter(c.isin, c.nom)}>Ajouter {c.nom}</button>{/each}
      </p>
      <label class="recherche-valeurs">Ajouter une valeur pas encore détenue (nom, mnémonique ou ISIN)<input type="search" bind:value={recherche} /></label>
      {#if resultats.length}
        <ul class="petit liste-ajout">
          {#each resultats as v (v.isin + v.mic)}<li><button class="lien" onclick={() => ajouter(v.isin, v.nom)}>{v.nom}</button> <span class="discret">{v.mnemonique} · {v.place}</span></li>{/each}
        </ul>
      {/if}
      <p class="petit discret">Proportions par valeur. Pour une cible par secteur ou par pays, voir la page Répartition.</p>
    </li>

    <li>
      <h4>Chez quel courtier ?</h4>
      <p>
        Formule : <strong>{plan?.formule ?? '…'}</strong>
        <button class="lien petit" onclick={() => (voirCourtier = !voirCourtier)}>{voirCourtier ? 'Fermer' : 'Changer'}</button>
      </p>
      {#if voirCourtier}<Courtier {enveloppe} onchange={apresCourtier} />{/if}
      {#if plan?.plan_programme_possible}
        <label class="case"><input type="checkbox" bind:checked={planProgramme} /> Ce versement passe par le plan d'investissement programmé de mon courtier (frais offerts)</label>
      {/if}
    </li>
  </ol>

  <details class="avance">
    <summary class="petit">Réglages avancés</summary>
    <div class="champs">
      <label>Écart accepté pour dire « proportions atteintes » (points) <input inputmode="decimal" bind:value={tolerance} /></label>
      <label>Montant minimal d'un ordre (€) <input inputmode="decimal" bind:value={minimumPlan} placeholder="aucun" /></label>
    </div>
    <p class="petit discret">Le montant minimal retenu est le plus grand de celui-ci et de celui de votre courtier.</p>
  </details>

  <div class="boutons">
    <button class="principal" onclick={enregistrer}>Enregistrer mon plan</button>
    {#if message}<span class="petit">{message}</span>{/if}
  </div>

  <div class="reponse" aria-live="polite">
    {#if manque}
      <p class="discret">{manque}</p>
    {:else if !reponse}
      <p class="discret">Calcul…</p>
    {:else if reponse.erreur}
      <p class="message attention">{reponse.erreur}</p>
    {:else}
      {#if reponse.versement_plafonne}
        <p class="message attention">Versement ramené à {euros(reponse.montant_cents)} : c'est ce qu'il reste sous le plafond de versements du plan.</p>
      {/if}
      {#if achats.length}
        <p>Pour ce versement de <strong>{euros(reponse.montant_cents)}</strong> :</p>
        <ul class="ordres">
          {#each achats as o (o.isin)}
            <li>achetez <strong>{o.actions} {o.nom}</strong>, environ {euros(o.montant_cents)}{#if o.frais_cents} (frais {euros(o.frais_cents)}){/if}</li>
          {/each}
        </ul>
        <p>
          {#if reponse.plan_programme}
            Frais : 0 € (plan programmé, « {reponse.formule} »).
          {:else}
            Frais estimés : {euros(reponse.frais_cents)} (« {reponse.formule} »).
            {#if reponse.ordre_gratuit}Si l'achat de {reponse.ordre_gratuit.nom} est votre premier ordre du mois, ses frais ({euros(reponse.ordre_gratuit.economie_cents)}) sont offerts.{/if}
          {/if}
        </p>
        {#if reponse.non_investi_cents > 0}<p>Il restera environ {euros(reponse.non_investi_cents)} sur le compte espèces : un titre ne se coupe pas.</p>{/if}
      {:else}
        <p class="message attention">Aucun achat possible avec ce montant : les titres sont plus chers que la part de chacun{#if reponse.ordre_minimum_cents}, ou les ordres seraient sous le minimum de {euros(reponse.ordre_minimum_cents)}{/if}.</p>
      {/if}
      {#if reponse.reportees.length}
        <p>Pas d'achat de {reponse.reportees.join(', ')} cette fois : l'ordre serait sous le montant minimal ({euros(reponse.ordre_minimum_cents)}). Ce sera pour un prochain versement.</p>
      {/if}
      {#if reponse.hors_cible.length}
        <p class="petit">Hors du plan (rien n'y est acheté) : {reponse.hors_cible.join(', ')}.</p>
      {/if}
      {#if rythme !== 'unique'}
        <p>
          {#if reponse.versements_pour_cible === 0}
            Vos proportions sont déjà atteintes, à {points(reponse.reglages?.tolerance_micro ?? pctVersMicro(tolerance))} point près.
          {:else if reponse.versements_pour_cible}
            À cours constants, vos proportions seront atteintes (à {tolerance} point près) dans {reponse.versements_pour_cible} versement{reponse.versements_pour_cible > 1 ? 's' : ''} environ.
          {:else}
            À cours constants, vos proportions ne sont pas atteintes en 600 versements avec ce montant.
          {/if}
        </p>
        {#if reponse.plafond}
          <p class="petit">Au rythme de {euros(versCents(montant))} {RYTHMES[rythme]}, le plafond de versements serait atteint au {reponse.plafond.versements}<sup>e</sup> versement, vers le {dateFr(reponse.plafond.date)}.</p>
        {/if}
      {/if}
      {#if achats.length}
        <details>
          <summary class="petit">Après cet achat</summary>
          <table>
            <thead><tr><th>Valeur</th><th class="nombre">Avant</th><th class="nombre">Après</th><th class="nombre">Voulu</th></tr></thead>
            <tbody>
              {#each reponse.ordres as o (o.isin)}
                <tr><td>{o.nom}</td><td class="nombre">{pct(o.poids_avant_micro, 1)}</td><td class="nombre">{pct(o.poids_apres_micro, 1)}</td><td class="nombre">{pct(o.cible_micro, 1)}</td></tr>
              {/each}
            </tbody>
          </table>
        </details>
      {/if}
      <p class="petit discret">
        Calcul au cours du jour : les montants réels dépendront du cours d'exécution. €scarcell n'enregistre aucun achat
        (saisissez-les comme d'habitude), ne propose jamais de vente et ne dit rien du moment d'acheter.
      </p>
    {/if}
  </div>
</section>

<style>
  .etapes {
    padding-left: 1.4rem;
    margin: 0.5rem 0;
  }
  .etapes > li {
    margin-bottom: 0.75rem;
  }
  .etapes h4 {
    margin: 0 0 0.4rem;
  }
  .champs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
  .table-proportions {
    width: auto;
  }
  .ordres {
    margin: 0.25rem 0 0.5rem;
  }
  .reponse {
    border-top: 1px solid var(--bord);
    margin-top: 0.75rem;
    padding-top: 0.5rem;
  }
  .avance {
    margin: 0.5rem 0;
  }
</style>
