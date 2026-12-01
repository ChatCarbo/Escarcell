<script>
  import { api } from './api.js';
  import { euros, pct, versCents, pctVersMicro } from './format.js';

  // Plan de versements : comment répartir chaque versement pour se rapprocher de la cible, sans jamais vendre.
  // Rien n'est enregistré dans le portefeuille ; aucun conseil sur le moment d'acheter.
  let { enveloppe = 'PEA', pf = null } = $props();

  let plan = $state(null);
  let erreur = $state('');
  let reglages = $state({ montant: '', frequence: 'mensuel', minimum: '', tolerance: '1' });
  let cibles = $state([]); // { isin, nom, poids (texte %) }
  let recherche = $state('');
  let resultats = $state([]);

  const texteEuros = (c) => (c === null || c === undefined ? '' : String(c / 100).replace('.', ','));
  const textePct = (m) => String(m / 1e4).replace('.', ',');

  function appliquer(p) {
    plan = p;
    if (p.reglages) {
      reglages = {
        montant: texteEuros(p.reglages.montant_cents),
        frequence: p.reglages.frequence,
        minimum: p.reglages.ordre_min_cents ? texteEuros(p.reglages.ordre_min_cents) : '',
        tolerance: textePct(p.reglages.tolerance_micro),
      };
    }
    cibles = p.cibles.map((c) => ({ isin: c.isin, nom: c.nom, poids: textePct(c.poids_micro) }));
  }

  let charge = false;
  async function ouvrir(e) {
    if (!e.currentTarget.open || charge) return;
    charge = true;
    await recharger();
  }
  async function recharger() {
    try {
      appliquer(await api.planVersements(enveloppe));
    } catch (e) {
      erreur = String(e);
    }
  }

  async function enregistrerReglages() {
    erreur = '';
    const montant = versCents(reglages.montant);
    if (!montant || montant <= 0) return (erreur = 'Indiquez le montant de chaque versement.');
    try {
      appliquer(
        await api.enregistrerPlanVersement(enveloppe, {
          montant_cents: montant,
          frequence: reglages.frequence,
          ordre_min_cents: versCents(reglages.minimum) ?? 0,
          tolerance_micro: pctVersMicro(reglages.tolerance) ?? 10000,
        }),
      );
    } catch (e) {
      erreur = String(e);
    }
  }

  async function enregistrerCibles() {
    erreur = '';
    const saisies = cibles.map((c) => ({ isin: c.isin, poids_micro: pctVersMicro(c.poids) ?? 0 }));
    try {
      appliquer(await api.enregistrerCiblesVersement(enveloppe, saisies));
    } catch (e) {
      erreur = String(e);
    }
  }

  const somme = $derived(cibles.reduce((s, c) => s + (pctVersMicro(c.poids) ?? 0), 0));
  const detenuesHorsCible = $derived(
    (pf?.lignes ?? []).filter((l) => l.isin && l.quantite_micro > 0 && !cibles.some((c) => c.isin === l.isin)),
  );

  function ajouter(isin, nom) {
    if (!cibles.some((c) => c.isin === isin)) cibles = [...cibles, { isin, nom, poids: '' }];
    recherche = '';
    resultats = [];
  }

  let minuterie;
  $effect(() => {
    const q = recherche;
    clearTimeout(minuterie);
    if (!q.trim()) {
      resultats = [];
      return;
    }
    minuterie = setTimeout(async () => {
      try {
        resultats = (await api.rechercherValeurs(q)).slice(0, 8);
      } catch {
        resultats = [];
      }
    }, 300);
  });

  const dateFr = (iso) => (iso ? iso.split('-').reverse().join('/') : '');
</script>

