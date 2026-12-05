<script>
  // Évolution du patrimoine : une valeur par fin de mois. Livrets reconstitués à partir des opérations ; PEA et
  // PEA-PME d'après les relevés de valeur (enregistrés à l'actualisation des cours, ou saisis).
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import { euros, pct, versCents, aujourdHui } from './format.js';
  import { exporterCsv, eurosCsv } from './export.js';
  import { affichage } from './affichage.svelte.js';
  import { aller } from './navigation.svelte.js';

  // reduite : courbe seule, sur le tableau de bord ; le détail et les valeurs passées sont sur la page Évolution (0.6.5).
  // periode : partagée avec le graphique des repères de la page Évolution (0.7.5).
  let { reduite = false, periode = $bindable('3a') } = $props();

  let e = $state(null);
  let erreur = $state(null);
  let constants = $state(false); // courbe du total en euros constants (0.7.5)
  let survol = $state(null); // indice du point survolé
  let saisie = $state(null); // { date, enveloppe, valeur }
  let message = $state('');

  const PERIODES = [['1a', '1 an'], ['3a', '3 ans'], ['5a', '5 ans'], ['tout', 'Tout']];
  const NOMS = { PEA: 'PEA', PEA_PME: 'PEA-PME' };
  const L = 1000, H = 300, G = 72, D = 16, HAUT = 12, BAS = 28;

  async function charger(fn = () => api.evolutionPatrimoine(periode)) {
    try {
      e = await fn();
      erreur = null;
    } catch (x) {
      erreur = String(x);
    }
  }
  onMount(() => charger());

  function changerPeriode(p) {
    periode = p;
    survol = null;
    charger();
  }

  const dateFr = (iso) => iso.split('-').reverse().join('/');
  const moisLong = (am) => new Date(`${am}-01T00:00:00`).toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' });
  const moisCourt = (iso) => {
    const [a, m] = iso.split('-');
    return `${['janv.', 'févr.', 'mars', 'avr.', 'mai', 'juin', 'juil.', 'août', 'sept.', 'oct.', 'nov.', 'déc.'][+m - 1]} ${a.slice(2)}`;
  };

  // Échelle : de 0 au maximum des valeurs connues (total compris).
  const echelle = $derived.by(() => {
    if (!e || !e.dates.length) return null;
    const toutes = [...e.total, ...e.series.flatMap((s) => s.valeurs), ...(constants ? e.total_constant : [])].filter((v) => v !== null);
    const max = Math.max(1, ...toutes);
    const pas = Math.pow(10, Math.floor(Math.log10(max / 100 / 4)));
    const unite = [1, 2, 5, 10].map((k) => k * pas * 100).find((u) => max / u <= 5) ?? max / 4;
    const haut = Math.ceil(max / unite) * unite;
    const n = e.dates.length;
    const x = (i) => G + (n === 1 ? (L - G - D) / 2 : (i * (L - G - D)) / (n - 1));
    const y = (v) => HAUT + (1 - v / haut) * (H - HAUT - BAS);
    const graduations = [];
    for (let v = 0; v <= haut + 1; v += unite) graduations.push(v);
    return { x, y, graduations, n };
  });

  // Tracé d'une série : segments entre points connus consécutifs (aucun point inventé).
  function chemin(valeurs) {
    let d = '';
    let ouvert = false;
    valeurs.forEach((v, i) => {
      if (v === null) {
        ouvert = false;
        return;
      }
      d += `${ouvert ? 'L' : 'M'}${echelle.x(i).toFixed(1)},${echelle.y(v).toFixed(1)}`;
      ouvert = true;
    });
    return d;
  }

  const etiquettes = $derived.by(() => {
    if (!e || !echelle) return [];
    // Graduations régulières comptées depuis le dernier mois : il est toujours affiché, sans chevaucher son voisin.
    const n = e.dates.length;
    const pas = Math.max(1, Math.ceil(n / 8));
    return e.dates.map((d, i) => ({ i, d })).filter(({ i }) => (n - 1 - i) % pas === 0);
  });

  function survoler(ev) {
    if (!echelle) return;
    const r = ev.currentTarget.getBoundingClientRect();
    const px = ((ev.clientX - r.left) / r.width) * L;
    let meilleur = 0;
    for (let i = 0; i < echelle.n; i++) if (Math.abs(echelle.x(i) - px) < Math.abs(echelle.x(meilleur) - px)) meilleur = i;
    survol = meilleur;
  }

  async function enregistrer() {
    const v = versCents(saisie.valeur);
    if (v === null || v < 0) return (message = 'Indiquez la valeur en euros.');
    if (!saisie.date) return (message = 'Indiquez la date.');
    message = '';
    await charger(() => api.ajouterValorisation(saisie.date, saisie.enveloppe, v, periode));
    if (!erreur) saisie = null;
  }

  async function exporter() {
    const entetes = ['Date', ...e.series.map((s) => s.libelle), 'Total'];
    const lignes = e.dates.map((d, i) => [d, ...e.series.map((s) => (s.valeurs[i] === null ? '' : eurosCsv(s.valeurs[i]))), e.total[i] === null ? '' : eurosCsv(e.total[i])]);
    try {
      const c = await exporterCsv('escarcell-evolution', entetes, lignes);
      if (c) message = `Export enregistré : ${c}`;
    } catch (x) {
      erreur = String(x);
    }
  }
