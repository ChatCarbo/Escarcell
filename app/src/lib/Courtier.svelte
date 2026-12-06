<script>
  // « Mon courtier » : formule de frais de courtage d'un plan (PEA, PEA-PME), depuis la 0.8. Elle sert au
  // rééquilibrage (et servira au plan de versements). Des faits : la grille publiée, sa source et sa date.
  import { untrack } from 'svelte';
  import { api } from './api.js';
  import { euros, versCents, pctVersMicro } from './format.js';

  let { enveloppe = 'PEA', onchange = () => {} } = $props();

  const PERSO = 'personnalisee';
  let c = $state(null);
  let erreur = $state(null);
  let message = $state(null);
  let choix = $state('');
  let lignes = $state([]); // grille personnalisée en saisie : { cle, jusqua, fixe, taux, minimum, plafond }
  let ordreMin = $state('');
  let compteur = 0;

  const texteEuros = (cents) => (cents == null ? '' : (cents / 100).toLocaleString('fr-FR', { maximumFractionDigits: 2, useGrouping: false }));
  const textePct = (micro) => (micro / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: 4 });
  const formuleChoisie = $derived(c?.formules.find((f) => f.code === choix) ?? null);
  const libellePlan = $derived(enveloppe === 'PEA_PME' ? 'PEA-PME' : 'PEA');

  function preparer(d) {
    c = d;
    choix = d.formule;
    ordreMin = d.formule === PERSO && d.ordre_minimum_cents ? texteEuros(d.ordre_minimum_cents) : '';
    lignes = (d.formule === PERSO ? d.tranches : [{ jusqu_a_cents: null, fixe_cents: 0, taux_micro: 0, minimum_cents: 0, plafond_cents: null }]).map(
      (t) => ({
        cle: ++compteur,
        jusqua: texteEuros(t.jusqu_a_cents),
        fixe: texteEuros(t.fixe_cents),
        taux: textePct(t.taux_micro),
        minimum: texteEuros(t.minimum_cents),
        plafond: texteEuros(t.plafond_cents),
      }),
    );
  }

  async function charger() {
    try {
      preparer(await api.courtage(enveloppe));
      erreur = null;
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }

  $effect(() => {
    enveloppe;
    untrack(charger);
  });

  function ajouterTranche() {
    // La nouvelle tranche s'insère avant la dernière (celle sans limite).
    const nouvelle = { cle: ++compteur, jusqua: '', fixe: '0', taux: '0', minimum: '0', plafond: '' };
    lignes = [...lignes.slice(0, -1), nouvelle, ...lignes.slice(-1)];
  }

  function retirerTranche(cle) {
    if (lignes.length > 1) lignes = lignes.filter((l) => l.cle !== cle);
  }

  function lireGrille() {
    return lignes.map((l, i) => {
      const derniere = i === lignes.length - 1;
      const n = i + 1;
      const montant = (texte, quoi, vide) => {
        if (texte.trim() === '') return vide;
        const v = versCents(texte);
        if (v === null) throw new Error(`Tranche ${n}, ${quoi} : indiquez un montant en euros.`);
        return v;
      };
      const taux = l.taux.trim() === '' ? 0 : pctVersMicro(l.taux);
      if (taux === null) throw new Error(`Tranche ${n}, pourcentage : indiquez un nombre.`);
      return {
        jusqu_a_cents: derniere ? null : montant(l.jusqua, "« jusqu'à »", null),
        fixe_cents: montant(l.fixe, 'frais fixes', 0),
        taux_micro: taux,
        minimum_cents: montant(l.minimum, 'minimum', 0),
        plafond_cents: montant(l.plafond, 'plafond', null),
      };
    });
  }

  async function enregistrer() {
    message = null;
    try {
      let d;
      if (choix === PERSO) {
        const min = ordreMin.trim() === '' ? 0 : versCents(ordreMin);
        if (min === null) throw new Error("Montant minimal d'un ordre : indiquez un montant en euros.");
        d = await api.definirCourtage(enveloppe, PERSO, lireGrille(), min);
      } else {
        d = await api.definirCourtage(enveloppe, choix);
      }
      preparer(d);
      message = 'Formule enregistrée.';
      onchange();
    } catch (e) {
      message = String(e?.message ?? e);
    }
  }
</script>

<div class="courtier">
  <h3>Mon courtier ({libellePlan})</h3>
  {#if erreur}
    <p class="erreur">{erreur}</p>
  {:else if c}
    <label class="choix-formule">
      Formule de frais
      <select bind:value={choix}>
        {#each c.formules as f (f.code)}<option value={f.code}>{f.nom}</option>{/each}
        <option value={PERSO}>Personnalisée (ma grille)</option>
      </select>
    </label>

    {#if formuleChoisie}
      <p class="petit">{formuleChoisie.remarques}</p>
      <p class="petit discret">
        Source : {formuleChoisie.source}, consultée le {formuleChoisie.date.split('-').reverse().join('/')}. Vérifiez la grille de votre courtier :
        les tarifs changent, et les offres promotionnelles (ordres offerts, ETF sans frais) ne sont pas simulées.
      </p>
    {:else}
      {#if c.reprise && choix === c.formule}
        <p class="petit discret">Grille reprise de vos anciens réglages du rééquilibrage (minimum et pourcentage par ordre).</p>
      {/if}
      <div class="defilement"><table class="table-grille">
        <thead>
          <tr><th>Ordre jusqu'à (€)</th><th>Fixe (€)</th><th>%</th><th>Minimum (€)</th><th>Plafond (€)</th><th></th></tr>
        </thead>
        <tbody>
          {#each lignes as l, i (l.cle)}
            <tr>
              <td>
                {#if i === lignes.length - 1}<span class="discret">sans limite</span>{:else}<input bind:value={l.jusqua} inputmode="decimal" aria-label="Ordre jusqu'à, tranche {i + 1}" />{/if}
              </td>
              <td><input bind:value={l.fixe} inputmode="decimal" aria-label="Frais fixes, tranche {i + 1}" /></td>
              <td><input bind:value={l.taux} inputmode="decimal" aria-label="Pourcentage, tranche {i + 1}" /></td>
              <td><input bind:value={l.minimum} inputmode="decimal" aria-label="Minimum, tranche {i + 1}" /></td>
              <td><input bind:value={l.plafond} inputmode="decimal" placeholder="aucun" aria-label="Plafond, tranche {i + 1}" /></td>
              <td>{#if lignes.length > 1}<button class="lien petit" title="Retirer cette tranche" onclick={() => retirerTranche(l.cle)}>✕</button>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table></div>
      <div class="ligne-part">
        <button onclick={ajouterTranche} disabled={lignes.length >= 10}>Ajouter une tranche</button>
        <label class="min-ordre">Montant minimal d'un ordre (€) <input bind:value={ordreMin} inputmode="decimal" placeholder="aucun" /></label>
      </div>
      <p class="petit discret">Dans une tranche : frais = fixe + pourcentage du montant, au moins le minimum, au plus le plafond.</p>
    {/if}

    <div class="boutons">
      <button class="principal" onclick={enregistrer}>Enregistrer la formule</button>
    </div>
    {#if message}<p class="petit">{message}</p>{/if}

    {#if choix === c.formule}
      <table class="table-exemples">
        <caption class="petit">Frais estimés avec « {c.nom} »</caption>
        <thead><tr><th>Ordre</th><th>Frais</th></tr></thead>
        <tbody>
          {#each c.exemples as x (x.montant_cents)}
            <tr>
              <td class="nombre">{euros(x.montant_cents)}</td>
              <td class="nombre">{euros(x.frais_cents)}{#if x.gratuit_possible}<span class="petit discret gratuit">0 € si c'est le 1er ordre du mois</span>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if c.ordre_minimum_cents}<p class="petit discret">Pas d'ordre sous {euros(c.ordre_minimum_cents)}.</p>{/if}
    {:else}
      <p class="petit discret">Enregistrez la formule pour voir des exemples de frais.</p>
    {/if}
    <p class="petit discret">{c.plafond_legal}. Il s'applique à toutes les formules.</p>
  {/if}
</div>

<style>
  .courtier {
    border-top: 1px solid var(--bord);
    margin-top: 1rem;
    padding-top: 0.5rem;
  }
  .choix-formule select {
    margin-left: 0.5rem;
    max-width: 100%;
  }
  .defilement {
    overflow-x: auto;
  }
  .table-grille input {
    width: 5.5rem;
  }
  .min-ordre input {
    width: 7rem;
  }
  .gratuit {
    display: block;
  }
  .table-exemples {
    margin-top: 0.5rem;
    width: auto;
    min-width: 18rem;
  }
  .table-exemples caption {
    text-align: left;
  }
</style>
