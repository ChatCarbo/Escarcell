<script>
  import { demo, INDISPONIBLE } from './demo.svelte.js';
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import { euros, pct, microVersTexte, versCents } from './format.js';
  import { affichage } from './affichage.svelte.js';
  import Graphique from './Graphique.svelte';
  import { ouvrirLien } from './liens.js';
  import { ouvrirFenetre } from './fenetres.js';

  // Fiche d'une valeur : des faits et des calculs, jamais un conseil.
  // outilsTrace : outils de tracé sur la courbe (fiche ouverte depuis la page Analyse des actions).
  let { isin, fermer, outilsTrace = false } = $props();

  // Échap ferme la fiche quand elle est la fenêtre la plus haute, sauf pendant une saisie.
  onMount(() => ouvrirFenetre(() => {
    if (!saisie && !editionProfil) fermer();
  }));

  let f = $state(null);
  let erreur = $state('');
  let message = $state('');
  let saisie = $state(null); // formulaire d'exercice (textes)
  let editionProfil = $state(null);
  let notes = $state({ these: '', avantages: [] });

  // Simulation « Si j'achète X € » : rien n'est enregistré.
  let achat = $state({ enveloppe: 'PEA', montant: '', financement: 'versement' });
  let simulation = $state(null);
  let erreurSimulation = $state('');
  const ETAT_CRITERE = { respecte: '✓ respecté', non_respecte: '✗ non respecté', non_evaluable: '— non évaluable' };
  async function simuler() {
    erreurSimulation = '';
    simulation = null;
    const m = versCents(achat.montant);
    if (!m || m <= 0) return (erreurSimulation = 'Indiquez un montant en euros.');
    try {
      simulation = await api.simulerAchat(isin, achat.enveloppe, m, achat.financement);
    } catch (e) {
      erreurSimulation = String(e);
    }
  }

  const AVANTAGES = [
    ['marque', 'Marque'],
    ['couts_de_changement', 'Coûts de changement pour le client'],
    ['effets_de_reseau', 'Effets de réseau'],
    ['couts', 'Avantage de coûts'],
    ['brevets', 'Brevets et licences'],
    ['autre', 'Autre'],
  ];

  // Définition, formule et limites de chaque ratio (info-bulles).
  const AIDE = {
    bpa: "Bénéfice par action = résultat net / nombre d'actions. Un bénéfice ponctuel (cession) peut le gonfler.",
    per: "PER = cours / bénéfice par action du dernier exercice. Un PER bas peut refléter une entreprise en difficulté ; un PER élevé, des attentes de croissance. Non significatif en cas de perte.",
    rendement: "Rendement = dividende par action / cours. Un rendement élevé peut annoncer une baisse du dividende.",
    distribution: "Taux de distribution = dividendes versés / résultat net. Au-delà de 100 %, la société distribue plus qu'elle ne gagne.",
    marge_op: "Marge opérationnelle = résultat opérationnel / chiffre d'affaires. Se compare entre sociétés d'un même secteur.",
    marge_nette: 'Marge nette = résultat net / chiffre d\'affaires. Sensible aux éléments exceptionnels et aux impôts.',
    dette_nette: 'Dette nette = dette financière brute − trésorerie. Négative : la société a plus de trésorerie que de dettes.',
    dette_ebitda: "Dette nette / EBITDA : nombre d'années d'EBITDA pour rembourser la dette nette. Non significatif si l'EBITDA est nul ou négatif.",
    gearing: 'Gearing = dette nette / capitaux propres. Non significatif si les capitaux propres sont négatifs.',
    roe: 'ROE = résultat net / capitaux propres. Peut être élevé simplement parce que les capitaux propres sont faibles.',
    tcac: "Croissance annualisée (TCAC) = (valeur finale / valeur initiale)^(1/n) − 1. Non significative si l'une des deux valeurs est nulle ou négative.",
    dividende: "Nombre d'exercices consécutifs, jusqu'au dernier, avec un dividende par action stable ou en hausse.",
  };

  const CHAMPS = [
    ['chiffre_affaires', "Chiffre d'affaires"],
    ['ebitda', 'EBITDA'],
    ['resultat_operationnel', 'Résultat opérationnel'],
    ['resultat_net', 'Résultat net part du groupe'],
    ['dette_brute', 'Dette financière brute'],
    ['tresorerie', 'Trésorerie'],
    ['capitaux_propres', 'Capitaux propres part du groupe'],
  ];

  let actualisation = $state(false);
  let notesLues = false;
  async function charger(actualiser = false, horsLigne = false) {
    try {
      f = await api.ficheValeur(isin, actualiser, horsLigne);
      if (f.positions[0] && !simulation) achat.enveloppe = f.positions[0].enveloppe;
      // Les notes ne sont lues qu'une fois : une saisie commencée n'est pas écrasée par la mise à jour du cours.
      if (!notesLues) {
        notes = { these: f.notes.these ?? '', avantages: [...f.notes.avantages] };
        notesLues = true;
      }
    } catch (e) {
      erreur = String(e);
    }
  }
  // 0.8.5 : la fiche s'affiche tout de suite avec les données enregistrées, puis le cours est mis à jour par Yahoo
  // (attendre le réseau rendait l'ouverture lente, surtout sur téléphone).
  onMount(() => charger(false, true).then(() => charger()));

  async function actualiser() {
    actualisation = true;
    await charger(true);
    actualisation = false;
  }

  const dateFr = (iso) => (iso ? iso.split('-').reverse().join('/') : '');
  const heure = (s) => (s ? new Date(s * 1000).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' }) : '');
  const nombre = (t) => {
    const n = Number(String(t ?? '').replace(/[\s  ]/g, '').replace(',', '.'));
    return String(t ?? '').trim() !== '' && Number.isFinite(n) ? n : null;
  };
  // Montants des comptes (unités de la devise de publication) affichés en millions.
  const millions = (v) =>
    v === null || v === undefined
      ? '—'
      : affichage.masquer
        ? '••••'
        : (v / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 1 });
  const enMillions = (v) => (v === null || v === undefined ? '' : String(v / 1e6).replace('.', ','));
  const ratio = (r, format) => {
    if (!r) return '—';
    if (r.statut === 'valeur') return format(r.valeur);
    if (r.statut === 'non_significatif') return 'n. s.';
    return '—';
  };
  const titreRatio = (r, aide) => (r && r.raison ? `${aide} (${r.raison})` : aide);
  const fois = (micro) => (micro / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 1 });
  const unite = (micro, devise) => `${(micro / 1e6).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 4 })} ${devise}`;

  function nouvelleSaisie(e = null) {
    const s = e?.saisie;
    saisie = {
      annee: String(s?.annee ?? new Date().getFullYear() - 1),
      devise: s?.devise ?? e?.devise ?? 'EUR',
      ...Object.fromEntries(CHAMPS.map(([cle]) => [cle, enMillions(s?.[cle])])),
      actions: s?.actions == null ? '' : String(s.actions / 1e6).replace('.', ','),
      dpa: s?.dpa_micro == null ? '' : microVersTexte(s.dpa_micro),
    };
  }

  async function enregistrerExercice() {
    message = '';
    const annee = Number(saisie.annee);
    const unites = (t) => { const n = nombre(t); return n === null ? null : Math.round(n * 1e6); };
    const actions = nombre(saisie.actions);
    const dpa = nombre(saisie.dpa);
    try {
      await api.enregistrerExercice(isin, {
        annee,
        devise: saisie.devise,
        ...Object.fromEntries(CHAMPS.map(([cle]) => [cle, unites(saisie[cle])])),
        actions: actions === null ? null : Math.round(actions * 1e6),
        dpa_micro: dpa === null ? null : Math.round(dpa * 1e6),
      });
      saisie = null;
      await charger();
    } catch (e) {
      message = String(e);
    }
  }

  async function supprimerSaisie(annee) {
    try {
      await api.supprimerExercice(isin, annee);
      await charger();
    } catch (e) {
      message = String(e);
    }
  }

  async function enregistrerNotes() {
    message = '';
    try {
      await api.enregistrerNotes(isin, notes.these || null, notes.avantages);
      message = 'Notes enregistrées.';
    } catch (e) {
      message = String(e);
    }
  }

  async function enregistrerProfil() {
    message = '';
    try {
      await api.enregistrerProfilSociete(isin, { ...editionProfil, source: 'manuel', maj: '' });
      editionProfil = null;
      await charger();
    } catch (e) {
      message = String(e);
    }
  }

  // Petites courbes : du plus ancien au plus récent exercice, points manquants sautés.
  const COURBES = [
    { titre: "Chiffre d'affaires", valeur: (e) => e.chiffre_affaires, format: (v, d) => `${millions(v)} M ${d}` },
    { titre: 'Bénéfice par action', valeur: (e) => e.bpa.valeur, format: (v, d) => unite(v, d) },
    { titre: 'Dividende par action', valeur: (e) => e.dpa_micro, format: (v, d) => unite(v, d) },
  ];
  function courbe(valeur) {
    const pts = [...f.exercices].reverse().map((e) => ({ annee: e.annee, v: valeur(e), devise: e.devise })).filter((p) => p.v !== null && p.v !== undefined);
    if (pts.length < 2) return null;
    const L = 160, Hc = 40, m = 4;
    const min = Math.min(...pts.map((p) => p.v)), max = Math.max(...pts.map((p) => p.v));
    const x = (i) => m + (i * (L - 2 * m)) / (pts.length - 1);
    const y = (v) => (max === min ? Hc / 2 : Hc - m - ((v - min) / (max - min)) * (Hc - 2 * m));
    return { L, Hc, pts, d: pts.map((p, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(p.v).toFixed(1)}`).join(''), x, y };
  }

  function eligibilite(e, plan) {
    if (!e || e.eligible === null) return 'inconnue';
    const t = plan === 'pea' ? (e.eligible ? 'probable' : 'non') : e.eligible ? 'déclarée' : 'non déclarée';
    return e.manuel ? `${e.eligible ? 'oui' : 'non'} (modifié à la main)` : t;
  }
</script>

<div class="fond-fiche" role="presentation" onclick={fermer}></div>
<section class="panneau-fiche" aria-label="Fiche de la valeur">
  <div class="tete-fiche">
    <div>
      <h2>{f?.nom ?? '…'}</h2>
      {#if f}
        <p class="discret">
          {f.mnemonique ?? f.symbole ?? ''}{#if f.referentiel} · {f.referentiel.place}{/if} · {f.isin}
        </p>
      {/if}
    </div>
    <button class="discret" onclick={fermer} aria-label="Fermer">✕</button>
  </div>

  {#if erreur}<p class="message alerte">{erreur}</p>{/if}
  {#if message}<p class="message attention">{message}</p>{/if}

  {#if f}
    <!-- Aperçu -->
    <div class="grille-3 apercu-fiche">
      <div class="carte">
        <span class="etiquette">Cours</span>
        {#if f.cours}
          <p><b>{unite(f.cours.cours_micro, f.cours.devise === 'EUR' ? '€' : f.cours.devise)}</b></p>
          <p class="petit discret">{f.cours.source}, {heure(f.cours.horodatage)}</p>
        {:else}
          <p class="discret">Cours inconnu.</p>
        {/if}
      </div>
      <div class="carte">
        <span class="etiquette">Éligibilité (indicative)</span>
        <p>PEA : {eligibilite(f.referentiel?.pea, 'pea')}<br />PEA-PME : {eligibilite(f.referentiel?.pea_pme, 'pme')}</p>
        <p class="petit discret">À vérifier auprès de votre courtier.</p>
      </div>
      <div class="carte">
        <span class="etiquette">Position détenue</span>
        {#each f.positions as p (p.enveloppe + p.symbole)}
          <p>
            {p.enveloppe === 'PEA_PME' ? 'PEA-PME' : 'PEA'} : {microVersTexte(p.quantite_micro)} titres, PRU {unite(p.pru_micro, '€')}
            {#if p.pv_cents !== null}<br />Plus ou moins-value : {euros(p.pv_cents)}{/if}
          </p>
        {:else}
          <p class="discret">Aucune.</p>
        {/each}
      </div>
    </div>

    {#if f.symbole}
      {#key f.symbole}<Graphique symbole={f.symbole} nom={f.nom} pru={f.positions[0]?.pru_micro ?? null} cle={f.isin} {outilsTrace} />{/key}
    {/if}

    <!-- Simulation d'un achat -->
    <div class="carte">
      <h3>Si j'achète…</h3>
      <div class="champs">
        <label>Enveloppe
          <select bind:value={achat.enveloppe}><option value="PEA">PEA</option><option value="PEA_PME">PEA-PME</option></select>
        </label>
        <label>Montant (€)<input inputmode="decimal" bind:value={achat.montant} /></label>
        <label>Financé par
          <select bind:value={achat.financement}>
            <option value="versement">un nouveau versement</option>
            <option value="liquidites">les liquidités de l'enveloppe</option>
          </select>
        </label>
      </div>
      <div class="actions"><button onclick={simuler}>Simuler</button></div>
      {#if erreurSimulation}<p class="message attention">{erreurSimulation}</p>{/if}
      {#if simulation}
        <p>
          <b>{simulation.actions} action{simulation.actions > 1 ? 's' : ''}</b> au cours de {unite(simulation.cours_micro, '€')}, soit
          {euros(simulation.cout_cents)}{#if simulation.reste_cents > 0} ; {euros(simulation.reste_cents)} non dépensés{/if}.
        </p>
        <p>
          Lignes : {simulation.nombre_lignes_avant} → {simulation.nombre_lignes_apres}. Plus grosse ligne :
          {pct(simulation.poids_max_avant_micro, 1)} → {pct(simulation.poids_max_apres_micro, 1)}.
        </p>
        <table class="petit">
          <thead><tr><th>Ligne</th><th class="nombre">Poids avant</th><th class="nombre">Poids après</th></tr></thead>
          <tbody>
            {#each simulation.poids as p (p.nom)}<tr><td>{p.nom}</td><td class="nombre">{pct(p.avant_micro, 1)}</td><td class="nombre">{pct(p.apres_micro, 1)}</td></tr>{/each}
          </tbody>
        </table>
        {#if simulation.capacite}
          <p class:negatif={simulation.capacite.depasse}>
            Capacité de versement restante : {euros(simulation.capacite.avant_cents)} → {euros(simulation.capacite.apres_cents)}{#if simulation.capacite.depasse} : ce versement dépasserait le plafond{/if}.
          </p>
        {:else}
          <p class="petit discret">Achat sur les liquidités : la capacité de versement ne change pas.</p>
        {/if}
        {#if simulation.criteres.length}
          <p class="petit"><b>Vos critères sur le portefeuille</b></p>
          <ul class="petit">
            {#each simulation.criteres as c (c.nom)}<li>{c.nom} : {ETAT_CRITERE[c.avant]} → {ETAT_CRITERE[c.apres]}</li>{/each}
          </ul>
        {/if}
        <p class="petit discret">Simulation au dernier cours connu : rien n'est enregistré dans votre portefeuille.</p>
      {/if}
    </div>

    <!-- Profil -->
    <div class="carte">
      <h3>Profil de la société</h3>
      {#if editionProfil}
        <div class="champs">
          <label>Secteur<input bind:value={editionProfil.secteur} /></label>
          <label>Industrie<input bind:value={editionProfil.industrie} /></label>
          <label>Pays du siège social<input bind:value={editionProfil.pays_siege} /></label>
          <label>Site web<input bind:value={editionProfil.site} placeholder="https://" /></label>
        </div>
        <div class="actions">
          <button class="principal" onclick={enregistrerProfil}>Enregistrer</button>
          <button onclick={() => (editionProfil = null)}>Annuler</button>
        </div>
      {:else}
        {#if f.profil}
          <p>
            {[f.profil.secteur, f.profil.industrie, f.profil.pays_siege].filter(Boolean).join(' · ') || '—'}
            {#if f.profil.site}<br /><a href={f.profil.site} onclick={(e) => ouvrirLien(e, f.profil.site)}>{f.profil.site}</a>{/if}
          </p>
          <p class="petit discret">{f.profil.source === 'manuel' ? 'Saisi' : 'Yahoo'}, le {dateFr(f.profil.maj)}</p>
        {:else}
          <p class="discret">Non renseigné.</p>
        {/if}
        <button class="lien" onclick={() => (editionProfil = { secteur: f.profil?.secteur ?? '', industrie: f.profil?.industrie ?? '', pays_siege: f.profil?.pays_siege ?? '', site: f.profil?.site ?? '' })}>Saisir ou corriger</button>
      {/if}
    </div>

    <!-- Fondamentaux -->
    <div class="carte">
      <h3>Données fondamentales</h3>
      {#if f.automatique.statut === 'indisponible'}
        <p class="message attention">
          Données automatiques indisponibles — vous pouvez les saisir. Les données déjà enregistrées sont conservées.
          <span class="petit">({f.automatique.message})</span>
        </p>
      {:else if f.automatique.statut === 'aucune'}
        <p class="message attention">Yahoo Finance n'a pas de données pour cette valeur — vous pouvez les saisir.</p>
      {:else if f.automatique.statut === 'sans_symbole'}
        <p class="message attention">Symbole de cotation inconnu : données automatiques indisponibles — vous pouvez les saisir.</p>
      {/if}
      <p class="petit discret">
        Chiffres bruts de Yahoo Finance (le dividende par action est à saisir), complétés ou corrigés par vos saisies, qui
        l'emportent toujours. Montants en millions de la devise de publication. Les ratios sont calculés par €scarcell à
        partir de ces chiffres.
        {#if f.automatique.derniere_tentative}Dernière récupération : {dateFr(f.automatique.derniere_tentative)}.{/if}
        {#if f.symbole}<button class="lien" onclick={actualiser} disabled={actualisation || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>{actualisation ? 'Actualisation…' : 'Actualiser'}</button>{/if}
      </p>

      {#if f.exercices.length}
        <div class="defilement">
          <table class="tableau-fondamentaux">
            <thead>
              <tr>
                <th></th>
                {#each f.exercices as e (e.annee)}
                  <th class="nombre">
                    {e.annee}
                    <br /><span class="badge">{e.source === 'manuel' ? 'Saisi' : e.source === 'mixte' ? 'Saisi + Yahoo' : `Yahoo, le ${dateFr(e.recupere_le)}`}</span>
                  </th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each CHAMPS as [cle, libelle] (cle)}
                <tr><td>{libelle}</td>{#each f.exercices as e (e.annee)}<td class="nombre">{millions(e[cle])}</td>{/each}</tr>
              {/each}
              <tr><td>Nombre d'actions (millions)</td>{#each f.exercices as e (e.annee)}<td class="nombre">{e.actions === null ? '—' : (e.actions / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 2 })}</td>{/each}</tr>
              <tr><td>Dividende par action</td>{#each f.exercices as e (e.annee)}<td class="nombre">{e.dpa_micro === null ? '—' : unite(e.dpa_micro, e.devise)}</td>{/each}</tr>
              <tr class="separation"><td title={AIDE.bpa}>Bénéfice par action ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.bpa, AIDE.bpa)}>{ratio(e.bpa, (v) => unite(v, e.devise))}</td>{/each}</tr>
              <tr><td title={AIDE.distribution}>Taux de distribution ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.taux_distribution, AIDE.distribution)}>{ratio(e.taux_distribution, (v) => pct(v, 1))}</td>{/each}</tr>
              <tr><td title={AIDE.marge_op}>Marge opérationnelle ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.marge_operationnelle, AIDE.marge_op)}>{ratio(e.marge_operationnelle, (v) => pct(v, 1))}</td>{/each}</tr>
              <tr><td title={AIDE.marge_nette}>Marge nette ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.marge_nette, AIDE.marge_nette)}>{ratio(e.marge_nette, (v) => pct(v, 1))}</td>{/each}</tr>
              <tr><td title={AIDE.dette_nette}>Dette nette ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre">{millions(e.dette_nette)}</td>{/each}</tr>
              <tr><td title={AIDE.dette_ebitda}>Dette nette / EBITDA ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.dette_nette_sur_ebitda, AIDE.dette_ebitda)}>{ratio(e.dette_nette_sur_ebitda, fois)}</td>{/each}</tr>
              <tr><td title={AIDE.gearing}>Gearing ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.gearing, AIDE.gearing)}>{ratio(e.gearing, (v) => pct(v, 0))}</td>{/each}</tr>
              <tr><td title={AIDE.roe}>ROE ⓘ</td>{#each f.exercices as e (e.annee)}<td class="nombre" title={titreRatio(e.roe, AIDE.roe)}>{ratio(e.roe, (v) => pct(v, 1))}</td>{/each}</tr>
              <tr>
                <td></td>
                {#each f.exercices as e (e.annee)}
                  <td class="nombre">
                    <button class="lien" onclick={() => nouvelleSaisie(e)}>{e.saisie ? 'Modifier' : 'Corriger'}</button>
                    {#if e.saisie}<button class="lien" onclick={() => supprimerSaisie(e.annee)}>Supprimer la saisie</button>{/if}
                  </td>
                {/each}
              </tr>
            </tbody>
          </table>
        </div>

        <div class="grille-3">
          <p title={titreRatio(f.per, AIDE.per)}>PER au cours actuel ⓘ : <b>{ratio(f.per, fois)}</b></p>
          <p title={titreRatio(f.rendement, AIDE.rendement)}>Rendement au cours actuel ⓘ : <b>{ratio(f.rendement, (v) => pct(v, 2))}</b></p>
          <p title={AIDE.dividende}>Dividende stable ou en hausse ⓘ : <b>{f.croissance.annees_dividende} exercice{f.croissance.annees_dividende > 1 ? 's' : ''}</b></p>
        </div>
        <div class="mini-courbes">
          {#each COURBES as { titre, valeur, format } (titre)}
            {@const c = courbe(valeur)}
            {#if c}
              {@const dernier = c.pts.at(-1)}
              <figure class="mini-courbe">
                <figcaption class="petit">{titre}</figcaption>
                <svg viewBox="0 0 {c.L} {c.Hc}" role="img" aria-label="{titre} de {c.pts[0].annee} à {dernier.annee}">
                  <path d={c.d} />
                  {#each c.pts as p, i (p.annee)}<circle cx={c.x(i)} cy={c.y(p.v)} r="2"><title>{p.annee} : {format(p.v, p.devise)}</title></circle>{/each}
                </svg>
                <span class="petit discret">{c.pts[0].annee} → {dernier.annee} : {format(dernier.v, dernier.devise)}</span>
              </figure>
            {/if}
          {/each}
        </div>
        <p title={AIDE.tcac}>
          Croissance annualisée ⓘ — chiffre d'affaires : {ratio(f.croissance.ca_3, (v) => pct(v, 1))} sur 3 ans, {ratio(f.croissance.ca_5, (v) => pct(v, 1))} sur 5 ans ;
          bénéfice par action : {ratio(f.croissance.bpa_3, (v) => pct(v, 1))}, {ratio(f.croissance.bpa_5, (v) => pct(v, 1))} ;
          dividende : {ratio(f.croissance.dpa_3, (v) => pct(v, 1))}, {ratio(f.croissance.dpa_5, (v) => pct(v, 1))}.
        </p>
        <p class="petit discret">« n. s. » : non significatif (perte, capitaux propres ou valeur de départ négatifs) ; « — » : donnée manquante. Survolez une valeur pour le détail.</p>
      {/if}

      {#if saisie}
        <div class="champs saisie-exercice">
          <label>Exercice<input inputmode="numeric" bind:value={saisie.annee} /></label>
          <label>Devise de publication<input bind:value={saisie.devise} maxlength="3" /></label>
          {#each CHAMPS as [cle, libelle] (cle)}
            <label>{libelle} (millions)<input inputmode="decimal" bind:value={saisie[cle]} /></label>
          {/each}
          <label>Nombre moyen d'actions (millions)<input inputmode="decimal" bind:value={saisie.actions} /></label>
          <label>Dividende par action<input inputmode="decimal" bind:value={saisie.dpa} /></label>
        </div>
        <div class="actions">
          <button class="principal" onclick={enregistrerExercice}>Enregistrer</button>
          <button onclick={() => (saisie = null)}>Annuler</button>
        </div>
      {:else}
        <button onclick={() => nouvelleSaisie()}>Saisir un exercice</button>
      {/if}
    </div>

    <!-- Notes -->
    <div class="carte">
      <h3>Mes notes</h3>
      <label class="bloc">Thèse, risques, avantage concurrentiel<textarea rows="5" bind:value={notes.these}></textarea></label>
      <p class="petit discret">Avantages concurrentiels (facultatif, à votre appréciation) :</p>
      <div class="cases-avantages">
        {#each AVANTAGES as [cle, libelle] (cle)}
          <label class="case"><input type="checkbox" value={cle} bind:group={notes.avantages} /> {libelle}</label>
        {/each}
      </div>
      <div class="actions"><button class="principal" onclick={enregistrerNotes}>Enregistrer les notes</button></div>
    </div>

    <p class="petit discret mention-fiche">€scarcell présente des données et des calculs. Ce n'est pas un conseil en investissement.</p>
  {/if}
</section>
