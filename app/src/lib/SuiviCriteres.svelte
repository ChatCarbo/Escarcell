<script>
  // Critères personnels et liste de surveillance, sur la page Analyse des actions : aide au choix de nouvelles
  // valeurs. outilsTrace : la fiche ouverte depuis ici a les outils de tracé.
  import { api } from './api.js';
  import { tableauPrioritaire } from './tableauPrioritaire.js';
  import { pct, pctVersMicro, versMicro } from './format.js';
  import FicheValeur from './FicheValeur.svelte';

  // Critères personnels et liste de surveillance : €scarcell ne propose aucun critère, il évalue les vôtres.
  let { rafraichir = 0 } = $props();
  let catalogue = $state([]);
  let criteres = $state([]);
  let suivi = $state(null);
  let erreur = $state('');
  let fiche = $state(null);
  let tousRespectes = $state(false);
  let tri = $state('nom'); // 'nom' ou 'respectes'

  const vide = () => ({ nom: '', portee: 'valeur', mesure: '', operateur: 'lt', seuil: '', enveloppe: 'TOUS' });
  let nouveau = $state(vide());

  const OPERATEURS = [['lt', '<'], ['le', '≤'], ['gt', '>'], ['ge', '≥'], ['eq', '='], ['ne', '≠']];
  const OPERATEURS_TEXTE = [['eq', 'est'], ['ne', "n'est pas"]];
  const ENVELOPPES = [['TOUS', 'PEA + PEA-PME'], ['PEA', 'PEA'], ['PEA_PME', 'PEA-PME']];

  const mesure = (cle) => catalogue.find((m) => m.cle === cle);
  const nature = $derived(mesure(nouveau.mesure)?.nature);
  const textuelle = $derived(nature === 'texte' || nature === 'booleen');

  async function charger() {
    try {
      [catalogue, criteres, suivi] = await Promise.all([api.catalogueMesures(), api.criteres(), api.tableauSuivi()]);
    } catch (e) {
      erreur = String(e);
    }
  }
  // Rechargé à l'ouverture de la page et à chaque valeur ajoutée à la liste (`rafraichir` change).
  $effect(() => {
    rafraichir;
    charger();
  });

  // Seuil saisi → valeur stockée (millionièmes, oui/non ou texte).
  function seuilStocke(n, texte) {
    switch (n) {
      case 'pourcentage': return pctVersMicro(texte);
      case 'nombre':
      case 'montant': return versMicro(texte);
      case 'entier': { const v = versMicro(texte); return v === null ? null : Math.round(v / 1e6) * 1e6; }
      default: return texte.trim() || null;
    }
  }

  // Valeur stockée → texte lisible.
  function lisible(n, v) {
    if (v === null || v === undefined) return '—';
    const x = Number(v);
    switch (n) {
      case 'pourcentage': return pct(x, 1);
      case 'nombre': return (x / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
      case 'montant': return `${(x / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 4 })} €`;
      case 'entier': return (x / 1e6).toLocaleString('fr-FR');
      default: return String(v);
    }
  }

  function description(c) {
    const m = mesure(c.mesure);
    if (!m) return `${c.mesure} (mesure inconnue : non évaluable)`;
    const op = (m.nature === 'texte' || m.nature === 'booleen' ? OPERATEURS_TEXTE : OPERATEURS).find(([k]) => k === c.operateur)?.[1] ?? c.operateur;
    const env = c.portee === 'portefeuille' ? ` — ${ENVELOPPES.find(([k]) => k === c.enveloppe)?.[1]}` : '';
    return `${m.libelle} ${op} ${lisible(m.nature, c.seuil)}${env}`;
  }

  async function ajouter() {
    erreur = '';
    const seuil = seuilStocke(nature, String(nouveau.seuil));
    if (seuil === null) return (erreur = 'Indiquez un seuil.');
    try {
      criteres = await api.ajouterCritere({ ...nouveau, seuil: String(seuil), id: 0, actif: true });
      nouveau = vide();
      suivi = await api.tableauSuivi();
    } catch (e) {
      erreur = String(e);
    }
  }

  async function action(f) {
    erreur = '';
    try {
      criteres = await f();
      suivi = await api.tableauSuivi();
    } catch (e) {
      erreur = String(e);
    }
  }

  async function retirer(isin) {
    try {
      await api.retirerSurveillance(isin);
      suivi = await api.tableauSuivi();
    } catch (e) {
      erreur = String(e);
    }
  }

  const SYMBOLE = { respecte: '✓', non_respecte: '✗', non_evaluable: '—' };
  const LIBELLE = { respecte: 'Critère respecté', non_respecte: 'Critère non respecté', non_evaluable: 'Non évaluable (donnée manquante)' };
  const nombreRespectes = (l) => l.etats.filter((e) => e === 'respecte').length;

  const lignes = $derived.by(() => {
    if (!suivi) return [];
    let l = suivi.lignes;
    if (tousRespectes) l = l.filter((x) => x.etats.length && x.etats.every((e) => e === 'respecte'));
    if (tri === 'respectes') l = [...l].sort((a, b) => nombreRespectes(b) - nombreRespectes(a));
    return l;
  });

  // Le changement de portée vide la mesure choisie.
  function changerPortee(p) {
    nouveau.portee = p;
    nouveau.mesure = '';
  }
  function changerMesure(cle) {
    nouveau.mesure = cle;
    const n = mesure(cle)?.nature;
    if (n === 'texte' || n === 'booleen') nouveau.operateur = 'eq';
    nouveau.seuil = n === 'booleen' ? 'oui' : '';
  }
</script>

<section class="carte section-suivi">
<h3>Mes critères et ma liste de surveillance</h3>

{#if erreur}<p class="message alerte">{erreur}</p>{/if}

<div class="bloc-suivi">
  <h4>Mes critères</h4>
  {#if criteres.length === 0}
    <p class="discret">
      Aucun critère. €scarcell n'en propose aucun : créez les vôtres si vous le souhaitez. Chaque critère est évalué
      « respecté », « non respecté » ou « non évaluable » (donnée manquante) ; une donnée manquante ne compte jamais comme
      un critère respecté.
    </p>
  {:else}
    <ul class="liste-criteres">
      {#each criteres as c (c.id)}
        <li class:inactif={!c.actif}>
          <label class="case"><input type="checkbox" checked={c.actif} onchange={(e) => action(() => api.activerCritere(c.id, e.currentTarget.checked))} /> <b>{c.nom}</b></label>
          <span class="discret">{description(c)}</span>
          <button class="lien" onclick={() => action(() => api.supprimerCritere(c.id))}>Supprimer</button>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="champs nouveau-critere">
    <label>Nom<input bind:value={nouveau.nom} placeholder="Ex. : mon plafond de PER" /></label>
    <label>Porte sur
      <select value={nouveau.portee} onchange={(e) => changerPortee(e.currentTarget.value)}>
        <option value="valeur">chaque valeur</option>
        <option value="portefeuille">le portefeuille</option>
      </select>
    </label>
    <label>Mesure
      <select value={nouveau.mesure} onchange={(e) => changerMesure(e.currentTarget.value)}>
        <option value="" disabled>Choisir…</option>
        {#each catalogue.filter((m) => m.portee === nouveau.portee) as m (m.cle)}<option value={m.cle}>{m.libelle}</option>{/each}
      </select>
    </label>
    {#if nouveau.mesure}
      <label>Condition
        <select bind:value={nouveau.operateur}>
          {#each textuelle ? OPERATEURS_TEXTE : OPERATEURS as [k, l] (k)}<option value={k}>{l}</option>{/each}
        </select>
      </label>
      <label>Seuil{nature === 'pourcentage' ? ' (%)' : nature === 'montant' ? ' (€)' : ''}
        {#if nature === 'booleen'}
          <select bind:value={nouveau.seuil}><option value="oui">oui</option><option value="non">non</option></select>
        {:else}
          <input bind:value={nouveau.seuil} inputmode={nature === 'texte' ? 'text' : 'decimal'} />
        {/if}
      </label>
      {#if nouveau.portee === 'portefeuille'}
        <label>Portefeuille
          <select bind:value={nouveau.enveloppe}>{#each ENVELOPPES as [k, l] (k)}<option value={k}>{l}</option>{/each}</select>
        </label>
      {/if}
    {/if}
  </div>
  <div class="actions"><button class="principal" onclick={ajouter} disabled={!nouveau.nom.trim() || !nouveau.mesure}>Ajouter le critère</button></div>
</div>

{#if suivi}
  <div class="bloc-suivi">
    <h4>Tableau de suivi</h4>
    {#if suivi.lignes.length === 0}
      <p class="discret">
        Aucune valeur suivie : ajoutez-en avec le bouton « Suivre » des résultats de recherche.
      </p>
    {:else}
      <div class="actions">
        <label class="case"><input type="checkbox" bind:checked={tousRespectes} /> Tous les critères respectés</label>
        <label>Trier par
          <select bind:value={tri}><option value="nom">nom</option><option value="respectes">critères respectés</option></select>
        </label>
      </div>
      <div class="defilement">
        <table use:tableauPrioritaire>
          <thead>
            <tr>
              <th>Valeur</th>
              <th data-priorite="3"></th>
              {#each suivi.criteres_valeur as c (c.id)}<th class="centre" data-priorite="2" title={description(c)}>{c.nom}</th>{/each}
              <th data-priorite="2"></th>
            </tr>
          </thead>
          <tbody>
            {#each lignes as l (l.isin)}
              <tr>
                <td><button class="lien" onclick={() => (fiche = l.isin)}>{l.nom}</button> <span class="petit discret">{l.mnemonique ?? ''}</span></td>
                <td>
                  {#each l.detenue as env (env)}<span class="badge">{env === 'PEA_PME' ? 'PEA-PME' : 'PEA'}</span>{/each}
                  {#if l.suivie}<span class="badge">suivie</span>{/if}
                </td>
                {#each suivi.criteres_valeur as c, i (c.id)}
                  <td class="centre etat-critere" title={`${LIBELLE[l.etats[i]]} — valeur : ${lisible(mesure(c.mesure)?.nature, l.mesures[i])}`}>{SYMBOLE[l.etats[i]]}</td>
                {/each}
                <td>{#if l.suivie}<button class="lien" onclick={() => retirer(l.isin)}>Ne plus suivre</button>{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <p class="petit discret">
        ✓ critère respecté · ✗ non respecté · — non évaluable (donnée manquante). Évaluation sur les derniers cours
        enregistrés et les données fondamentales déjà récupérées : ouvrez la fiche d'une valeur pour les mettre à jour.
      </p>
    {/if}
  </div>

  {#if suivi.portefeuille.length}
    <details class="bloc-suivi">
      <summary><b>Critères sur mon portefeuille</b> <span class="petit discret">évalués sur vos lignes ; la simulation « Si j'achète… » montre leur état avant et après un achat</span></summary>
      {#each suivi.portefeuille as p (p.critere.id)}
        <div class="critere-portefeuille">
          <p><span class="etat-critere">{SYMBOLE[p.ensemble]}</span> <b>{p.critere.nom}</b> <span class="discret">— {description(p.critere)}</span></p>
          {#if p.details.length}
            <ul class="petit">
              {#each p.details as d (d.nom)}
                <li>{SYMBOLE[d.etat]} {d.nom} : {lisible(mesure(p.critere.mesure)?.nature, d.valeur_micro)}</li>
              {/each}
            </ul>
          {:else}
            <p class="petit discret">Portefeuille vide : non évaluable.</p>
          {/if}
        </div>
      {/each}
    </details>
  {/if}
{/if}

</section>

{#if fiche}
  {#key fiche}<FicheValeur isin={fiche} outilsTrace fermer={async () => { fiche = null; suivi = await api.tableauSuivi(); }} />{/key}
{/if}