</script>

<section class="carte evolution">
  <div class="entete-carte">
    <h3>Évolution du patrimoine</h3>
    <div class="segments">
      {#each PERIODES as [p, nom] (p)}<button class:actif={periode === p} onclick={() => changerPeriode(p)}>{nom}</button>{/each}
    </div>
  </div>
  {#if erreur}<p class="erreur">{erreur}</p>{/if}

  {#if e && !e.dates.length}
    <p class="vide">Rien à montrer encore : la courbe commence avec la première opération d'un livret ou la première valeur du PEA (enregistrée à chaque actualisation des cours, ou {reduite ? 'saisie sur la page Évolution du patrimoine' : 'saisie ci-dessous'}).</p>
  {:else if e && echelle}
    {#if e.variation}
      {@const diff = e.variation.fin_cents - e.variation.debut_cents}
      <p>
        Depuis le {dateFr(e.variation.depuis)} : <b class={diff >= 0 ? 'positif' : 'negatif'}>{diff >= 0 ? '+' : ''}{euros(diff)}</b>
        ({euros(e.variation.debut_cents)} → {euros(e.variation.fin_cents)}), versements compris.
      </p>
    {/if}
    <svg viewBox="0 0 {L} {H}" class="courbe-evolution" role="img" aria-label="Évolution du patrimoine par fin de mois"
      onmousemove={survoler} onmouseleave={() => (survol = null)}>
      {#each echelle.graduations as v}
        <line x1={G} x2={L - D} y1={echelle.y(v)} y2={echelle.y(v)} class="grille" />
        <text x={G - 6} y={echelle.y(v) + 4} text-anchor="end" class="axe">{affichage.masquer ? '' : `${Math.round(v / 100).toLocaleString('fr-FR')} €`}</text>
      {/each}
      {#each etiquettes as { i, d } (i)}
        <text x={echelle.x(i)} y={H - 8} text-anchor={i === e.dates.length - 1 && e.dates.length > 1 ? 'end' : i === 0 ? 'start' : 'middle'} class="axe">{moisCourt(d)}</text>
      {/each}
      {#each e.series as s (s.cle)}
        <path d={chemin(s.valeurs)} fill="none" stroke={s.couleur} stroke-width="2" />
      {/each}
      <path d={chemin(e.total)} fill="none" stroke="var(--texte)" stroke-width="2.5" stroke-dasharray={e.series.length > 1 ? '' : '4 3'} />
      {#if constants && e.inflation}
        <path d={chemin(e.total_constant)} fill="none" stroke="var(--discret)" stroke-width="2" stroke-dasharray="6 4" />
      {/if}
      {#if survol !== null}
        <line x1={echelle.x(survol)} x2={echelle.x(survol)} y1={HAUT} y2={H - BAS} class="curseur" />
      {/if}
    </svg>
    <div class="legende">
      {#each e.series as s (s.cle)}
        <span><i style:background={s.couleur}></i>{s.libelle}{survol !== null ? ` : ${s.valeurs[survol] === null ? 'inconnu' : euros(s.valeurs[survol])}` : ''}</span>
      {/each}
      {#if e.series.length > 1}
        <span><i style:background="var(--texte)"></i><b>Total</b>{survol !== null ? ` : ${e.total[survol] === null ? 'incomplet' : euros(e.total[survol])}` : ''}</span>
      {/if}
      {#if constants && e.inflation}
        <span><i class="tirets"></i>Total en euros de {moisLong(e.inflation.reference)}{survol !== null ? ` : ${e.total_constant[survol] === null ? 'indice non publié' : euros(e.total_constant[survol])}` : ''}</span>
      {/if}
      {#if survol !== null}<span class="discret">{dateFr(e.dates[survol])}</span>{/if}
    </div>
    {#if !reduite}
      <div class="inflation">
        {#if e.inflation}
          <label class="case"><input type="checkbox" bind:checked={constants} /> Montrer le total en euros constants</label>
          <p class="petit">
            Les prix à la consommation ont augmenté de <b>{pct(e.inflation.hausse_micro, 1)}</b> entre {moisLong(e.inflation.debut)} et {moisLong(e.inflation.reference)}
            (Insee, indice des prix à la consommation, ensemble des ménages).
            {#if constants}En euros constants, chaque point est ramené aux prix de {moisLong(e.inflation.reference)} : valeur × indice de {moisLong(e.inflation.reference)} / indice du mois du point. Un mois dont l'indice n'est pas encore publié reste vide.{/if}
          </p>
        {:else}
          <p class="petit discret">Pour voir le patrimoine en euros constants, téléchargez l'indice des prix de l'Insee dans « Repères » ci-dessous.</p>
        {/if}
      </div>
    {/if}
    {#if reduite}
      <p class="petit"><button class="lien" onclick={() => aller('evolution')}>Détail, valeurs passées et export</button></p>
    {:else}
    <p class="petit discret">
      Une valeur par fin de mois. Livrets : soldes reconstitués à partir de vos opérations (intérêts crédités au 31 décembre).
      PEA et PEA-PME : dernière valeur du mois, enregistrée à chaque actualisation des cours ou saisie ; sans valeur dans le mois,
      le point est laissé vide (jamais inventé), et le total n'est pas tracé.
    </p>
    {/if}
  {/if}

  {#if e && !reduite}
    <details class="valeurs-passees">
      <summary>Valeurs du PEA et du PEA-PME ({e.valorisations.length})</summary>
      <p class="petit discret">Pour remonter dans le temps, saisissez des valeurs passées, par exemple la valeur au 31 décembre de chaque année indiquée sur le relevé annuel de votre courtier. Une valeur saisie n'est jamais remplacée par une valeur automatique.</p>
      {#if saisie}
        <div class="ligne-formulaire">
          <label>Date<input type="date" bind:value={saisie.date} max={aujourdHui()} /></label>
          <label>Enveloppe
            <select bind:value={saisie.enveloppe}><option value="PEA">PEA</option><option value="PEA_PME">PEA-PME</option></select>
          </label>
          <label>Valeur (€)<input bind:value={saisie.valeur} inputmode="decimal" placeholder="15 000" /></label>
          <button class="principal" onclick={enregistrer}>Enregistrer</button>
          <button onclick={() => (saisie = null)}>Annuler</button>
        </div>
      {:else}
        <button onclick={() => (saisie = { date: '', enveloppe: 'PEA', valeur: '' })}>Ajouter une valeur passée</button>
        {#if e.dates.length}<button onclick={exporter}>Exporter en CSV</button>{/if}
      {/if}
      {#if message}<p class="petit">{message}</p>{/if}
      {#if e.valorisations.length}
        <table>
          <thead><tr><th>Date</th><th>Enveloppe</th><th class="nombre">Valeur</th><th>Origine</th><th></th></tr></thead>
          <tbody>
            {#each e.valorisations as v (`${v.date}-${v.enveloppe}`)}
              <tr>
                <td>{dateFr(v.date)}</td>
                <td>{NOMS[v.enveloppe] ?? v.enveloppe}</td>
                <td class="nombre">{euros(v.valeur_cents)}</td>
                <td>{v.origine === 'saisie' ? 'saisie' : 'actualisation des cours'}</td>
                <td><button class="lien petit" onclick={() => charger(() => api.supprimerValorisation(v.date, v.enveloppe, periode))}>Supprimer</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </details>
  {/if}
</section>
