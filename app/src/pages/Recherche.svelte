<script>
  import { demo, INDISPONIBLE } from '../lib/demo.svelte.js';
  import { tableauPrioritaire } from '../lib/tableauPrioritaire.js';
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api } from '../lib/api.js';
  import FicheValeur from '../lib/FicheValeur.svelte';
  import SuiviCriteres from '../lib/SuiviCriteres.svelte';
  import { navigation } from '../lib/navigation.svelte.js';

  // Référentiel des valeurs cotées sur Euronext : recherche locale (hors ligne), éligibilité indicative.
  let etat = $state(null);
  let requete = $state('');
  // « Voir tout dans Analyse des actions » depuis la recherche globale : la recherche est reprise ici.
  $effect(() => {
    if (navigation.requeteAnalyse === null) return;
    requete = navigation.requeteAnalyse;
    navigation.requeteAnalyse = null;
  });
  let resultats = $state([]);
  let erreur = $state('');
  let bilan = $state(null);
  let enCours = $state(false);
  let edition = $state(null); // { isin, plan }
  let fiche = $state(null); // ISIN de la fiche ouverte
  let suivies = $state([]); // ISIN ajoutés à la liste de surveillance pendant la visite
  let versionSuivi = $state(0); // recharge le tableau de suivi après un ajout

  async function suivre(v) {
    try {
      await api.ajouterSurveillance(v.isin, v.mic);
      suivies = [...suivies, v.isin];
      versionSuivi++;
    } catch (e) {
      erreur = String(e);
    }
  }

  const dateFr = (iso) => (iso ? iso.split('-').reverse().join('/') : '');

  onMount(async () => {
    try {
      etat = await api.etatReferentiel();
    } catch (e) {
      erreur = String(e);
    }
  });

  // Recherche après 300 ms sans frappe ; seule la réponse à la dernière demande est affichée.
  let numero = 0;
  let minuterie;
  $effect(() => {
    const q = requete;
    clearTimeout(minuterie);
    const n = ++numero;
    if (!q.trim()) {
      resultats = [];
      return;
    }
    minuterie = setTimeout(async () => {
      try {
        const r = await api.rechercherValeurs(q);
        if (n === numero) resultats = r;
      } catch (e) {
        if (n === numero) erreur = String(e);
      }
    }, 300);
  });

  async function relancer() {
    const q = requete;
    if (q.trim()) resultats = await api.rechercherValeurs(q);
  }

  // Liste Euronext des sociétés déclarées éligibles au PEA-PME (classeur Excel de euronext.com/pea-pme).
  let messagePme = $state('');
  async function importerPme() {
    const chemin = await open({
      multiple: false,
      filters: [
        { name: 'Liste PEA-PME (Excel)', extensions: ['xlsx', 'xls', 'csv'] },
        { name: 'Tous les fichiers', extensions: ['*'] },
      ],
    });
    if (!chemin) return;
    erreur = '';
    messagePme = '';
    try {
      const r = await api.importerListePeaPme(chemin);
      etat = r.etat;
      messagePme = `Liste PEA-PME importée : ${r.nombre} sociétés, dont ${r.dans_referentiel} dans votre liste des valeurs.`;
      await relancer();
    } catch (e) {
      erreur = String(e);
    }
  }

  async function importer() {
    const chemin = await open({
      multiple: false,
      filters: [
        { name: "Liste des actions d'Euronext", extensions: ['csv'] },
        { name: 'Tous les fichiers', extensions: ['*'] },
      ],
    });
    if (!chemin) return;
    erreur = '';
    bilan = null;
    enCours = true;
    try {
      bilan = await api.importerReferentiel(chemin);
      etat = bilan.etat;
      await relancer();
    } catch (e) {
      erreur = String(e);
    } finally {
      enCours = false;
    }
  }

  async function telecharger() {
    erreur = '';
    bilan = null;
    enCours = true;
    try {
      bilan = await api.telechargerReferentiel();
      etat = bilan.etat;
      await relancer();
    } catch (e) {
      erreur = String(e);
    } finally {
      enCours = false;
    }
  }

  function texte(e, plan) {
    if (e.eligible === null) return 'inconnue';
    if (e.manuel) return e.eligible ? 'oui (modifié à la main)' : 'non (modifié à la main)';
    if (plan === 'pea') return e.eligible ? 'probable' : 'non';
    return e.eligible ? 'déclarée' : 'non déclarée';
  }

  async function forcer(isin, plan, valeur) {
    edition = null;
    try {
      await api.forcerEligibilite(isin, plan, valeur);
      await relancer();
    } catch (e) {
      erreur = String(e);
    }
  }

  const s = (n) => (n > 1 ? 's' : '');
</script>

<h1>Analyse des actions</h1>