<details class="carte plan-versements" ontoggle={ouvrir}>
  <summary><h3>Plan de versements</h3> <span class="petit discret">répartir chaque versement vers votre cible, sans vendre</span></summary>

  {#if erreur}<p class="message alerte">{erreur}</p>{/if}

  <div class="bloc-suivi">
    <h4>Versements</h4>
    <div class="champs">
      <label>Montant de chaque versement (€)<input inputmode="decimal" bind:value={reglages.montant} /></label>
      <label>Fréquence
        <select bind:value={reglages.frequence}><option value="mensuel">mensuelle</option><option value="trimestriel">trimestrielle</option></select>
      </label>
      <label>Minimum par ordre (€, frais de courtage)<input inputmode="decimal" bind:value={reglages.minimum} placeholder="0" /></label>
      <label>Tolérance autour de la cible (points)<input inputmode="decimal" bind:value={reglages.tolerance} /></label>
    </div>
    <div class="actions"><button onclick={enregistrerReglages}>Enregistrer</button></div>
  </div>

  <div class="bloc-suivi">
    <h4>Répartition cible</h4>
    {#if cibles.length}
      <table>
        <thead><tr><th>Valeur</th><th class="nombre">Cible (%)</th><th></th></tr></thead>
        <tbody>
          {#each cibles as c, i (c.isin)}
            <tr>
              <td>{c.nom} <span class="petit discret">{c.isin}</span></td>
              <td class="nombre"><input class="poids-cible" inputmode="decimal" bind:value={cibles[i].poids} /></td>
              <td><button class="lien" onclick={() => (cibles = cibles.filter((x) => x.isin !== c.isin))}>Retirer</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class:negatif={somme !== 1e6}>Total : {pct(somme, 2)}{somme !== 1e6 ? ' — la cible doit faire exactement 100 %' : ''}</p>
    {:else}
      <p class="discret">Aucune cible : ajoutez vos lignes et les valeurs que vous voulez acheter, avec leur poids.</p>
    {/if}
    {#if detenuesHorsCible.length}
      <p class="petit">
        Ajouter une ligne détenue :
        {#each detenuesHorsCible as l (l.isin)}<button class="lien" onclick={() => ajouter(l.isin, l.nom)}>{l.nom}</button> {/each}
      </p>
    {/if}
    <label class="recherche-valeurs">Ajouter une autre valeur (nom, mnémonique ou ISIN)<input type="search" bind:value={recherche} /></label>
    {#if resultats.length}
      <ul class="petit liste-ajout">
        {#each resultats as v (v.isin + v.mic)}<li><button class="lien" onclick={() => ajouter(v.isin, v.nom)}>{v.nom}</button> <span class="discret">{v.mnemonique} · {v.place}</span></li>{/each}
      </ul>
    {/if}
    <div class="actions"><button onclick={enregistrerCibles}>Enregistrer la cible</button></div>
  </div>

  {#if plan}
    <div class="bloc-suivi">
      <h4>Prochain versement</h4>
      {#if plan.hors_cible.length}
        <p class="message attention">Lignes détenues sans cible (elles ne reçoivent rien et ne comptent pas dans le calcul) : {plan.hors_cible.join(', ')}.</p>
      {/if}
      {#if plan.erreur}
        <p class="message attention">{plan.erreur}</p>
      {:else}
        {#if plan.versement_plafonne}
          <p class="message attention">Versement plafonné à {euros(plan.montant_cents)} : c'est la capacité restante sous le plafond de l'enveloppe.</p>
        {/if}
        <table>
          <thead><tr><th>Valeur</th><th class="nombre">Actions</th><th class="nombre">Montant estimé</th><th class="nombre">Poids avant</th><th class="nombre">Poids après</th><th class="nombre">Cible</th></tr></thead>
          <tbody>
            {#each plan.ordres as o (o.isin)}
              <tr>
                <td>{o.nom}</td>
                <td class="nombre">{o.actions}</td>
                <td class="nombre">{o.actions ? euros(o.montant_cents) : '—'}</td>
                <td class="nombre">{pct(o.poids_avant_micro, 1)}</td>
                <td class="nombre">{pct(o.poids_apres_micro, 1)}</td>
                <td class="nombre">{pct(o.cible_micro, 1)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if plan.reportees.length}<p>Reporté au versement suivant (ordre sous le minimum) : {plan.reportees.join(', ')}.</p>{/if}
        {#if plan.ordres.every((o) => o.actions === 0)}<p class="message attention">Aucun ordre n'atteint le minimum par ordre fixé.</p>{/if}
        <p>Non investi : {euros(plan.non_investi_cents)}. Plus grand écart restant à la cible : {pct(plan.ecart_max_micro, 1)}.</p>
        <p>
          {#if plan.versements_pour_cible === null}
            À cours constants, la cible n'est pas atteinte en 600 versements avec ces réglages.
          {:else if plan.versements_pour_cible === 0}
            Chaque ligne est déjà à moins de {(plan.reglages.tolerance_micro / 1e4).toLocaleString('fr-FR')} point de sa cible.
          {:else}
            À cours constants, chaque ligne serait à moins de {(plan.reglages.tolerance_micro / 1e4).toLocaleString('fr-FR')} point de sa cible après {plan.versements_pour_cible} versement{plan.versements_pour_cible > 1 ? 's' : ''}.
          {/if}
        </p>
      {/if}
      {#if plan.plafond}
        <p>
          Au rythme du plan, le plafond de l'enveloppe serait atteint au {plan.plafond.versements}<sup>e</sup> versement, vers le {dateFr(plan.plafond.date)}{#if plan.plafond.dernier_plafonne_cents}, dernier versement plafonné à {euros(plan.plafond.dernier_plafonne_cents)}{/if} (versements bruts : les retraits ne libèrent pas de place).
        </p>
      {/if}
      <p class="petit discret">
        Calcul au cours du jour : les montants réels dépendront du cours d'exécution. Le plan n'enregistre aucune opération
        (saisissez vos achats comme d'habitude), ne propose aucune vente et ne dit rien du moment d'acheter.
      </p>
    </div>
  {/if}
</details>
