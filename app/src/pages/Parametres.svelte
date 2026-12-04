<script>
  import { demo, entrerDemo, quitterDemo } from '../lib/demo.svelte.js';
  import { onMount } from 'svelte';
  import { api } from '../lib/api.js';
  import { pct, pctVersMicro } from '../lib/format.js';
  import { THEMES, theme, choisirTheme } from '../lib/theme.svelte.js';

  let message = $state(null); // { classe, texte }
  let retenues = $state([]);
  let reglages = $state(null); // synthèse « Mon épargne »
  let seuils = $state(null); // { etf, actions, secteurs, poids } en texte
  let editionRetenue = $state(null); // { pays, valeur }

  const texte = (micro) => (micro / 1e4).toLocaleString('fr-FR');
  function seuilsDepuis(r) {
    seuils = { etf: texte(r.seuil_part_etf_large_micro), actions: String(r.seuil_actions_min), secteurs: String(r.seuil_secteurs_min), poids: texte(r.seuil_poids_max_micro) };
  }

  async function enregistrerSeuils(defaut = false) {
    // Protection : la section n'est affichée qu'après le chargement, mais on ne suppose rien.
    if (!reglages || !seuils) {
      return (message = { classe: 'attention', texte: 'Paramètres en cours de chargement, réessayez dans un instant.' });
    }
    const valeurs = defaut
      ? { seuil_part_etf_large_micro: 500000, seuil_actions_min: 10, seuil_secteurs_min: 5, seuil_poids_max_micro: 200000 }
      : {
          seuil_part_etf_large_micro: pctVersMicro(seuils.etf),
          seuil_actions_min: Number(seuils.actions),
          seuil_secteurs_min: Number(seuils.secteurs),
          seuil_poids_max_micro: pctVersMicro(seuils.poids),
        };
    if (Object.values(valeurs).some((v) => v === null || !Number.isFinite(v))) {
      return (message = { classe: 'alerte', texte: 'Seuils : indiquez des nombres.' });
    }
    try {
      reglages = await api.definirReglagesSynthese({ ...reglages, ...valeurs });
      seuilsDepuis(reglages);
      message = { classe: 'ok', texte: 'Seuils de diversification enregistrés.' };
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }

  onMount(async () => {
    try {
      retenues = await api.retenues();
      reglages = await api.reglagesSynthese();
      seuilsDepuis(reglages);
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  });

  async function changerTheme(c) {
    try {
      await choisirTheme(c);
    } catch (e) {
      message = { classe: 'alerte', texte: `Thème appliqué, mais non enregistré : ${e}` };
    }
  }

  async function enregistrerRetenue() {
    const t = pctVersMicro(editionRetenue.valeur);
    if (t === null) return (message = { classe: 'alerte', texte: 'Taux invalide.' });
    try {
      retenues = await api.definirRetenue(editionRetenue.pays, t);
      editionRetenue = null;
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }

  async function retenueParDefaut(pays) {
    try {
      retenues = await api.definirRetenue(pays, null);
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }

</script>

<header class="entete"><h1>Paramètres</h1></header>
{#if message}<p class="message {message.classe}">{message.texte}</p>{/if}

<section class="carte">
  <h3>Mode démo</h3>
  <p>Découvrez €scarcell avec des données fictives : livrets, PEA, PEA-PME, cours et sociétés inventés. Votre base réelle
    n'est pas ouverte pendant la démo ; la démo est recréée à chaque entrée, et vos modifications y sont perdues en la quittant.</p>
  {#if demo.actif}
    <div class="actions"><button onclick={quitterDemo} disabled={demo.enCours}>Quitter la démo</button>
      <button onclick={entrerDemo} disabled={demo.enCours}>Recommencer la démo</button></div>
  {:else}
    <button onclick={entrerDemo} disabled={demo.enCours}>{demo.enCours ? 'Préparation…' : 'Découvrir avec des données fictives'}</button>
  {/if}
</section>

<section class="carte">
  <h3>Thème</h3>
  <div class="segments" role="group" aria-label="Thème">
    {#each THEMES as t (t.id)}
      <button class:actif={theme.choix === t.id} aria-pressed={theme.choix === t.id} onclick={() => changerTheme(t.id)}>{t.libelle}</button>
    {/each}
  </div>
  <p class="discret petit">« Système » suit le réglage clair ou sombre de votre système, et change avec lui.</p>
</section>

{#if seuils}
  <section class="carte">
    <h3>Mon épargne : règle de diversification</h3>
    <p class="discret petit">
      Le tableau de bord indique « Diversifié » si au moins une condition est remplie : une part minimale de la valeur du PEA
      en ETF larges, ou un nombre minimal d'actions réparties sur un nombre minimal de secteurs, sans ligne au-dessus d'un
      poids maximal. Sinon « Concentré », avec les chiffres. L'objectif d'épargne de précaution et le total versé sur le PEA
      se règlent directement sur le tableau de bord.
    </p>
    <div class="champs">
      <label>Part en ETF larges (%)<input inputmode="decimal" bind:value={seuils.etf} /></label>
      <label>Actions, au moins<input inputmode="numeric" bind:value={seuils.actions} /></label>
      <label>Secteurs, au moins<input inputmode="numeric" bind:value={seuils.secteurs} /></label>
      <label>Poids d'une ligne, au plus (%)<input inputmode="decimal" bind:value={seuils.poids} /></label>
    </div>
    <div class="actions">
      <button onclick={() => enregistrerSeuils()}>Enregistrer</button>
      <button class="discret" onclick={() => enregistrerSeuils(true)}>Valeurs par défaut (50 %, 10, 5, 20 %)</button>
    </div>
  </section>
{/if}

<section class="carte">
  <h3>Retenues à la source sur les dividendes</h3>
  <p>
    Taux prélevés par le pays de la société avant le versement. Dans un PEA, cette retenue est perdue. Les retenues proposées sont indicatives :
    vérifiez-les sur vos relevés.
  </p>
  <table>
    <thead><tr><th>Pays</th><th class="nombre">Retenue</th><th class="nombre">Par défaut</th><th></th></tr></thead>
    <tbody>
      {#each retenues as r (r.pays)}
        <tr>
          <td>{r.nom}</td>
          <td class="nombre">
            {#if editionRetenue?.pays === r.pays}
              <input class="court" bind:value={editionRetenue.valeur} inputmode="decimal" /> %
            {:else}
              {pct(r.taux_micro, 3)}
            {/if}
          </td>
          <td class="nombre discret">{pct(r.defaut_micro, 3)}</td>
          <td class="actions">
            {#if editionRetenue?.pays === r.pays}
              <button class="discret" onclick={enregistrerRetenue}>Enregistrer</button>
              <button class="discret" onclick={() => (editionRetenue = null)}>Annuler</button>
            {:else}
              <button class="discret" onclick={() => (editionRetenue = { pays: r.pays, valeur: (r.taux_micro / 1e4).toLocaleString('fr-FR') })}>Modifier</button>
              {#if r.taux_micro !== r.defaut_micro}<button class="discret" onclick={() => retenueParDefaut(r.pays)}>Rétablir</button>{/if}
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
