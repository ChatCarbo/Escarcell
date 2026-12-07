<script>
  // Saisie guidée de l'exposition d'un ETF conseillé (0.8) : les cases de l'indice sont prêtes, l'utilisateur recopie
  // les pourcentages de la page officielle du fournisseur. €scarcell ne télécharge rien et ne livre aucun pourcentage.
  import { untrack } from 'svelte';
  import { api } from './api.js';
  import { pct, pctVersMicro } from './format.js';
  import { ouvrirLien } from './liens.js';

  let { symbole, nom, onfini = () => {}, onlibre = () => {} } = $props();

  let g = $state(null);
  let erreur = $state('');
  let message = $state('');
  let notes = $state([]);
  let date = $state('');
  let pays = $state([]); // { code, nom, nom_source, texte }
  let secteurs = $state([]);
  let appliquer = $state([]); // symboles des autres ETF du même indice

  const texte = (m) => (m == null ? '' : (m / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: 4 }));

  async function charger() {
    try {
      g = await api.guideExposition(symbole);
      if (!g) return onlibre();
      date = g.date ?? '';
      pays = g.pays.map((c) => ({ ...c, texte: texte(c.part_micro) }));
      secteurs = g.secteurs.map((c) => ({ ...c, texte: texte(c.part_micro) }));
      appliquer = g.autres_etf.map((e) => e.symbole);
      erreur = '';
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }

  $effect(() => {
    symbole;
    untrack(charger);
  });

  const somme = (lignes) => lignes.reduce((s, l) => s + (pctVersMicro(l.texte) ?? 0), 0);
  const totalPays = $derived(somme(pays));
  const totalSecteurs = $derived(somme(secteurs));
  const juste = (t) => g && Math.abs(t - 1e6) <= g.tolerance_micro;

  function lire(lignes, quoi) {
    const res = [];
    for (const l of lignes) {
      if (l.texte.trim() === '') continue;
      const m = pctVersMicro(l.texte);
      if (m === null || m < 0) throw new Error(`${quoi}, ${l.nom} : indiquez un pourcentage.`);
      res.push({ code: l.code, part_micro: m });
    }
    return res;
  }

  async function enregistrer() {
    message = '';
    notes = [];
    try {
      if (!date) throw new Error('Indiquez la date des données (affichée sur la page du fournisseur).');
      const r = await api.enregistrerExposition(symbole, date, lire(pays, 'Pays'), lire(secteurs, 'Secteurs'), appliquer);
      notes = r.notes;
      onfini();
    } catch (e) {
      message = String(e?.message ?? e);
    }
  }
</script>

<div class="ventilation exposition">
  {#if erreur}
    <p class="erreur">{erreur}</p>
  {:else if g}
    <p><strong>{nom}</strong> ({g.mnemonique}) suit le <strong>{g.nom_indice}</strong>. Sa répartition est celle de l'indice, pas celle des titres que le fonds détient.</p>
    {#if g.remarque}<p class="petit">{g.remarque}</p>{/if}
    <p>
      <button class="lien" onclick={(e) => ouvrirLien(e, g.page)}>Ouvrir la page officielle de l'indice ({g.fournisseur})</button>
      <span class="petit discret"> : recopiez ses pourcentages par pays et par secteur. €scarcell ne télécharge rien et n'en fournit aucun.</span>
    </p>
    <label>Date des données <input type="date" bind:value={date} /></label>

    <div class="deux-tables">
      {#each [['Pays', pays, totalPays], ['Secteurs', secteurs, totalSecteurs]] as [titre, lignes, total] (titre)}
        <table>
          <thead><tr><th>{titre}</th><th class="nombre">%</th></tr></thead>
          <tbody>
            {#each lignes as l (l.code)}
              <tr>
                <td>{l.nom}{#if l.nom_source !== l.nom}<span class="petit discret"> · {l.nom_source}</span>{/if}</td>
                <td class="nombre"><input class="pct" inputmode="decimal" bind:value={l.texte} aria-label="{titre}, {l.nom}" /></td>
              </tr>
            {/each}
          </tbody>
          <tfoot>
            <tr><th>Total</th><th class="nombre" class:positif={juste(total)} class:negatif={!juste(total)}>{pct(total, 2)}</th></tr>
          </tfoot>
        </table>
      {/each}
    </div>
    <p class="petit discret">
      Laissez vides les cases absentes de la page. « Autres, non détaillés » est compté « non ventilé ». Le total doit faire 100 %, à
      {pct(g.tolerance_micro, 2)} près pour les arrondis de la source.
    </p>

    {#if g.autres_etf.length}
      <fieldset class="appliquer">
        <legend class="petit">Appliquer aussi aux autres ETF du même indice</legend>
        {#each g.autres_etf as e (e.symbole)}
          <label class="case"><input type="checkbox" value={e.symbole} bind:group={appliquer} /> {e.nom} ({e.mnemonique})</label>
        {/each}
      </fieldset>
    {/if}

    <div class="boutons">
      <button class="principal" onclick={enregistrer}>Enregistrer</button>
      <button class="lien" onclick={onlibre}>Saisie libre à la place</button>
    </div>
    {#if message}<p class="erreur">{message}</p>{/if}
    {#if notes.length}<ul class="petit">{#each notes as n}<li>{n}</li>{/each}</ul>{/if}
  {:else}
    <p class="discret">Chargement…</p>
  {/if}
</div>

<style>
  .deux-tables {
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem;
    align-items: flex-start;
  }
  .deux-tables table {
    width: auto;
  }
  .appliquer {
    border: none;
    padding: 0;
    margin: 0.5rem 0;
  }
</style>
