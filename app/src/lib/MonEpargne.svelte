<script>
  // Synthèse « Mon épargne » : des faits, chacun avec le critère qui le produit ; aucun conseil.
  import { onMount } from 'svelte';
  import { api } from './api.js';
  import { euros, pct, versCents } from './format.js';

  let s = $state(null);
  let erreur = $state(null);
  let editionObjectif = $state(null); // { methode, montant, mois }
  let editionVersements = $state(null); // { plan: 'pea' | 'pea_pme', versements, ouverture }
  let detail = $state(false);

  const METHODES = { montant: 'Montant fixe', revenu: 'Mois de revenu', depenses: 'Mois de dépenses' };

  async function charger() {
    try {
      s = await api.syntheseEpargne();
      erreur = null;
    } catch (e) {
      erreur = String(e);
    }
  }
  onMount(charger);

  async function enregistrer(modif) {
    try {
      await api.definirReglagesSynthese({ ...s.reglages, ...modif });
      editionObjectif = null;
      editionVersements = null;
      await charger();
    } catch (e) {
      erreur = String(e);
    }
  }

  function enregistrerObjectif() {
    const c = versCents(editionObjectif.montant);
    if (!c || c <= 0) return (erreur = 'Indiquez un montant en euros.');
    enregistrer({ methode: editionObjectif.methode, montant_cents: c, mois: Number(editionObjectif.mois) });
  }

  function enregistrerVersements() {
    const texte = editionVersements.versements.trim();
    const v = texte === '' ? null : versCents(texte);
    if (texte !== '' && (v === null || v < 0)) return (erreur = 'Indiquez un montant en euros.');
    const o = editionVersements.ouverture || null;
    enregistrer(
      editionVersements.plan === 'pea_pme'
        ? { pea_pme_versements_cents: v, pea_pme_ouverture: o }
        : { pea_versements_cents: v, pea_ouverture: o },
    );
  }

  async function corriger(t, modif) {
    try {
      const secteur = 'secteur' in modif ? modif.secteur : t.secteur_corrige ? t.secteur : null;
      const large = 'etf_large' in modif ? modif.etf_large : t.etf_large_corrige ? t.etf_large : null;
      await api.corrigerTitre(t.symbole, secteur, large);
      await charger();
    } catch (e) {
      erreur = String(e);
    }
  }

  const texteObjectif = (p) =>
    p.methode === 'montant' ? `l'objectif fixé` : `${p.mois} mois de ${p.methode === 'revenu' ? 'revenu' : 'dépenses'}`;
  const largeur = (micro) => `${Math.min(100, Math.max(0, micro / 1e4))}%`;
  const euroTexte = (cents) => (cents == null ? '' : (cents / 100).toFixed(2).replace('.', ','));
</script>

