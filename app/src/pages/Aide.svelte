<script>
  import { demo, INDISPONIBLE } from '../lib/demo.svelte.js';
  // Aide et à propos (0.6.5) : version, nouvelles versions, documentation, mentions.
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { api } from '../lib/api.js';
  import { ouvrirLien } from '../lib/liens.js';

  const DEPOT = 'https://github.com/ChatCarbo/escarcell';
  const LIENS = [
    ["Guide d'utilisation", `${DEPOT}/blob/main/docs/GUIDE.md`],
    ['Nouveautés de chaque version', `${DEPOT}/blob/main/CHANGELOG.md`],
    ['Spécification (règles de calcul et sources)', `${DEPOT}/blob/main/docs/SPEC.md`],
    ['Signaler un problème ou proposer une idée', `${DEPOT}/issues`],
    ['Code source (licence GPL-3.0)', DEPOT],
  ];

  let version = $state('');
  let message = $state(null); // { classe, texte }
  let majAuto = $state(false);
  let maj = $state(null);
  let verification = $state(false);

  onMount(async () => {
    version = await getVersion().catch(() => '');
    try {
      majAuto = await api.verificationAuto(null);
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  });

  async function basculerMajAuto() {
    try {
      majAuto = await api.verificationAuto(!majAuto);
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }

  async function verifier() {
    verification = true;
    try {
      maj = await api.verifierMiseAJour();
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    } finally {
      verification = false;
    }
  }

</script>

<header class="entete"><h1>Aide et à propos</h1></header>
{#if message}<p class="message {message.classe}">{message.texte}</p>{/if}

<section class="carte">
  <h3>€scarcell{version ? ` ${version}` : ''}</h3>
  <p>Logiciel libre et gratuit pour suivre ses livrets réglementés, son PEA et son PEA-PME. Vos données restent sur votre ordinateur : pas de compte, pas de serveur, pas de connexion à votre banque.</p>
  <p class="message attention">Simulations et calculs à titre informatif : des faits, jamais de conseil. €scarcell ne remplace ni un conseiller en investissements financiers (CIF) ni l'administration fiscale.</p>
  <ul class="liens-aide">
    {#each LIENS as [texte, url] (url)}<li><a href={url} onclick={(e) => ouvrirLien(e, url)}>{texte}</a></li>{/each}
  </ul>
  <p class="discret petit">© ChatCarbo. Logiciel distribué sous licence GPL-3.0, sans aucune garantie.</p>
</section>

<section class="carte">
  <h3>Nouvelles versions</h3>
  <div class="champs" style="max-width: none"><label class="case"><input type="checkbox" checked={majAuto} onchange={basculerMajAuto} /> Vérifier au démarrage si une nouvelle version est publiée sur GitHub (désactivé par défaut)</label></div>
  <p><button onclick={verifier} disabled={verification || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>{verification ? 'Vérification…' : 'Vérifier maintenant'}</button></p>
  {#if maj}
    {#if maj.disponible}
      <p class="message ok">€scarcell {maj.derniere_version} est disponible (vous avez la {maj.version_actuelle}).
        Téléchargez-la depuis la page <a href={maj.url} onclick={(e) => ouvrirLien(e, maj.url)}>de la version</a>.</p>
    {:else}
      <p class="message">Vous avez la dernière version ({maj.version_actuelle}).</p>
    {/if}
  {/if}
  <p class="discret petit">
    La vérification envoie une requête à api.github.com : GitHub voit votre adresse IP, comme pour toute page web, mais aucune
    donnée d'€scarcell n'est transmise. Rien n'est téléchargé ni installé automatiquement.
  </p>
</section>
