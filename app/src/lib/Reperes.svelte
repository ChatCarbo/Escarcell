<script>
  // Repères de marché et inflation (0.7.5) : en base 100, sur leur propre graphique. Jamais superposés au
  // patrimoine : sa courbe contient les versements, la comparaison serait fausse.
  import { untrack } from 'svelte';
  import { api } from './api.js';
  import { pct } from './format.js';

  let { periode = '3a' } = $props();

  const COULEURS = { cac40: 'var(--serie-1)', eurostoxx50: 'var(--serie-2)', stoxx600: 'var(--serie-3)', msciworld: 'var(--serie-7)', sp500: 'var(--serie-6)' };
  const L = 1000, H = 280, G = 56, D = 16, HAUT = 12, BAS = 28;

  let r = $state(null);
  let erreur = $state(null);
  let erreurs = $state([]);
  let message = $state('');
  let enCours = $state(false);
  let avecInflation = $state(true);
  let survol = $state(null); // abscisse survolée (jours depuis 1970)
  let demande = 0;

  async function charger(fn = () => api.reperes(periode)) {
    const n = ++demande;
    try {
      const d = await fn();
      if (n !== demande) return null;
      r = 'erreurs' in d ? d.reperes : d; // actualisation : { reperes, erreurs, a_jour }
      erreur = null;
      return d;
    } catch (e) {
      if (n === demande) erreur = String(e);
      return null;
    }
  }

  $effect(() => {
    periode;
    untrack(() => charger());
  });

  async function actualiser() {
    enCours = true;
    message = '';
    erreurs = [];
    const d = await charger(() => api.actualiserReperes(periode));
    enCours = false;
    if (d) {
      erreurs = d.erreurs;
      if (!d.erreurs.length) message = d.a_jour === 6 ? 'Déjà à jour aujourd\'hui.' : 'Indice des prix et repères mis à jour.';
    }
  }

  async function basculer(code) {
    const codes = r.reperes.filter((x) => (x.code === code ? !x.choisi : x.choisi)).map((x) => x.code);
    await charger(() => api.choisirReperes(codes, periode));
  }

  const jours = (iso) => Date.parse(iso + 'T00:00:00Z') / 86_400_000;
  const dateFr = (iso) => iso.split('-').reverse().join('/');
  const moisLong = (am) => new Date(`${am}-01T00:00:00`).toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' });

  // Séries tracées : repères choisis qui ont des points, puis l'indice des prix.
  const series = $derived.by(() => {
    if (!r) return [];
    const s = r.reperes.filter((x) => x.choisi && x.points.length > 1).map((x) => ({ cle: x.code, nom: x.nom, couleur: COULEURS[x.code], points: x.points, tirets: false }));
    if (avecInflation && r.inflation.length > 1) s.push({ cle: 'ipc', nom: 'Prix à la consommation (Insee)', couleur: 'var(--discret)', points: r.inflation, tirets: true });
    return s;
  });

  const echelle = $derived.by(() => {
    if (!series.length) return null;
    const tous = series.flatMap((s) => s.points);
    const x0 = Math.min(...tous.map((p) => jours(p[0])));
    const x1 = Math.max(x0 + 1, ...tous.map((p) => jours(p[0])));
    const vals = tous.map((p) => p[1] / 1e6);
    const pas = [5, 10, 20, 25, 50, 100].find((k) => (Math.max(...vals, 100) - Math.min(...vals, 100)) / k <= 6) ?? 100;
    const bas = Math.floor(Math.min(...vals, 100) / pas) * pas;
    const haut = Math.ceil(Math.max(...vals, 100) / pas) * pas;
    const x = (j) => G + ((j - x0) / (x1 - x0)) * (L - G - D);
    const y = (v) => HAUT + (1 - (v - bas) / Math.max(haut - bas, 1)) * (H - HAUT - BAS);
    const graduations = [];
    for (let v = bas; v <= haut + 0.001; v += pas) graduations.push(v);
    const annees = [];
    for (let a = new Date(x0 * 86_400_000).getUTCFullYear() + 1; a <= new Date(x1 * 86_400_000).getUTCFullYear(); a++) annees.push(a);
    return { x, y, x0, x1, graduations, annees };
  });

  const chemin = (points) => points.map((p, i) => `${i ? 'L' : 'M'}${echelle.x(jours(p[0])).toFixed(1)},${echelle.y(p[1] / 1e6).toFixed(1)}`).join('');

  // Valeur d'une série au jour survolé : dernier point connu à cette date.
  function valeurAu(points, j) {
    let v = null;
    for (const p of points) {
      if (jours(p[0]) > j) break;
      v = p;
    }
    return v;
  }

  function survoler(ev) {
    if (!echelle) return;
    const b = ev.currentTarget.getBoundingClientRect();
    const px = ((ev.clientX - b.left) / b.width) * L;
    survol = echelle.x0 + ((px - G) / (L - G - D)) * (echelle.x1 - echelle.x0);
  }

  const base = (v) => (v / 1e6).toLocaleString('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const signe = (m) => (m > 0 ? '+' : '');
  const mentions = $derived(r ? [...new Set(r.reperes.filter((x) => x.choisi && x.points.length).map((x) => `${x.nom} : ${x.mention}`))] : []);
  const maj = $derived(r ? [r.ipc_maj, ...r.reperes.map((x) => x.maj)].filter(Boolean).sort().pop() : null);
</script>

<section class="carte evolution reperes">
  <div class="entete-carte">
    <h3>Repères : marchés et inflation</h3>
    {#if r && !r.demo}
      <button onclick={actualiser} disabled={enCours} title="Envoie seulement l'identifiant de la série à l'Insee et le symbole de chaque repère à Yahoo Finance ; au plus une fois par jour.">
        {enCours ? 'Téléchargement…' : maj ? 'Actualiser' : 'Télécharger les repères'}
      </button>
    {/if}
  </div>
  {#if erreur}<p class="erreur">{erreur}</p>{/if}
  {#each erreurs as e}<p class="erreur petit">{e}</p>{/each}
  {#if message}<p class="petit discret">{message}</p>{/if}

  {#if r}
    {#if r.demo}
      <p class="vide">Repères non disponibles en mode démo : ils se téléchargent sur Internet.</p>
    {:else}
      <div class="choix">
        {#each r.reperes as x (x.code)}
          <label class="case"><input type="checkbox" checked={x.choisi} onchange={() => basculer(x.code)} /><i style:background={COULEURS[x.code]}></i>{x.nom}</label>
        {/each}
        <label class="case"><input type="checkbox" bind:checked={avecInflation} /><i class="tirets"></i>Prix à la consommation</label>
      </div>

      {#if !maj}
        <p class="vide">Rien encore : <b>Télécharger les repères</b> récupère l'indice des prix de l'Insee et l'historique des repères (10 ans), puis les garde sur votre ordinateur.</p>
      {:else if !echelle}
        <p class="vide">Aucune donnée pour cette période : cochez un repère, ou actualisez.</p>
      {:else}
        <ul class="faits">
          {#each r.reperes.filter((x) => x.choisi && x.evolution_micro !== null) as x (x.code)}
            <li><b>{x.nom}</b> : {signe(x.evolution_micro)}{pct(x.evolution_micro, 1)} du {dateFr(x.points[0][0])} au {dateFr(x.points[x.points.length - 1][0])}.</li>
          {/each}
          {#if avecInflation && r.inflation_micro !== null}
            <li><b>Prix à la consommation</b> : {signe(r.inflation_micro)}{pct(r.inflation_micro, 1)} de {moisLong(r.inflation[0][0].slice(0, 7))} à {moisLong(r.inflation[r.inflation.length - 1][0].slice(0, 7))}.</li>
          {/if}
        </ul>
        <svg viewBox="0 0 {L} {H}" class="courbe-evolution" role="img" aria-label="Repères en base 100" onmousemove={survoler} onmouseleave={() => (survol = null)}>
          {#each echelle.graduations as v}
            <line x1={G} x2={L - D} y1={echelle.y(v)} y2={echelle.y(v)} class="grille" class:base={v === 100} />
            <text x={G - 6} y={echelle.y(v) + 4} text-anchor="end" class="axe">{v}</text>
          {/each}
          {#each echelle.annees as a}
            {@const j = Date.UTC(a, 0, 1) / 86_400_000}
            <text x={echelle.x(j)} y={H - 8} text-anchor="middle" class="axe">{a}</text>
          {/each}
          {#each series as s (s.cle)}
            <path d={chemin(s.points)} fill="none" stroke={s.couleur} stroke-width="2" stroke-dasharray={s.tirets ? '6 4' : ''} />
          {/each}
          {#if survol !== null && survol >= echelle.x0 && survol <= echelle.x1}
            <line x1={echelle.x(survol)} x2={echelle.x(survol)} y1={HAUT} y2={H - BAS} class="curseur" />
          {/if}
        </svg>
        {#if survol !== null}
          <div class="legende">
            {#each series as s (s.cle)}
              {@const p = valeurAu(s.points, survol)}
              <span><i class={s.tirets ? 'tirets' : ''} style:background={s.tirets ? '' : s.couleur}></i>{s.nom} : {p ? `${base(p[1])} (${dateFr(p[0])})` : '—'}</span>
            {/each}
          </div>
        {/if}
        <p class="petit discret">
          Base 100 au premier jour de la période. Ces courbes ne sont pas comparées à votre patrimoine : sa courbe contient vos
          versements, et un versement n'est pas une performance.
          {#each mentions as m}<br />{m}.{/each}
          <br />Sources : Insee (indice des prix, dernier mois publié : {r.ipc_dernier_mois ? moisLong(r.ipc_dernier_mois) : 'aucun'}), Yahoo Finance (clôtures). Données du {dateFr(maj)}.
        </p>
      {/if}
    {/if}
  {/if}
</section>

<style>
  .choix { display: flex; flex-wrap: wrap; gap: 6px 16px; margin: 4px 0 8px; }
  .case { display: inline-flex; align-items: center; gap: 6px; }
  .case i, .legende i { display: inline-block; width: 10px; height: 10px; border-radius: 2px; }
  .case i.tirets { height: 0; border-radius: 0; border-top: 2px dashed var(--discret); }
  .faits { margin: 4px 0; padding-left: 20px; }
  :global(.courbe-evolution .grille.base) { stroke: var(--discret); }
</style>
