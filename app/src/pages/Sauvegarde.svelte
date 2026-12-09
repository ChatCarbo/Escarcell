<script>
  import { demo, INDISPONIBLE } from '../lib/demo.svelte.js';
  // Sauvegarde, restauration et effacement des données (0.6.5 : page à part, sortie des Paramètres).
  import { onMount } from 'svelte';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import { api } from '../lib/api.js';
  import SauvegardeAuto from '../lib/SauvegardeAuto.svelte';

  let emplacement = $state('');
  let message = $state(null); // { classe, texte }
  let confirmation = $state('');

  onMount(async () => {
    try {
      emplacement = await api.emplacementDonnees();
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  });

  // Date et heure locales (et non UTC) pour les noms de fichiers de sauvegarde.
  const horodatage = () => {
    const d = new Date();
    const z = (n) => String(n).padStart(2, '0');
    return `${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}-${z(d.getHours())}${z(d.getMinutes())}`;
  };
  const aujourdhui = () => horodatage().slice(0, 10);
  const FILTRES = [{ name: 'Sauvegarde €scarcell', extensions: ['db'] }];
  const FILTRES_CHIFFRES = [{ name: 'Sauvegarde chiffrée €scarcell', extensions: ['escarcell'] }];
  // .escarcelle : sauvegardes chiffrées faites avant le changement de nom, toujours lisibles.
  const FILTRES_TOUS = [{ name: 'Sauvegarde €scarcell', extensions: ['escarcell', 'escarcelle', 'db'] }];
  const LONGUEUR_MIN = 12;

  // Sauvegarde chiffrée
  let mdp = $state('');
  let mdp2 = $state('');
  let compris = $state(false);
  let enCours = $state(false);

  /** Robustesse indicative : longueur et variété des caractères. */
  const robustesse = $derived.by(() => {
    if (!mdp) return null;
    const classes = [/[a-z]/, /[A-Z]/, /[0-9]/, /[^a-zA-Z0-9]/].filter((r) => r.test(mdp)).length;
    const n = [...mdp].length;
    if (n < LONGUEUR_MIN) return { niveau: 'faible', texte: `trop court (${n} / ${LONGUEUR_MIN} caractères minimum)` };
    if (n >= 20 || (n >= 14 && classes >= 3)) return { niveau: 'fort', texte: 'solide' };
    return { niveau: 'moyen', texte: 'correct ; plus long, c\'est mieux (une phrase de 4 ou 5 mots par exemple)' };
  });
  const mdpValide = $derived([...mdp].length >= LONGUEUR_MIN && mdp === mdp2 && compris);

  async function sauvegarderChiffre() {
    message = null;
    const chemin = await save({ defaultPath: `escarcell-${horodatage()}.escarcell`, filters: FILTRES_CHIFFRES });
    if (!chemin) return;
    enCours = true;
    try {
      await api.sauvegarderChiffre(chemin, mdp);
      message = { classe: 'ok', texte: `Sauvegarde chiffrée enregistrée : ${chemin}` };
      mdp = '';
      mdp2 = '';
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    } finally {
      enCours = false;
    }
  }

  async function sauvegarder() {
    message = null;
    const chemin = await save({ defaultPath: `escarcell-${aujourdhui()}.db`, filters: FILTRES });
    if (!chemin) return;
    try {
      await api.sauvegarder(chemin);
      message = { classe: 'ok', texte: `Sauvegarde enregistrée : ${chemin}` };
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }

  // Restauration en deux temps : lecture (et déchiffrement) pour afficher la sauvegarde, puis confirmation.
  let restauration = $state(null); // { chemin, chiffree, mdp, info }

  async function choisirRestauration() {
    message = null;
    const chemin = await open({ multiple: false, directory: false, filters: FILTRES_TOUS });
    if (!chemin) return;
    const chiffree = /\.escarcelle?$/.test(String(chemin).toLowerCase());
    restauration = { chemin, chiffree, mdp: '', info: null };
    if (!chiffree) await lireRestauration();
  }

  async function lireRestauration() {
    enCours = true;
    try {
      restauration.info = await api.lireSauvegarde(restauration.chemin, restauration.chiffree ? restauration.mdp : null);
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    } finally {
      enCours = false;
    }
  }

  async function restaurer() {
    enCours = true;
    try {
      await api.restaurer(restauration.chemin, restauration.chiffree ? restauration.mdp : null);
      message = { classe: 'ok', texte: 'Données restaurées. Une copie de sécurité des données précédentes a été faite dans le dossier de données.' };
      restauration = null;
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    } finally {
      enCours = false;
    }
  }

  async function effacer() {
    try {
      await api.toutEffacer(confirmation);
      confirmation = '';
      message = { classe: 'ok', texte: 'Toutes les données ont été effacées.' };
    } catch (e) {
      message = { classe: 'alerte', texte: String(e) };
    }
  }
  // 0.8.5 : pas de sauvegarde automatique sur Android (décision du 06/12/2026).
  const ANDROID = /Android/i.test(navigator.userAgent);
</script>

<header class="entete"><h1>Sauvegarde</h1></header>
{#if demo.actif}<p class="message attention">{INDISPONIBLE} : la sauvegarde et la restauration sont désactivées, pour qu'une sauvegarde de la démo ne remplace jamais une vraie sauvegarde.</p>{/if}
{#if message}<p class="message {message.classe}">{message.texte}</p>{/if}

{#if ANDROID}
  <p class="message">Sur Android, pas de sauvegarde automatique : faites une <strong>sauvegarde chiffrée</strong> ci-dessous quand vous le souhaitez, puis restaurez-la sur un autre appareil pour y retrouver vos données.</p>
{:else}
  <SauvegardeAuto />
{/if}

<section class="carte">
  <h3>Sauvegarde chiffrée</h3>
  <p>
    Toutes vos données (livrets, lignes du PEA, dividendes, assemblées générales, réglages) dans un seul fichier
    <code>.escarcell</code>, chiffré par un mot de passe : vous pouvez le placer sur une clé USB ou dans un dossier
    synchronisé (OneDrive, Google Drive…) sans que son contenu soit lisible.
  </p>
  <p class="message attention">
    <b>Sans le mot de passe, la sauvegarde est perdue</b> : €scarcell ne le conserve nulle part et personne ne peut le
    retrouver. Notez-le dans un endroit sûr (gestionnaire de mots de passe).
  </p>
  <div class="champs">
    <label>Mot de passe ({LONGUEUR_MIN} caractères minimum)<input type="password" autocomplete="new-password" bind:value={mdp} /></label>
    {#if robustesse}<p class="petit" class:negatif={robustesse.niveau === 'faible'} class:positif={robustesse.niveau === 'fort'}>Robustesse : {robustesse.texte}</p>{/if}
    <label>Mot de passe, une seconde fois<input type="password" autocomplete="new-password" bind:value={mdp2} /></label>
    {#if mdp2 && mdp !== mdp2}<p class="petit negatif">Les deux mots de passe sont différents.</p>{/if}
    <label class="case"><input type="checkbox" bind:checked={compris} /> J'ai compris qu'un mot de passe oublié rend la sauvegarde illisible.</label>
  </div>
  <div class="actions">
    <button class="principal" onclick={sauvegarderChiffre} disabled={!mdpValide || enCours || demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>{enCours ? 'Chiffrement…' : 'Sauvegarder (chiffré)…'}</button>
  </div>
  <p class="discret petit">
    Chiffrement XChaCha20-Poly1305, clé dérivée du mot de passe par Argon2id. Sauvegarde non chiffrée (fichier .db lisible par tous) :
    <button class="discret" onclick={sauvegarder} disabled={demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>enregistrer une copie non chiffrée…</button>
  </p>
  <p class="discret petit">Fichier de données actuel : {emplacement}</p>
</section>

<section class="carte">
  <h3>Restaurer une sauvegarde</h3>
  <p>Remplace toutes les données actuelles par celles d'une sauvegarde chiffrée (.escarcell, ou .escarcelle pour une sauvegarde faite avant le changement de nom) ou non (.db). Une copie de sécurité des données actuelles est faite automatiquement avant.</p>
  {#if restauration}
    <p class="discret petit">Fichier : {restauration.chemin}</p>
    {#if restauration.chiffree && !restauration.info}
      <div class="champs">
        <label>Mot de passe de la sauvegarde<input type="password" bind:value={restauration.mdp} onkeydown={(e) => e.key === 'Enter' && lireRestauration()} /></label>
      </div>
      <div class="actions">
        <button class="principal" onclick={lireRestauration} disabled={!restauration.mdp || enCours}>{enCours ? 'Déchiffrement…' : 'Ouvrir'}</button>
        <button onclick={() => (restauration = null)}>Annuler</button>
      </div>
    {:else if restauration.info}
      <p class="message attention">
        {#if restauration.info.chiffree}
          Sauvegarde du <b>{restauration.info.cree_le} (UTC)</b>{restauration.info.appareil ? `, faite sur ${restauration.info.appareil}` : ''}, avec €scarcell {restauration.info.version_escarcelle}.
        {:else}
          Sauvegarde non chiffrée.
        {/if}
        Remplacer toutes les données actuelles par cette sauvegarde ?
      </p>
      <div class="actions">
        <button class="principal" onclick={restaurer} disabled={enCours}>Oui, restaurer</button>
        <button onclick={() => (restauration = null)}>Annuler</button>
      </div>
    {:else}
      <button onclick={() => (restauration = null)}>Annuler</button>
    {/if}
  {:else}
    <button onclick={choisirRestauration} disabled={demo.actif} title={demo.actif ? INDISPONIBLE : undefined}>Choisir une sauvegarde…</button>
  {/if}
</section>

<section class="carte zone-danger">
  <h3>Tout effacer</h3>
  <p>Supprime définitivement tous les livrets, virements, lignes du PEA, cours, dividendes, AG et réglages. Cette action est irréversible : faites une sauvegarde avant.</p>
  <div class="champs"><label>Tapez EFFACER pour confirmer<input bind:value={confirmation} placeholder="EFFACER" /></label></div>
  <button class="danger" disabled={confirmation.trim() !== 'EFFACER'} onclick={effacer}>Tout effacer</button>
</section>
