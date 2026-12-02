<script>
  import { api } from './api.js';
  import { exporterImage, nomFichier } from './export.js';
  import { COULEURS_TRACE } from './theme.svelte.js';
  import { plateforme } from './plateforme.js';

  /** pru : prix de revient en millionièmes d'euro, pour tracer la ligne d'achat (facultatif) ;
   *  cle : ISIN de préférence (sinon symbole), clé des tracés enregistrés ;
   *  outilsTrace : tracés de cette valeur affichés (fiche ouverte depuis Analyse des actions). Depuis la 0.6.5, la
   *  barre d'outils n'existe que dans le graphique agrandi, et seulement sur PC (plateforme.outilsTrace) ; dans la
   *  fiche, et sur Android, les tracés sont affichés en lecture seule. */
  let { symbole, nom, pru = null, cle = null, outilsTrace = false } = $props();

  // Graphique agrandi : toute la fenêtre ; la période, l'unité de temps, le PRU et les tracés sont conservés,
  // puisque c'est le même graphique.
  let agrandi = $state(false);
  const outilsActifs = $derived(outilsTrace && agrandi && plateforme.outilsTrace);
  let boutonAgrandir = $state(null);
  let boutonReduire = $state(null);

  function agrandir() {
    agrandi = true;
    queueMicrotask(() => boutonReduire?.focus());
  }
  function reduire() {
    choisirOutil('curseur');
    agrandi = false;
    queueMicrotask(() => boutonAgrandir?.focus());
  }
  const cleTraces = $derived(cle || symbole);
  const monnaie = '€';
  let racine = $state(null);
  let messageExport = $state('');

  async function exporter() {
    messageExport = '';
    try {
      const libelle = PERIODES.find(([v]) => v === periode)?.[1] ?? '';
      const chemin = await exporterImage(
        nomFichier(`${nom}-${libelle}`),
        `${nom} (${symbole}) — ${libelle}, ${intervalle === '1wk' ? 'hebdomadaire' : 'journalier'}`,
        [...racine.querySelectorAll('svg.courbe')],
        `€scarcell · cours Yahoo Finance · ${new Date().toLocaleDateString('fr-FR')} · description du passé, pas un conseil en investissement`,
      );
      if (chemin) messageExport = `Image enregistrée : ${chemin}`;
    } catch (e) {
      messageExport = String(e);
    }
  }

  const PERIODES = [['3mo', '3 mois'], ['6mo', '6 mois'], ['1y', '1 an'], ['2y', '2 ans'], ['5y', '5 ans']];
  let periode = $state('1y');
  const STYLES = [['ligne', 'Ligne'], ['chandeliers', 'Chandeliers'], ['barres', 'Barres'], ['heikin', 'Heikin Ashi']];
  let style = $state('ligne');
  let intervalle = $state('1d'); // '1d' journalier, '1wk' hebdomadaire
  const unite = $derived(intervalle === '1wk' ? 'sem.' : 'j');
  let a = $state(null);
  let erreur = $state('');
  let chargement = $state(false);
  let couches = $state({ moyennes: true, bollinger: false, niveaux: true });
  let survol = $state(null);

  // Chaque changement de titre, de période ou d'intervalle lance une requête ; seule la dernière est affichée
  // (une réponse lente d'une demande précédente ne doit pas remplacer la courbe demandée ensuite).
  let numeroDemande = 0;
  $effect(() => {
    const s = symbole, p = periode, iv = intervalle;
    const numero = ++numeroDemande;
    chargement = true;
    erreur = '';
    api.analyseTitre(s, p, iv)
      .then((r) => { if (numero === numeroDemande) a = r; })
      .catch((e) => { if (numero === numeroDemande) { erreur = String(e); a = null; } })
      .finally(() => { if (numero === numeroDemande) chargement = false; });
  });

  const W = 860, H = 280, D = 64; // largeur, hauteur du graphique de cours, marge droite (axe)
  const HR = 80; // hauteur RSI et MACD
  const HV = 50; // hauteur des volumes

  // Bougies affichées : réelles, ou lissées (Heikin Ashi : clôture = moyenne OHLC, ouverture = milieu de la précédente).
  let bougies = $derived.by(() => {
    if (!a) return [];
    if (style !== 'heikin') return a.points;
    const res = [];
    for (const p of a.points) {
      const c = (p.ouverture + p.haut + p.bas + p.cloture) / 4;
      const prec = res.at(-1);
      const o = prec ? (prec.ouverture + prec.cloture) / 2 : (p.ouverture + p.cloture) / 2;
      res.push({ ...p, ouverture: o, cloture: c, haut: Math.max(p.haut, o, c), bas: Math.min(p.bas, o, c) });
    }
    return res;
  });

  // Échelle des volumes : 98e centile, pour qu'une séance exceptionnelle (ou une donnée aberrante)
  // n'écrase pas toutes les autres barres ; les barres plus hautes sont écrêtées.
  let volMax = $derived.by(() => {
    if (!a) return 1;
    const v = a.points.map((p) => p.volume).filter((x) => x > 0).sort((x, y) => x - y);
    return v.length ? Math.max(v[Math.floor((v.length - 1) * 0.98)], 1) : 1;
  });
  const hVol = (v) => Math.min(v / volMax, 1) * HV;

  // Index de la bougie la plus proche d'un horodatage (dividendes).
  function indexDe(t) {
    if (!a) return -1;
    let i = a.points.findIndex((p) => p.t >= t);
    if (i < 0) i = a.points.length - 1;
    return i;
  }
  const pruVal = $derived(pru ? pru / 1e6 : null);

  let echelle = $derived.by(() => {
    if (!a?.points.length) return null;
    const p = a.points;
    let min = Infinity, max = -Infinity;
    for (const x of p) {
      min = Math.min(min, x.bas, couches.bollinger && x.bol_bas ? x.bol_bas : Infinity);
      max = Math.max(max, x.haut, couches.bollinger && x.bol_haut ? x.bol_haut : -Infinity);
    }
    if (pruVal) { min = Math.min(min, pruVal); max = Math.max(max, pruVal); }
    const marge = (max - min) * 0.05 || 1;
    min -= marge; max += marge;
    const pas = (W - D) / Math.max(p.length - 1, 1);
    return { min, max, pas, x: (i) => i * pas, y: (v) => H - ((v - min) / (max - min)) * H };
  });

  // Trace une série en sautant les valeurs absentes.
  function chemin(cle, y = echelle?.y) {
    if (!a || !echelle) return '';
    let d = '', ouvert = false;
    a.points.forEach((p, i) => {
      const v = p[cle];
      if (v === null || v === undefined) { ouvert = false; return; }
      d += `${ouvert ? 'L' : 'M'}${echelle.x(i).toFixed(1)},${y(v).toFixed(1)}`;
      ouvert = true;
    });
    return d;
  }

  let bandeBollinger = $derived.by(() => {
    if (!a || !echelle || !couches.bollinger) return '';
    const pts = a.points.map((p, i) => [i, p]).filter(([, p]) => p.bol_haut !== null);
    if (!pts.length) return '';
    const haut = pts.map(([i, p]) => `${echelle.x(i)},${echelle.y(p.bol_haut)}`).join('L');
    const bas = pts.reverse().map(([i, p]) => `${echelle.x(i)},${echelle.y(p.bol_bas)}`).join('L');
    return `M${haut}L${bas}Z`;
  });

  const yRsi = (v) => HR - (v / 100) * HR;
  let macdEchelle = $derived.by(() => {
    if (!a) return null;
    const vals = a.points.flatMap((p) => [p.macd, p.macd_signal]).filter((v) => v !== null);
    const m = Math.max(...vals.map(Math.abs), 1e-9);
    return (v) => HR / 2 - (v / m) * (HR / 2 - 2);
  });

  const graduations = $derived(echelle ? Array.from({ length: 5 }, (_, k) => echelle.min + ((echelle.max - echelle.min) * (k + 0.5)) / 5) : []);
  const datesAxe = $derived(a ? a.points.map((p, i) => [i, p]).filter(([i]) => i % Math.ceil(a.points.length / 6) === 0) : []);
  const fmtDate = (t) => new Date(t * 1000).toLocaleDateString('fr-FR', { day: '2-digit', month: 'short', year: '2-digit' });
  const fmtPrix = (v) => v?.toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });

  function bouger(ev) {
    if (!a || !echelle) return;
    const r = ev.currentTarget.getBoundingClientRect();
    const x = ((ev.clientX - r.left) / r.width) * W;
    const i = Math.max(0, Math.min(a.points.length - 1, Math.round(x / echelle.pas)));
    survol = i;
  }

  const SENS = { haussier: 'positif', baissier: 'negatif', neutre: 'discret' };
  const SYNTHESE = {
    haussier: 'Les signaux techniques penchent plutôt à la hausse',
    baissier: 'Les signaux techniques penchent plutôt à la baisse',
    neutre: 'Pas de tendance technique nette',
  };
  const dernier = $derived(a?.points.at(-1));
  const variation = $derived(a && a.points.length > 1 ? (dernier.cloture / a.points[0].cloture - 1) * 100 : 0);

  // Étiquettes des niveaux espacées d'au moins 14 px pour rester lisibles quand les niveaux sont proches.
  const etiquettes = $derived.by(() => {
    if (!a || !echelle) return [];
    const visibles = a.niveaux
      .filter((n) => n.prix > echelle.min && n.prix < echelle.max)
      .map((n) => ({ ...n, y: echelle.y(n.prix) }))
      .sort((p, q) => q.y - p.y);
    let plafond = Infinity;
    for (const n of visibles) {
      n.yTexte = Math.min(n.y - 4, plafond - 14);
      plafond = n.yTexte;
    }
    return visibles;
  });
  // ---------- Outils de tracé (0.6) : la géométrie est calculée par le cœur Rust ----------
  const OUTILS = [
    ['curseur', 'Curseur', 'Échap'],
    ['hline', 'Ligne horizontale', 'H'],
    ['trendline', 'Droite', 'T'],
    ['fib', 'Fibonacci', 'F'],
    ['rect', 'Rectangle', 'R'],
  ];
  const COULEURS = COULEURS_TRACE;
  let outil = $state('curseur');
  let aimant = $state(true);
  let tracesVisibles = $state(true);
  let afficherPru = $state(true);
  let traces = $state([]);
  let tropCourtes = $state(0);
  let premierPoint = $state(null); // { ts, prix_micro, i }
  let pointeur = $state(null); // { x, y } pendant la pose
  let selection = $state(null);
  let messageTrace = $state('');

  const tsBougies = $derived(a ? a.points.map((p) => p.t) : []);
  const uniteTrace = $derived(intervalle === '1wk' ? 'weekly' : 'daily');

  async function chargerTraces() {
    if (!a || !cleTraces) return;
    try {
      const r = await api.tracesGraphique(cleTraces, tsBougies);
      traces = r.traces;
      tropCourtes = r.trop_courtes;
    } catch (e) {
      messageTrace = String(e);
    }
  }
  $effect(() => {
    if (outilsTrace && a && cleTraces) chargerTraces();
  });

  function choisirOutil(o) {
    outil = o;
    premierPoint = null;
    selection = null;
    messageTrace = '';
  }

  // Coordonnées du graphique → (index de bougie, prix).
  function position(ev) {
    const r = (ev.currentTarget.ownerSVGElement ?? ev.currentTarget).getBoundingClientRect();
    const x = ((ev.clientX - r.left) / r.width) * W;
    const y = ((ev.clientY - r.top) / r.height) * (H + 20);
    const i = Math.max(0, Math.min(a.points.length - 1, Math.round(x / echelle.pas)));
    const prix = echelle.min + ((H - y) / H) * (echelle.max - echelle.min);
    return { x, y, i, prix };
  }

  async function pointDe(i, prix) {
    const b = a.points[i];
    let prixMicro = Math.round(prix * 1e6);
    if (aimant) {
      const micro = (v) => (v === null || v === undefined ? null : Math.round(v * 1e6));
      const r = await api.aimanter(micro(b.ouverture), micro(b.haut), micro(b.bas), micro(b.cloture), prixMicro);
      prixMicro = r.prix_micro;
    }
    return { ts: b.t, prix_micro: Math.max(prixMicro, 1), i };
  }

  async function clicGraphique(ev) {
    if (!a || !echelle || outil === 'curseur') return;
    const { i, prix } = position(ev);
    const pt = await pointDe(i, prix);
    if (outil === 'hline') return enregistrerTrace([pt]);
    if (!premierPoint) {
      premierPoint = pt;
      return;
    }
    await enregistrerTrace([premierPoint, pt]);
  }

  // Entrée : pose un point sur la séance survolée, à son cours de clôture.
  async function clavierPose(ev) {
    if (ev.key !== 'Enter' || survol === null) return;
    ev.preventDefault();
    const pt = await pointDe(survol, a.points[survol].cloture);
    if (outil === 'hline') return enregistrerTrace([pt]);
    if (!premierPoint) {
      premierPoint = pt;
      return;
    }
    await enregistrerTrace([premierPoint, pt]);
  }

  async function enregistrerTrace(points) {
    messageTrace = '';
    try {
      await api.ajouterTrace(cleTraces, outil, uniteTrace, points.map(({ ts, prix_micro }) => ({ ts, prix_micro })), tsBougies, COULEURS[0], 2);
      await chargerTraces();
    } catch (e) {
      messageTrace = String(e);
    }
    premierPoint = null;
    pointeur = null;
    outil = 'curseur'; // après la pose, retour au curseur
  }

  async function supprimerSelection() {
    if (selection === null) return;
    try {
      await api.supprimerTrace(selection);
      selection = null;
      await chargerTraces();
    } catch (e) {
      messageTrace = String(e);
    }
  }

  async function styler(couleur, epaisseur) {
    try {
      await api.modifierStyleTrace(selection, couleur, epaisseur);
      await chargerTraces();
    } catch (e) {
      messageTrace = String(e);
    }
  }
  const traceSelectionnee = $derived(traces.find((t) => t.id === selection));

  // Échap dans le graphique agrandi : annule d'abord la pose (ou la sélection), puis ferme le graphique agrandi.
  // Écouté en phase de capture et arrêté ici : il ne ferme pas la fiche en dessous.
  function echap(ev) {
    if (!agrandi || ev.key !== 'Escape') return;
    ev.preventDefault();
    ev.stopPropagation();
    if (outil !== 'curseur' || premierPoint || selection !== null) choisirOutil('curseur');
    else reduire();
  }

  function clavier(ev) {
    if (!outilsActifs || !a || ['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement?.tagName)) return;
    const k = ev.key.toLowerCase();
    if ((ev.key === 'Delete' || ev.key === 'Backspace') && selection !== null) return supprimerSelection();
    const o = { h: 'hline', t: 'trendline', f: 'fib', r: 'rect' }[k];
    if (o) choisirOutil(o);
    if (k === 'm') aimant = !aimant;
  }

  const yPrix = (micro) => echelle.y(micro / 1e6);
  const pctFib = (r) => `${(r / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} %`;

</script>

<svelte:window onkeydown={clavier} onkeydowncapture={echap} />
<section class="carte graphique" class:agrandi bind:this={racine} role={agrandi ? 'dialog' : undefined} aria-modal={agrandi ? 'true' : undefined}
  aria-label={agrandi ? `Graphique agrandi : ${nom}` : undefined}>
  {#if outilsActifs}
  <div class="barre-outils-trace" role="toolbar" aria-label="Outils de tracé">
    {#each OUTILS as [o, l, k] (o)}<button type="button" class="outil" class:actif={outil === o} aria-pressed={outil === o} title="{l} ({k})" onclick={() => choisirOutil(o)}>{l}</button>{/each}
    <label class="case" title="Raccourci : M"><input type="checkbox" bind:checked={aimant} /> Aimant OHLC</label>
    <label class="case"><input type="checkbox" bind:checked={tracesVisibles} /> Afficher les tracés</label>
    {#if traceSelectionnee}
      <span class="style-trace">
        {#each COULEURS as c (c)}<button type="button" class="pastille-couleur" class:actif={traceSelectionnee.couleur === c} style:background={c} aria-label="Couleur {c}" onclick={() => styler(c, traceSelectionnee.epaisseur)}></button>{/each}
        <select value={traceSelectionnee.epaisseur} onchange={(e) => styler(traceSelectionnee.couleur, Number(e.currentTarget.value))}>
          {#each [1, 2, 3, 4] as w (w)}<option value={w}>{w} px</option>{/each}
        </select>
        <button type="button" class="lien" onclick={supprimerSelection}>Supprimer (Suppr)</button>
      </span>
    {/if}
  </div>
  {/if}
  <div class="graphique-tete">
    <div>
      <h3>{nom}</h3>
      {#if dernier}
        <strong class="solde">{fmtPrix(dernier.cloture)} {monnaie}</strong>
        <span class:positif={variation > 0} class:negatif={variation < 0}>{variation > 0 ? '+' : ''}{variation.toFixed(1).replace('.', ',')} % sur la période</span>
      {/if}
    </div>
    <div class="reglages-graphique">
      <div class="segments">
        {#each PERIODES as [v, l]}<button type="button" class:actif={periode === v} onclick={() => (periode = v)}>{l}</button>{/each}
      </div>
      <div class="segments">
        <button type="button" class:actif={intervalle === '1d'} onclick={() => (intervalle = '1d')}>Jour</button>
        <button type="button" class:actif={intervalle === '1wk'} onclick={() => (intervalle = '1wk')}>Semaine</button>
      </div>
      <div class="segments">
        {#each STYLES as [v, l]}<button type="button" class:actif={style === v} onclick={() => (style = v)}>{l}</button>{/each}
      </div>
      <button type="button" onclick={exporter} disabled={!a}>Exporter en image</button>
      {#if agrandi}
        <button type="button" class="bouton-agrandir" bind:this={boutonReduire} onclick={reduire} title="Réduire (Échap)">⤡ Réduire</button>
      {:else}
        <button type="button" class="bouton-agrandir" bind:this={boutonAgrandir} onclick={agrandir}>
          ⤢ {outilsTrace && plateforme.outilsTrace ? 'Agrandir et tracer' : 'Agrandir'}
        </button>
      {/if}
    </div>
  </div>

  <div class="contenu-graphique">

  <div class="couches">
    <label class="case"><input type="checkbox" bind:checked={couches.moyennes} /> Moyennes 20/50/200 {unite}</label>
    <label class="case"><input type="checkbox" bind:checked={couches.bollinger} /> Bandes de Bollinger</label>
    <label class="case"><input type="checkbox" bind:checked={couches.niveaux} /> Supports et résistances</label>
    {#if pru}<label class="case"><input type="checkbox" bind:checked={afficherPru} /> Mon PRU</label>{/if}
  </div>

  {#if outilsActifs && outil !== 'curseur'}
    <p class="discret petit">{outil === 'hline' ? 'Cliquez sur le graphique pour poser la ligne.' : premierPoint ? 'Cliquez pour poser le second point (Échap pour annuler).' : 'Cliquez pour poser le premier point.'}</p>
  {/if}
  {#if messageTrace}<p class="message attention">{messageTrace}</p>{/if}

  {#if messageExport}<p class="discret petit">{messageExport}</p>{/if}
  {#if erreur}<p class="erreur">{erreur}</p>{/if}
  {#if chargement && !a}<p class="discret">Chargement de l'historique…</p>{/if}

  {#if a && echelle}
    <svg viewBox="0 0 {W} {H + 20}" class="courbe" onmousemove={bouger} onmouseleave={() => { survol = null; pointeur = null; }} role="img" aria-label="Cours de {nom}">
      <defs><clipPath id="zone-{cleTraces}"><rect x="0" y="0" width={W - D} height={H} /></clipPath></defs>
      {#each graduations as g}
        <line x1="0" x2={W - D} y1={echelle.y(g)} y2={echelle.y(g)} class="grille" />
        <text x={W - D + 6} y={echelle.y(g) + 4} class="axe">{fmtPrix(g)}</text>
      {/each}
      {#each datesAxe as [i, p]}<text x={echelle.x(i)} y={H + 15} class="axe">{fmtDate(p.t)}</text>{/each}

      {#if couches.bollinger}<path d={bandeBollinger} class="bollinger" />{/if}
      {#if couches.niveaux}
        {#each etiquettes as n}
          <line x1="0" x2={W - D} y1={n.y} y2={n.y} class="niveau {n.type}" />
          <text x="4" y={n.yTexte} class="niveau-texte {n.type}">{n.type === 'support' ? 'Support' : 'Résistance'} {fmtPrix(n.prix)} ({n.touches}×)</text>
        {/each}
      {/if}
      {#if pruVal && afficherPru}
        <line x1="0" x2={W - D} y1={echelle.y(pruVal)} y2={echelle.y(pruVal)} class="ligne-pru" />
        <text x={W - D - 4} y={echelle.y(pruVal) - 4} class="niveau-texte pru" text-anchor="end">Mon PRU {fmtPrix(pruVal)}</text>
      {/if}
      {#if couches.moyennes}
        <path d={chemin('sma20')} class="mm mm20" />
        <path d={chemin('sma50')} class="mm mm50" />
        <path d={chemin('sma200')} class="mm mm200" />
      {/if}
      {#if style === 'ligne'}
        <path d={chemin('cloture')} class="cours" />
      {:else}
        {@const largeur = Math.max(echelle.pas * 0.6, 1)}
        {#each bougies as b, i}
          {@const x = echelle.x(i)}
          {@const hausse = b.cloture >= b.ouverture}
          {#if style === 'barres'}
            <g class={hausse ? 'barre hausse' : 'barre baisse'}>
              <line x1={x} x2={x} y1={echelle.y(b.haut)} y2={echelle.y(b.bas)} />
              <line x1={x - largeur / 2} x2={x} y1={echelle.y(b.ouverture)} y2={echelle.y(b.ouverture)} />
              <line x1={x} x2={x + largeur / 2} y1={echelle.y(b.cloture)} y2={echelle.y(b.cloture)} />
            </g>
          {:else}
            <g class={hausse ? 'bougie hausse' : 'bougie baisse'}>
              <line x1={x} x2={x} y1={echelle.y(b.haut)} y2={echelle.y(b.bas)} />
              <rect x={x - largeur / 2} width={largeur} y={echelle.y(Math.max(b.ouverture, b.cloture))}
                height={Math.max(Math.abs(echelle.y(b.ouverture) - echelle.y(b.cloture)), 0.8)} />
            </g>
          {/if}
        {/each}
      {/if}
      {#each a.dividendes as [t, montant]}
        {@const i = indexDe(t)}
        <g class="marque-dividende">
          <circle cx={echelle.x(i)} cy={H - 8} r="6" />
          <text x={echelle.x(i)} y={H - 5} text-anchor="middle">D</text>
          <title>Dividende de {fmtPrix(montant)} {monnaie} détaché le {fmtDate(t)}</title>
        </g>
      {/each}

      {#if outilsTrace && tracesVisibles}
        <g clip-path="url(#zone-{cleTraces})">
          {#each traces as t (t.id)}
            {@const g = t.geometrie}
            {@const sel = selection === t.id}
            <g class="trace" class:selectionne={sel} style:--couleur={t.couleur} style:--epaisseur="{t.epaisseur + (sel ? 1 : 0)}px"
              onclick={(e) => { if (outilsActifs && outil === 'curseur') { e.stopPropagation(); selection = sel ? null : t.id; } }} role="presentation">
              {#if g.genre === 'horizontale'}
                <line x1="0" x2={W - D} y1={yPrix(g.prix)} y2={yPrix(g.prix)} />
                <line x1="0" x2={W - D} y1={yPrix(g.prix)} y2={yPrix(g.prix)} class="zone-clic" />
                <text x={W - D - 4} y={yPrix(g.prix) - 4} text-anchor="end" class="texte-trace">{fmtPrix(g.prix / 1e6)}</text>
              {:else if g.genre === 'droite'}
                <line x1={echelle.x(0)} y1={yPrix(g.prix_debut)} x2={echelle.x(g.fin)} y2={yPrix(g.prix_fin)} />
                <line x1={echelle.x(0)} y1={yPrix(g.prix_debut)} x2={echelle.x(g.fin)} y2={yPrix(g.prix_fin)} class="zone-clic" />
              {:else if t.outil === 'rect'}
                <rect x={echelle.x(g.i1) - echelle.pas / 2} width={echelle.x(g.i2) - echelle.x(g.i1) + echelle.pas}
                  y={yPrix(g.haut)} height={Math.max(yPrix(g.bas) - yPrix(g.haut), 1)} class="rectangle" />
              {:else}
                {#each g.niveaux as [r, prix] (r)}
                  <line x1={echelle.x(g.i1) - echelle.pas / 2} x2={W - D} y1={yPrix(prix)} y2={yPrix(prix)} class="niveau-fib" />
                  <text x={W - D - 4} y={yPrix(prix) - 3} text-anchor="end" class="texte-trace">{pctFib(r)} · {fmtPrix(prix / 1e6)}</text>
                {/each}
                <rect x={echelle.x(g.i1) - echelle.pas / 2} width={Math.max(W - D - echelle.x(g.i1) + echelle.pas / 2, 1)}
                  y={yPrix(g.haut)} height={Math.max(yPrix(g.bas) - yPrix(g.haut), 1)} class="zone-fib" />
              {/if}
            </g>
          {/each}
          {#if premierPoint && pointeur}
            <line x1={echelle.x(premierPoint.i)} y1={yPrix(premierPoint.prix_micro)} x2={pointeur.x} y2={pointeur.y} class="apercu-trace" />
          {/if}
        </g>
      {/if}

      {#if outilsActifs && outil !== 'curseur'}
        <!-- Zone de pose d'un point : clic, ou Entrée sur la séance survolée. -->
        <rect x="0" y="0" width={W - D} height={H} class="zone-pose" role="button" tabindex="0"
          aria-label="Poser un point du tracé" onclick={clicGraphique} onkeydown={clavierPose}
          onmousemove={(ev) => { const p = position(ev); pointeur = { x: p.x, y: p.y }; survol = p.i; }} />
      {/if}

      {#if survol !== null}
        {@const p = a.points[survol]}
        <line x1={echelle.x(survol)} x2={echelle.x(survol)} y1="0" y2={H} class="curseur" />
        <circle cx={echelle.x(survol)} cy={echelle.y(p.cloture)} r="3.5" class="point" />
        <g transform="translate({Math.min(echelle.x(survol) + 8, W - D - 150)},8)">
          <rect width="142" height={style !== 'ligne' ? 60 : 44} rx="4" class="bulle" />
          <text x="8" y="17" class="bulle-texte">{fmtDate(p.t)}</text>
          <text x="8" y="35" class="bulle-texte fort">{fmtPrix(p.cloture)} {monnaie}{p.rsi !== null ? ` · RSI ${p.rsi.toFixed(0)}` : ''}</text>
          {#if style !== 'ligne'}
            <text x="8" y="51" class="bulle-texte">O {fmtPrix(p.ouverture)} · H {fmtPrix(p.haut)} · B {fmtPrix(p.bas)}</text>
          {/if}
        </g>
      {/if}
    </svg>
    {#if outilsTrace && tropCourtes > 0}
      <p class="discret petit">{tropCourtes} tracé{tropCourtes > 1 ? 's' : ''} trop court{tropCourtes > 1 ? 's' : ''} pour cette unité de temps (visible{tropCourtes > 1 ? 's' : ''} en journalier).</p>
    {/if}
    {#if couches.moyennes}
      <div class="frise-legende">
        <span><i class="leg mm20"></i>moyenne 20 {unite}</span><span><i class="leg mm50"></i>50 {unite}</span><span><i class="leg mm200"></i>200 {unite}</span>
        {#if a.dividendes.length}<span><i class="leg dividende"></i>D : détachement de dividende</span>{/if}
      </div>
    {/if}

    <div class="indicateurs">
      <div>
        <span class="discret petit">Volumes échangés (une hausse des volumes confirme un mouvement ; une baisse peut annoncer un essoufflement)</span>
        <svg viewBox="0 0 {W} {HV}" class="courbe">
          {#each a.points as p, i}
            <rect x={echelle.x(i) - echelle.pas * 0.35} width={Math.max(echelle.pas * 0.7, 0.8)}
              y={HV - hVol(p.volume)} height={hVol(p.volume)}
              class={p.cloture >= p.ouverture ? 'volume hausse' : 'volume baisse'} />
          {/each}
        </svg>
      </div>
      <div>
        <span class="discret petit">RSI 14 (au-dessus de 70 : surachat ; en dessous de 30 : survente)</span>
        <svg viewBox="0 0 {W} {HR}" class="courbe">
          <rect x="0" y={yRsi(70)} width={W - D} height={yRsi(30) - yRsi(70)} class="zone-rsi" />
          <line x1="0" x2={W - D} y1={yRsi(70)} y2={yRsi(70)} class="grille" />
          <line x1="0" x2={W - D} y1={yRsi(30)} y2={yRsi(30)} class="grille" />
          <text x={W - D + 6} y={yRsi(70) + 4} class="axe">70</text>
          <text x={W - D + 6} y={yRsi(30) + 4} class="axe">30</text>
          <path d={chemin('rsi', yRsi)} class="rsi" />
        </svg>
      </div>
      <div>
        <span class="discret petit">MACD (12, 26, 9) : quand la ligne bleue passe au-dessus de l'orange, l'élan devient positif</span>
        <svg viewBox="0 0 {W} {HR}" class="courbe">
          {#each a.points as p, i}
            {#if p.macd !== null && p.macd_signal !== null}
              {@const h = p.macd - p.macd_signal}
              <rect x={echelle.x(i) - echelle.pas * 0.35} width={Math.max(echelle.pas * 0.7, 0.8)}
                y={Math.min(macdEchelle(h), HR / 2)} height={Math.abs(macdEchelle(h) - HR / 2)} class={h >= 0 ? 'histo-pos' : 'histo-neg'} />
            {/if}
          {/each}
          <line x1="0" x2={W - D} y1={HR / 2} y2={HR / 2} class="grille" />
          <path d={chemin('macd', macdEchelle)} class="macd" />
          <path d={chemin('macd_signal', macdEchelle)} class="macd-signal" />
        </svg>
      </div>
    </div>

    <div class="signaux">
      <p class="message {a.synthese === 'haussier' ? 'ok' : a.synthese === 'baissier' ? 'alerte' : 'attention'}">
        <b>{SYNTHESE[a.synthese]}.</b>
        {a.signaux.length ? `${a.signaux.length} ${a.signaux.length > 1 ? 'signaux détectés' : 'signal détecté'}.` : 'Aucun signal particulier en ce moment.'}
      </p>
      {#each a.signaux as s}
        <div class="signal">
          <span class="badge {SENS[s.sens]}">{s.sens}</span>
          <div><b>{s.nom}</b><br /><span class="discret">{s.explication}</span></div>
        </div>
      {/each}
      <p class="discret petit">
        L'analyse technique décrit le comportement passé du cours. Elle ne prédit pas l'avenir de façon fiable et beaucoup de
        signaux se révèlent faux, surtout sur une seule journée. Ce n'est pas un conseil d'achat ou de vente.
      </p>
    </div>
  {/if}
  </div>
</section>