{#if erreur}<p class="message alerte">{erreur}</p>{/if}

{#if bilan}
  <p class="message ok">
    Référentiel mis à jour : {bilan.ajoutees} valeur{s(bilan.ajoutees)} ajoutée{s(bilan.ajoutees)},
    {bilan.modifiees} modifiée{s(bilan.modifiees)}, {bilan.disparues} disparue{s(bilan.disparues)}{#if bilan.reapparues}, {bilan.reapparues} de retour{/if}.
    Lignes ignorées : {bilan.hors_euro} cotée{s(bilan.hors_euro)} dans une autre devise que l'euro, {bilan.hors_perimetre} sur un marché secondaire
    (Euronext Global Equity Market, EuroTLX, Trading After Hours){#if bilan.isin_invalides}, {bilan.isin_invalides} ISIN invalide{s(bilan.isin_invalides)}{/if}.
  </p>
{/if}

{#if etat && etat.nombre === 0}
  <div class="carte">
    <h3>Liste des valeurs d'Euronext</h3>
    <p>
      La recherche se fait sur une liste locale des actions cotées sur Euronext, consultable hors ligne. €scarcell la
      télécharge sur live.euronext.com quand vous le demandez, sans transmettre aucune donnée personnelle.
    </p>
    <div class="actions">
      <button class="principal" onclick={telecharger} disabled={enCours || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>{enCours ? 'Téléchargement…' : 'Télécharger la liste'}</button>
      <button onclick={importer} disabled={enCours}>Importer un fichier…</button>
    </div>
    <p class="petit discret">
      Sans connexion, ou si Euronext refuse l'accès : sur live.euronext.com, ouvrez Actions → Toutes les actions,
      téléchargez la liste au format CSV et importez le fichier. La liste n'est jamais incluse dans €scarcell.
    </p>
  </div>
{:else if etat}
  {#if etat.a_mettre_a_jour}
    <p class="message attention">
      La liste des valeurs date du {dateFr(etat.importe_le)}, il y a plus de 30 jours.
      <button class="lien" onclick={telecharger} disabled={enCours || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>La mettre à jour</button>
    </p>
  {/if}
  <div class="carte">
    <label class="recherche-valeurs">
      Nom, mnémonique ou ISIN
      <input type="search" bind:value={requete} placeholder="Ex. : Air Liquide, AI, FR0000120073" autocomplete="off" />
    </label>

    {#if resultats.length}
      <div class="defilement"><table class="tableau-recherche" use:tableauPrioritaire>
        <thead>
          <tr><th>Valeur</th><th data-priorite="2">Mnémonique</th><th data-priorite="3">Place</th><th data-priorite="3">ISIN</th><th>PEA</th><th data-priorite="2">PEA-PME</th><th data-priorite="2"></th></tr>
        </thead>
        <tbody>
          {#each resultats as v (v.isin + v.mic)}
            <tr class:disparue={v.disparue_le}>
              <td>
                <button class="lien" onclick={() => (fiche = v.isin)}>{v.nom}</button>
                {#if v.disparue_le}<span class="badge">absente de la liste depuis le {dateFr(v.disparue_le)}</span>{/if}
              </td>
              <td>{v.mnemonique}</td>
              <td>{v.place}</td>
              <td class="petit">{v.isin}</td>
              {#each [['pea', v.pea], ['pme', v.pea_pme]] as [plan, e] (plan)}
                <td>
                  {#if edition?.isin === v.isin && edition?.plan === plan}
                    <span class="choix-eligibilite">
                      <button class="lien" onclick={() => forcer(v.isin, plan, 'oui')}>oui</button>
                      <button class="lien" onclick={() => forcer(v.isin, plan, 'non')}>non</button>
                      <button class="lien" onclick={() => forcer(v.isin, plan, null)}>calcul</button>
                      <button class="lien" onclick={() => (edition = null)}>annuler</button>
                    </span>
                  {:else}
                    <button class="lien" title="Modifier à la main" onclick={() => (edition = { isin: v.isin, plan })}>{texte(e, plan)}</button>
                  {/if}
                </td>
              {/each}
              <td>
                {#each v.detenue as env (env)}<span class="badge">{env === 'PEA_PME' ? 'PEA-PME' : 'PEA'}</span>{/each}
                {#if suivies.includes(v.isin)}<span class="badge">suivie</span>{:else}<button class="lien" onclick={() => suivre(v)}>Suivre</button>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table></div>
      <p class="petit discret">
        PEA : « probable » quand le pays de l'ISIN est dans l'Espace économique européen et que la société n'est pas une
        foncière SIIC. Le pays de l'ISIN n'est pas forcément celui du siège social : vérifiez auprès de votre courtier.
        PEA-PME : « déclarée » signifie déclarée éligible par la société, d'après la liste publiée par Euronext
        {#if etat.pme_importee_le}(importée le {dateFr(etat.pme_importee_le)}){:else}(pas encore importée : statut « inconnue »){/if}.
        Cliquez sur un statut pour le modifier à la main. Les titres cotés dans une autre devise que l'euro ne sont pas gérés par €scarcell, même s'ils peuvent être éligibles au PEA.
      </p>
    {:else if requete.trim()}
      <p class="discret">Aucune valeur ne correspond.</p>
    {/if}
  </div>

  <p class="petit discret pied-referentiel">
    {etat.nombre} valeurs. Source : Euronext{#if etat.date_fichier}, liste du {dateFr(etat.date_fichier)}{/if}{#if etat.importe_le}, importée le {dateFr(etat.importe_le)}{/if}.
    <button class="lien" onclick={telecharger} disabled={enCours || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>{enCours ? 'Téléchargement…' : 'Mettre à jour'}</button>
    <button class="lien" onclick={importer} disabled={enCours}>Importer un fichier…</button>
    <br />
    PEA-PME : {#if etat.pme_nombre}{etat.pme_nombre} sociétés déclarées éligibles, liste importée le {dateFr(etat.pme_importee_le)}.{:else}liste des sociétés déclarées éligibles non importée.{/if}
    Téléchargez-la sur euronext.com/pea-pme (fichier Excel) puis
    <button class="lien" onclick={importerPme}>importez-la…</button>
  </p>
  {#if messagePme}<p class="message ok">{messagePme}</p>{/if}

  <SuiviCriteres rafraichir={versionSuivi} />
{/if}

{#if fiche}
  {#key fiche}<FicheValeur isin={fiche} outilsTrace fermer={() => { fiche = null; relancer(); }} />{/key}
{/if}
