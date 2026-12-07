<script>
  // Répartition du PEA par axe et rééquilibrage vers une allocation cible. Calcul d'aide à la décision :
  // aucun ordre n'est transmis.
  import { untrack } from 'svelte';
  import { api } from './api.js';
  import Donut from './Donut.svelte';
  import Courtier from './Courtier.svelte';
  import ExpositionIndice from './ExpositionIndice.svelte';
  import { euros, pct, versCents, pctVersMicro } from './format.js';

  // pf : portefeuille ; la répartition est recalculée à chaque mise à jour.
  let { pf, enveloppe = 'PEA' } = $props();

  // Couleurs du thème (app.css) : lisibles en clair comme en sombre.
  const PALETTE = [1, 2, 3, 4, 5, 6, 7].map((i) => `var(--serie-${i})`);
  const RESERVES = ['Inconnu', 'Non ventilé'];

  let r = $state(null);
  let erreur = $state(null);
  let axe = $state('classe');
  let demande = 0;

  // Allocation cible en cours de saisie (axe affiché) : [{ categorie, texte }]
  let cible = $state([]);
  let nouvelle = $state('');
  let tolerance = $state('5');
  let messageCible = $state(null);

  let montant = $state('');
  let avecVentes = $state(false);
  let proposition = $state(null);
  let erreurProposition = $state(null);

  let ventilee = $state(null); // { symbole, nom, lignes: [{ categorie, texte }] }
  let guidee = $state(null); // ETF en saisie guidée (0.8) : { symbole, nom }

  const nombre = (micro, d = 2) => (micro / 1e4).toLocaleString('fr-FR', { maximumFractionDigits: d });
  const points = (micro) => `${micro > 0 ? '+' : ''}${nombre(micro, 1)} pt${Math.abs(micro) >= 20000 ? 's' : ''}`;

  async function charger() {
    const n = ++demande;
    try {
      const d = await api.repartitionPea(enveloppe);
      if (n !== demande) return;
      const premier = !r;
      r = d;
      erreur = null;
      if (premier) axe = d.reglages.axe;
      untrack(preparerCible);
    } catch (e) {
      if (n === demande) erreur = String(e);
    }
  }

  $effect(() => {
    pf;
    untrack(charger);
  });

  const axeCourant = $derived(r?.axes.find((a) => a.axe === axe) ?? null);
  const parts = $derived(
    (axeCourant?.categories ?? []).map((c, i) => ({
      cle: c.cle,
      libelle: c.libelle,
      montant_cents: c.valeur_cents,
      couleur: RESERVES.includes(c.cle) ? 'var(--serie-reserve)' : PALETTE[i % PALETTE.length],
    })),
  );
  const totalCible = $derived(cible.reduce((s, c) => s + (pctVersMicro(c.texte) ?? 0), 0));
  const ecarts = $derived(r && r.reglages.axe === axe ? r.ecarts : null);
  const ventilable = $derived(axe === 'secteur' || axe === 'pays');

  // Lignes de la cible : celles enregistrées ; sans cible, les catégories détenues (hors « Inconnu » et
  // « Non ventilé »).
  function preparerCible() {
    if (!r) return;
    const existante = r.reglages.cibles.find((c) => c.axe === axe);
    cible = existante
      ? existante.parts.map((p) => ({ cle: cleUnique(), categorie: p.categorie, texte: nombre(p.part_micro, 4) }))
      : categoriesDetenues().map((c) => ({ cle: cleUnique(), categorie: c, texte: '' }));
    tolerance = nombre(r.reglages.tolerance_micro, 2);
  }

  let compteur = 0;
  const cleUnique = () => ++compteur;
  const categoriesDetenues = () => (axeCourant?.categories ?? []).filter((c) => !RESERVES.includes(c.cle)).map((c) => c.cle);

  function ajouterDetenues() {
    const manquantes = categoriesDetenues().filter((c) => !cible.some((l) => l.categorie === c));
    cible = [...cible, ...manquantes.map((c) => ({ cle: cleUnique(), categorie: c, texte: '' }))];
  }

  function retirerLigne(cle) {
    cible = cible.filter((l) => l.cle !== cle);
  }

  function libelle(cle) {
    return axeCourant?.categories.find((c) => c.cle === cle)?.libelle ?? cle;
  }

  function choisirAxe(a) {
    axe = a;
    ventilee = null;
    messageCible = null;
    proposition = null;
    erreurProposition = null;
    preparerCible();
  }

  function ajouterCategorie() {
    const c = nouvelle.trim();
    if (!c) return;
    if (RESERVES.some((x) => x.toLowerCase() === c.toLowerCase())) return (messageCible = `« ${c} » est réservé à ce qui n'est pas classé.`);
    if (cible.some((l) => l.categorie.toLowerCase() === c.toLowerCase())) return (messageCible = `« ${c} » est déjà dans la liste.`);
    cible = [...cible, { cle: cleUnique(), categorie: c, texte: '' }];
    nouvelle = '';
  }

  function reglages(cibleAxe) {
    const t = pctVersMicro(tolerance);
    if (t === null) throw new Error('Tolérance : indiquez un nombre de points.');
    const cibles = r.reglages.cibles.filter((c) => c.axe !== axe);
    if (cibleAxe) cibles.push({ axe, parts: cibleAxe });
    return { axe, cibles, tolerance_micro: t, masquer_non_classes: r.reglages.masquer_non_classes };
  }

  async function enregistrerCible(vider = false) {
    try {
      let partsCible = [];
      if (!vider) {
        for (const l of cible) {
          if (l.texte.trim() === '') continue;
          const m = pctVersMicro(l.texte);
          if (m === null) throw new Error(`Part de « ${libelle(l.categorie) || '?'} » : indiquez un pourcentage.`);
          partsCible.push({ categorie: l.categorie, part_micro: m });
        }
      }
      await api.definirReglagesRepartition(reglages(partsCible), enveloppe);
      messageCible = vider ? 'Cible supprimée.' : 'Cible enregistrée.';
      await charger();
      if (vider) preparerCible();
    } catch (e) {
      messageCible = String(e?.message ?? e);
    }
  }

  async function proposer() {
    proposition = null;
    erreurProposition = null;
    const m = versCents(montant || '0');
    if (m === null || m < 0) return (erreurProposition = 'Indiquez le montant à investir, en euros (0 pour un arbitrage seul).');
    try {
      // La tolérance saisie sert au calcul : on l'enregistre d'abord (la formule de frais a son propre bouton).
      const existante = r.reglages.cibles.find((c) => c.axe === axe);
      await api.definirReglagesRepartition(reglages(existante?.parts ?? null), enveloppe);
      proposition = await api.proposerReequilibrage(m, avecVentes, enveloppe);
      await charger();
    } catch (e) {
      erreurProposition = String(e?.message ?? e);
    }
  }

  // Masque ou réaffiche « Inconnu » et « Non ventilé » sur l'axe affiché.
  async function masquerNonClasses(masquer) {
    try {
      const autres = r.reglages.masquer_non_classes.filter((a) => a !== axe);
      const existante = r.reglages.cibles.find((c) => c.axe === axe);
      const reg = { ...reglages(existante?.parts ?? null), axe: r.reglages.axe, masquer_non_classes: masquer ? [...autres, axe] : autres };
      await api.definirReglagesRepartition(reg, enveloppe);
      await charger();
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }

  function ventiler(etf, libre = false) {
    if (etf.guidee && !libre) {
      ventilee = null;
      guidee = { symbole: etf.symbole, nom: etf.nom };
      return;
    }
    guidee = null;
    const v = etf[axe] ?? [];
    ventilee = {
      symbole: etf.symbole,
      nom: etf.nom,
      lignes: v.length ? v.map((p) => ({ categorie: p.categorie, texte: nombre(p.part_micro, 4) })) : [{ categorie: '', texte: '' }],
    };
  }

  async function enregistrerVentilation(vider = false) {
    try {
      const lignes = vider
        ? []
        : ventilee.lignes
            .filter((l) => l.categorie.trim() || l.texte.trim())
            .map((l) => {
              const m = pctVersMicro(l.texte);
              if (m === null) throw new Error(`Part de « ${l.categorie || '?'} » : indiquez un pourcentage.`);
              return { categorie: l.categorie, part_micro: m };
            });
      await api.definirVentilation(ventilee.symbole, axe, lignes);
      ventilee = null;
      await charger();
    } catch (e) {
      erreur = String(e?.message ?? e);
    }
  }
</script>

<section class="carte repartition">
  <h2>Répartition et rééquilibrage</h2>
  {#if erreur}<p class="erreur">{erreur}</p>{/if}

  {#if r}
    <div class="segments">
      {#each r.axes as a (a.axe)}
        <button class:actif={axe === a.axe} onclick={() => choisirAxe(a.axe)}>{a.libelle}</button>
      {/each}
    </div>

    <div class="repartition-vue">
      <Donut titre={axeCourant?.libelle ?? ''} {parts} />
      <table class="table-repartition">
        <thead><tr><th>Catégorie</th><th>Valeur</th><th>Part</th></tr></thead>
        <tbody>
          {#each axeCourant?.categories ?? [] as c (c.cle)}
            <tr class:discret={RESERVES.includes(c.cle)}>
              <td>
                {c.libelle}
                {#if ventilable && RESERVES.includes(c.cle)}
                  <button class="lien petit" title="Masquer « Inconnu » et « Non ventilé » : parts calculées sur le reste" onclick={() => masquerNonClasses(true)}>✕</button>
                {/if}
              </td>
              <td class="nombre">{euros(c.valeur_cents)}</td>
              <td class="nombre">{pct(c.part_micro, 1)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    {#if ventilable && r.reglages.masquer_non_classes.includes(axe)}
      <p class="petit discret">« Inconnu » et « Non ventilé » sont masqués : parts calculées sur la partie classée. <button class="lien petit" onclick={() => masquerNonClasses(false)}>Les afficher</button></p>
    {/if}
    {#if axe === 'secteur'}
      <p class="petit discret">Secteur des actions d'après Yahoo Finance (corrigeable dans « Mon épargne », sur le tableau de bord). Un ETF n'a pas de secteur unique : ventilez-le ci-dessous, sinon il est compté « non ventilé ».</p>
    {:else if axe === 'pays'}
      <p class="petit discret">Pays des actions d'après l'ISIN ou la place de cotation (corrigeable en modifiant la ligne). Un ETF n'a pas de pays unique : ventilez-le ci-dessous, sinon il est compté « non ventilé ».</p>
    {/if}

    {#if ventilable && r.etfs.length}
      <h3>Ventilation des ETF ({axe === 'secteur' ? 'secteurs' : 'pays'})</h3>
      <ul class="liste-etf">
        {#each r.etfs as etf (etf.symbole)}
          <li>
            <span>{etf.nom}</span>
            <span class="petit discret">{etf[axe].length ? etf[axe].map((p) => `${p.categorie} ${nombre(p.part_micro, 1)} %`).join(', ') : 'non ventilé'}</span>
            {#if etf.source}
              <span class="petit discret">{etf.source}{#if etf.date}, données du {etf.date.split('-').reverse().join('/')}{/if}</span>
            {/if}
            {#if etf.ancienne}<span class="petit attention">exposition de plus de 6 mois : pensez à la mettre à jour</span>{/if}
            <button class="lien petit" onclick={() => ventiler(etf)}>{etf.guidee ? 'Saisie guidée…' : 'Ventiler…'}</button>
          </li>
        {/each}
      </ul>
      {#if guidee}
        {#key guidee.symbole}
          <ExpositionIndice
            symbole={guidee.symbole}
            nom={guidee.nom}
            onfini={charger}
            onlibre={() => { const e = r.etfs.find((x) => x.symbole === guidee.symbole); if (e) ventiler(e, true); }}
          />
        {/key}
        <button class="discret petit" onclick={() => (guidee = null)}>Fermer</button>
      {/if}
      {#if ventilee}
        <div class="ventilation">
          <p><strong>{ventilee.nom}</strong> : parts d'après la fiche de l'ETF. Le reste jusqu'à 100 % est compté « non ventilé ».</p>
          {#each ventilee.lignes as l, i}
            <div class="ligne-part">
              <input bind:value={l.categorie} placeholder={axe === 'pays' ? 'États-Unis' : 'Technologie'} list="categories-{axe}" />
              <input class="pct" bind:value={l.texte} inputmode="decimal" placeholder="%" />
              <button class="lien petit" onclick={() => (ventilee.lignes = ventilee.lignes.filter((_, j) => j !== i))}>✕</button>
            </div>
          {/each}
          <datalist id="categories-{axe}">
            {#each (axeCourant?.categories ?? []).filter((c) => !RESERVES.includes(c.cle)) as c}<option value={c.cle}></option>{/each}
          </datalist>
          <div class="boutons">
            <button onclick={() => (ventilee.lignes = [...ventilee.lignes, { categorie: '', texte: '' }])}>Ajouter une part</button>
            <button class="principal" onclick={() => enregistrerVentilation()}>Enregistrer</button>
            <button onclick={() => enregistrerVentilation(true)}>Effacer</button>
            <button class="discret" onclick={() => (ventilee = null)}>Annuler</button>
          </div>
        </div>
      {/if}
    {/if}

    {#if axeCourant?.reequilibrable}
      <h3>Allocation cible</h3>
      <p class="petit discret">Parts visées sur cet axe ; le total doit faire 100 %. Une catégorie détenue mais absente de la cible est visée à 0 %. ✕ retire une catégorie de la cible.</p>
      <table class="table-cible">
        <thead><tr><th>Catégorie</th><th>Cible (%)</th>{#if ecarts}<th>Actuel</th><th>Écart</th><th></th>{/if}<th></th></tr></thead>
        <tbody>
          {#each cible as l (l.cle)}
            {@const e = ecarts?.find((x) => x.cle === l.categorie)}
            <tr>
              <td>
                {#if ventilable}
                  <input class="categorie" bind:value={l.categorie} list="cible-{axe}" placeholder="Catégorie" />
                {:else}
                  {libelle(l.categorie)}
                {/if}
              </td>
              <td><input class="pct" bind:value={l.texte} inputmode="decimal" placeholder="0" /></td>
              {#if ecarts}
                <td class="nombre">{e ? pct(e.part_micro, 1) : '—'}</td>
                <td class="nombre">{e ? points(e.ecart_micro) : '—'}</td>
                <td>{#if e?.hors_tolerance}<span class="badge attention">hors tolérance</span>{/if}</td>
              {/if}
              <td><button class="lien petit" title="Retirer cette catégorie de la cible" onclick={() => retirerLigne(l.cle)}>✕</button></td>
            </tr>
          {/each}
          {#each (ecarts ?? []).filter((x) => !cible.some((l) => l.categorie === x.cle)) as e (e.cle)}
            <tr class="discret">
              <td>{e.libelle}</td><td>non visé</td>
              <td class="nombre">{pct(e.part_micro, 1)}</td>
              <td class="nombre">{points(e.ecart_micro)}</td>
              <td>{#if e.hors_tolerance}<span class="badge attention">hors tolérance</span>{/if}</td>
              <td></td>
            </tr>
          {/each}
        </tbody>
        <tfoot><tr><th>Total</th><th class={totalCible === 1e6 ? 'positif' : 'negatif'}>{nombre(totalCible, 2)} %</th></tr></tfoot>
      </table>
      <datalist id="cible-{axe}">
        {#each categoriesDetenues() as c}<option value={c}></option>{/each}
      </datalist>
      <div class="ligne-part">
        {#if ventilable}
          <input bind:value={nouvelle} placeholder="Autre catégorie (ex. Santé)" list="cible-{axe}" onkeydown={(e) => e.key === 'Enter' && ajouterCategorie()} />
          <button onclick={ajouterCategorie}>Ajouter</button>
        {/if}
        {#if categoriesDetenues().some((c) => !cible.some((l) => l.categorie === c))}
          <button onclick={ajouterDetenues}>Ajouter les catégories détenues</button>
        {/if}
      </div>
      <p class="petit discret">« Inconnu » et « Non ventilé » ne font jamais partie de la cible : les parts et les écarts se calculent sur la partie classée, et un ETF non ventilé n'est ni acheté ni vendu pour le rééquilibrage.</p>
      <div class="grille-retrait">
        <label>Tolérance (points) <input bind:value={tolerance} inputmode="decimal" /></label>
      </div>
      <div class="boutons">
        <button class="principal" onclick={() => enregistrerCible()}>Enregistrer la cible</button>
        {#if r.reglages.cibles.some((c) => c.axe === axe)}<button onclick={() => enregistrerCible(true)}>Supprimer la cible</button>{/if}
      </div>
      {#if messageCible}<p class="petit">{messageCible}</p>{/if}

      <Courtier {enveloppe} onchange={() => (proposition = null)} />

      {#if r.reglages.cibles.some((c) => c.axe === axe)}
        <h3>Prochain versement</h3>
        <div class="grille-retrait">
          <label>Montant à investir (€) <input bind:value={montant} inputmode="decimal" placeholder="1 000" /></label>
          <label class="case"><input type="checkbox" bind:checked={avecVentes} /> Proposer aussi des ventes (arbitrages)</label>
        </div>
        <button class="principal" onclick={proposer}>Proposer</button>
        {#if erreurProposition}<p class="erreur">{erreurProposition}</p>{/if}

        {#if proposition}
          {#if proposition.ordres.length}
            <table class="table-ordres">
              <thead><tr><th>Ordre</th><th>Titre</th><th>Quantité</th><th>Cours</th><th>Montant</th><th>Frais estimés</th></tr></thead>
              <tbody>
                {#each proposition.ordres as o (o.symbole)}
                  <tr>
                    <td><span class="badge {o.quantite > 0 ? 'positif' : 'negatif'}">{o.quantite > 0 ? 'Acheter' : 'Vendre'}</span></td>
                    <td>{o.nom}</td>
                    <td class="nombre">{Math.abs(o.quantite)}</td>
                    <td class="nombre">{euros(o.prix_cents)}</td>
                    <td class="nombre">{euros(o.montant_cents)}</td>
                    <td class="nombre">{euros(o.frais_cents)}{#if proposition.ordre_gratuit?.symbole === o.symbole}<span class="petit discret"> (0 € en 1er ordre du mois)</span>{/if}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
            <p class="petit">
              Achats {euros(proposition.achats_cents)}{proposition.ventes_cents ? ` · ventes ${euros(proposition.ventes_cents)}` : ''} · frais {euros(proposition.frais_cents)} · non investi {euros(proposition.reste_cents)}
            </p>
          {:else}
            <p>Aucun ordre ne rapproche le plan de la cible avec ce montant (titres trop chers, ou cible déjà atteinte).</p>
          {/if}

          <table class="table-cible">
            <thead><tr><th>Catégorie</th><th>Cible</th><th>Avant</th><th>Après</th></tr></thead>
            <tbody>
              {#each proposition.ecarts_apres as e (e.cle)}
                {@const av = proposition.ecarts_avant.find((x) => x.cle === e.cle)}
                <tr>
                  <td>{e.libelle}</td>
                  <td class="nombre">{pct(e.cible_micro, 1)}</td>
                  <td class="nombre">{av ? pct(av.part_micro, 1) : '—'}</td>
                  <td class="nombre">{pct(e.part_micro, 1)} {#if e.hors_tolerance}<span class="badge attention">hors tolérance</span>{/if}</td>
                </tr>
              {/each}
            </tbody>
          </table>

          <ul class="petit notes-retrait">
            <li>Frais estimés avec la formule « {proposition.formule} » (section « Mon courtier »), plafond légal du PEA compris.</li>
            {#if proposition.ordre_gratuit}
              <li>Si vous passez en premier ce mois-ci l'ordre sur {proposition.ordre_gratuit.nom}, ses frais ({euros(proposition.ordre_gratuit.economie_cents)}) sont offerts : les totaux ci-dessus ne le comptent pas.</li>
            {/if}
            {#if proposition.exclus_minimum.length}
              <li class="attention">Pas d'ordre sur {proposition.exclus_minimum.join(', ')} : il n'atteindrait pas le montant minimal d'un ordre chez votre courtier.</li>
            {/if}
            {#if proposition.sans_titre.length}
              <li class="attention">Aucune ligne détenue pour : {proposition.sans_titre.join(', ')}. Choisissez vous-même un titre et ajoutez-le au PEA.</li>
            {/if}
            {#if proposition.depasse_plafond}
              <li class="attention">Ce versement ferait dépasser le plafond de versements (PEA : 150 000 € ; PEA et PEA-PME ensemble : 225 000 €).</li>
            {/if}
            {#if avecVentes}
              <li>Une vente dans le PEA, sans retrait, n'est pas imposée. En revanche, un retrait avant 5 ans entraîne la clôture du plan.</li>
            {/if}
            <li>Méthode : titre par titre, l'achat (ou la vente) qui réduit le plus l'écart à la cible, en nombres entiers de titres, au dernier cours connu, frais estimés inclus.</li>
            <li><strong>Calcul d'aide à la décision, pas un conseil en investissement.</strong> Aucun ordre n'est transmis ; vérifiez le cours au moment de passer l'ordre.</li>
          </ul>
        {/if}
      {/if}
    {:else if axe === 'enveloppe'}
      <p class="petit discret">Le rééquilibrage porte sur les axes du PEA (classe d'actifs, secteur, pays, ligne). Pour les livrets, voir « Mon épargne » sur le tableau de bord.</p>
    {/if}
  {/if}
</section>