<section class="carte mon-epargne">
  <h3>Mon épargne</h3>
  {#if erreur}<p class="message alerte">{erreur}</p>{/if}
  {#if !s}
    <p class="discret">Chargement…</p>
  {:else}
    <div class="faits">
      <!-- Épargne de précaution -->
      <div class="fait">
        <span class="etiquette">Épargne de précaution</span>
        {#if editionObjectif}
          <div class="champs edition-objectif">
            <label>Méthode
              <select bind:value={editionObjectif.methode}>
                {#each Object.entries(METHODES) as [code, texte] (code)}<option value={code}>{texte}</option>{/each}
              </select>
            </label>
            <label>{editionObjectif.methode === 'montant' ? 'Montant (€)' : editionObjectif.methode === 'revenu' ? 'Revenu net mensuel (€)' : 'Dépenses mensuelles (€)'}
              <input inputmode="decimal" bind:value={editionObjectif.montant} />
            </label>
            {#if editionObjectif.methode !== 'montant'}
              <label>Nombre de mois
                <select bind:value={editionObjectif.mois}>{#each Array.from({ length: 12 }, (_, i) => i + 1) as n (n)}<option value={n}>{n}</option>{/each}</select>
              </label>
            {/if}
          </div>
          <p class="discret petit">Repères : 3 à 6 mois sont les valeurs les plus souvent citées, davantage pour un revenu irrégulier. Aucune méthode ne fait l'unanimité.</p>
          <div class="actions">
            <button class="principal" onclick={enregistrerObjectif}>Enregistrer</button>
            <button onclick={() => (editionObjectif = null)}>Annuler</button>
            {#if s.precaution}<button class="discret" onclick={() => enregistrer({ methode: null, montant_cents: null })}>Supprimer l'objectif</button>{/if}
          </div>
        {:else if s.precaution}
          <div class="jauge" title="Total des livrets / objectif"><div style:width={largeur(s.precaution.part_micro)}></div></div>
          <span>
            Livrets : <b>{pct(s.precaution.part_micro, 0)}</b> de {texteObjectif(s.precaution)}, soit {euros(s.precaution.objectif_cents)}
            ({euros(s.livrets_cents)} sur les livrets).
            <button class="lien" onclick={() => (editionObjectif = { methode: s.precaution.methode, montant: euroTexte(s.precaution.montant_cents), mois: s.precaution.mois })}>Modifier</button>
          </span>
        {:else}
          <span>{euros(s.livrets_cents)} sur les livrets. <button class="lien" onclick={() => (editionObjectif = { methode: 'revenu', montant: '', mois: 3 })}>Définir un objectif</button></span>
        {/if}
      </div>

      <!-- PEA : plafond de versements -->
      <div class="fait">
        <span class="etiquette">PEA</span>
        {#if editionVersements?.plan === 'pea'}
          <div class="champs edition-objectif">
            <label>Total versé depuis l'ouverture (€)<input inputmode="decimal" bind:value={editionVersements.versements} placeholder="vide : d'après les opérations" /></label>
            <label>Date d'ouverture<input type="date" bind:value={editionVersements.ouverture} /></label>
          </div>
          <div class="actions">
            <button class="principal" onclick={enregistrerVersements}>Enregistrer</button>
            <button onclick={() => (editionVersements = null)}>Annuler</button>
          </div>
        {:else if s.pea_versements_cents !== null}
          <div class="jauge" title="Versements / plafond légal de 150 000 €"><div style:width={largeur(s.pea_part_plafond_micro)}></div></div>
          <span>
            <b>{pct(s.pea_part_plafond_micro, 0)}</b> du plafond de versements ({euros(s.pea_plafond_cents)}), soit {euros(s.pea_versements_cents)}
            {s.pea_versements_source === 'saisie' ? '(montant saisi)' : "(d'après les opérations enregistrées)"}.
            <button class="lien" onclick={() => (editionVersements = { plan: 'pea', versements: s.reglages.pea_versements_cents === null ? '' : euroTexte(s.reglages.pea_versements_cents), ouverture: s.reglages.pea_ouverture ?? '' })}>Modifier</button>
          </span>
        {:else}
          <span>Total des versements inconnu (les exports de portefeuille ne le donnent pas). <button class="lien" onclick={() => (editionVersements = { plan: 'pea', versements: '', ouverture: s.reglages.pea_ouverture ?? '' })}>Le renseigner</button></span>
        {/if}
      </div>

      <!-- PEA-PME : versements et plafond commun de 225 000 € -->
      {#if s.pea_pme_detenu || editionVersements?.plan === 'pea_pme'}
        <div class="fait">
          <span class="etiquette">PEA-PME</span>
          {#if editionVersements?.plan === 'pea_pme'}
            <div class="champs edition-objectif">
              <label>Total versé depuis l'ouverture (€)<input inputmode="decimal" bind:value={editionVersements.versements} placeholder="vide : d'après les opérations" /></label>
              <label>Date d'ouverture<input type="date" bind:value={editionVersements.ouverture} /></label>
            </div>
            <div class="actions">
              <button class="principal" onclick={enregistrerVersements}>Enregistrer</button>
              <button onclick={() => (editionVersements = null)}>Annuler</button>
            </div>
          {:else}
            {@const total = (s.pea_versements_cents ?? 0) + (s.pea_pme_versements_cents ?? 0)}
            <div class="jauge" title="Versements PEA + PEA-PME / plafond commun de 225 000 €"><div style:width={largeur((total / s.plafond_cumul_cents) * 1e6)}></div></div>
            <span>
              {#if s.pea_pme_versements_cents !== null}
                {euros(s.pea_pme_versements_cents)} versés {s.pea_pme_versements_source === 'saisie' ? '(montant saisi)' : "(d'après les opérations enregistrées)"} ;
              {:else}
                Versements inconnus ;
              {/if}
              avec le PEA, <b>{euros(total)}</b> sur le plafond commun de {euros(s.plafond_cumul_cents)}.
              Encore possible : {euros(s.reste_pme_cents)} sur le PEA-PME, {euros(s.reste_pea_cents)} sur le PEA.
              <button class="lien" onclick={() => (editionVersements = { plan: 'pea_pme', versements: s.reglages.pea_pme_versements_cents === null ? '' : euroTexte(s.reglages.pea_pme_versements_cents), ouverture: s.reglages.pea_pme_ouverture ?? '' })}>{s.pea_pme_versements_cents === null ? 'Renseigner' : 'Modifier'}</button>
            </span>
          {/if}
        </div>
      {/if}

      <!-- Livrets : répartition par taux -->
      <div class="fait">
        <span class="etiquette">Livrets</span>
        {#if s.livrets_detenus === 0}
          <span class="discret">Aucun livret enregistré.</span>
        {:else if s.deplacements.length === 0}
          <span><b>Répartition par taux respectée</b> : aucun euro sur un livret moins rémunéré alors qu'un livret détenu mieux rémunéré a de la place.</span>
        {:else}
          <span>
            {#each s.deplacements as dep, i (i)}
              {euros(dep.montant_cents)} sur le {dep.de} ({pct(dep.taux_de_micro)}) alors que le {dep.vers} ({pct(dep.taux_vers_micro)}) a de la place.{' '}
            {/each}
          </span>
        {/if}
      </div>

      {#if s.diversification}
        {@const d = s.diversification}
        <!-- Composition -->
        <div class="fait">
          <span class="etiquette">Composition du PEA</span>
          <span>ETF : <b>{pct(d.part_etf_micro, 0)}</b> · actions : <b>{pct(1e6 - d.part_etf_micro, 0)}</b> de la valeur ({euros(s.pea_valeur_cents)}).</span>
        </div>

        <!-- Diversification -->
        <div class="fait">
          <span class="etiquette">Diversification</span>
          <span>
            <span class="badge {d.diversifie ? 'positif' : 'attention'}">{d.diversifie ? 'Diversifié' : 'Concentré'}</span>
            {d.lignes} ligne{d.lignes > 1 ? 's' : ''} ; {d.actions} action{d.actions > 1 ? 's' : ''} sur {d.secteurs} secteur{d.secteurs > 1 ? 's' : ''}{d.secteurs_inconnus ? ` (+ ${d.secteurs_inconnus} au secteur inconnu)` : ''} ;
            plus grosse ligne : {d.plus_grosse_ligne}, {pct(d.poids_max_micro, 0)} ; {pct(d.part_etf_large_micro, 0)} en ETF larges.
          </span>
          <span class="discret petit regle">
            Règle : diversifié si au moins {pct(s.reglages.seuil_part_etf_large_micro, 0)} de la valeur est en ETF larges, ou si le PEA compte au moins
            {s.reglages.seuil_actions_min} actions sur au moins {s.reglages.seuil_secteurs_min} secteurs, sans ligne au-dessus de {pct(s.reglages.seuil_poids_max_micro, 0)}
            {d.condition === 1 ? '(première condition remplie)' : d.condition === 2 ? '(seconde condition remplie)' : '(aucune condition remplie)'}. Seuils modifiables dans Paramètres.
            <button class="lien" onclick={() => (detail = !detail)}>{detail ? 'Masquer' : 'Voir'} les lignes et corriger</button>
          </span>
        </div>
        {#if detail}
          <div class="defilement">
            <table>
              <thead><tr><th>Titre</th><th class="nombre">Poids</th><th>Type</th><th>ETF large</th><th>Secteur</th></tr></thead>
              <tbody>
                {#each s.titres as t (t.symbole)}
                  <tr>
                    <td class="titre-import">{t.nom}<div class="discret petit">{t.symbole}</div></td>
                    <td class="nombre">{pct(t.poids_micro, 0)}</td>
                    <td>{t.type}{#if t.type_deduit}<div class="discret petit">déduit du nom</div>{/if}</td>
                    <td>
                      {#if t.type === 'ETF'}
                        <input type="checkbox" checked={t.etf_large} onchange={(e) => corriger(t, { etf_large: e.currentTarget.checked })} aria-label="ETF large" />
                        {#if t.etf_large_corrige}<button class="lien petit" onclick={() => corriger(t, { etf_large: null })}>auto</button>{/if}
                      {:else}—{/if}
                    </td>
                    <td>
                      {#if t.type === 'Action'}
                        <input class="secteur" value={t.secteur ?? ''} placeholder="inconnu" onchange={(e) => corriger(t, { secteur: e.currentTarget.value.trim() || null })} />
                        {#if t.secteur_corrige}<button class="lien petit" onclick={() => corriger(t, { secteur: null })}>source</button>{/if}
                      {:else}—{/if}
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
          <p class="discret petit">
            ETF large détecté d'après le nom ({s.mots_etf_large.join(', ')}). Secteur : profil Yahoo Finance, récupéré en actualisant les cours.
            Une correction n'est jamais écrasée.
          </p>
        {/if}
      {/if}
    </div>
    <p class="discret petit">Calculé localement par €scarcell, aucune donnée transmise. Des faits, pas des conseils.</p>
  {/if}
</section>
