<script>
  // Sauvegarde chiffrée automatique (0.7) : faite à la fermeture d'€scarcell, dans un dossier choisi, avec le
  // chiffrement de la sauvegarde manuelle. Le mot de passe est confié au coffre du système (Windows : Gestionnaire
  // d'identification ; Linux : trousseau), jamais écrit par €scarcell. Les 10 dernières sont gardées.
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api } from './api.js';
  import { demo, INDISPONIBLE } from './demo.svelte.js';

  const LONGUEUR_MIN = 12;

  let e = $state(null); // état renvoyé par la commande
  let message = $state(null); // { classe, texte }
  let enCours = $state(false);

  // Activation
  let dossier = $state('');
  let deconseille = $state(false);
  let mdp = $state('');
  let mdp2 = $state('');
  let compris = $state(false);
  const mdpValide = $derived([...mdp].length >= LONGUEUR_MIN && mdp === mdp2 && compris);

  // Changement de mot de passe, désactivation, restauration
  let changement = $state(false);
  let confirmerDesactivation = $state(false);
  let restauration = $state(null); // { fichier, mdp, demanderMdp }

  /** « AAAA-MM-JJ-HHMMSS » → « JJ/MM/AAAA à HH:MM ». */
  const date = (h) => (h ? `${h.slice(8, 10)}/${h.slice(5, 7)}/${h.slice(0, 4)} à ${h.slice(11, 13)}:${h.slice(13, 15)}` : '');
  const ko = (o) => `${Math.max(1, Math.round(o / 1024))} Ko`;

  async function charger() {
    try {
      e = await api.etatSauvegardeAuto();
      if (e.a_signaler) await api.acquitterSauvegardeAuto();
    } catch (x) {
      message = { classe: 'alerte', texte: String(x) };
    }
  }
  onMount(charger);

  function viderMdp() {
    mdp = '';
    mdp2 = '';
    compris = false;
  }

  async function choisirDossier() {
    message = null;
    const d = await open({ directory: true, multiple: false });
    if (!d) return;
    try {
      deconseille = await api.verifierDossierAuto(String(d));
      dossier = String(d);
    } catch (x) {
      message = { classe: 'alerte', texte: String(x) };
    }
  }

  async function executer(action, reussite) {
    message = null;
    enCours = true;
    try {
      const r = await action();
      if (r) e = r;
      message = { classe: 'ok', texte: reussite };
      return true;
    } catch (x) {
      message = { classe: 'alerte', texte: String(x) };
      return false;
    } finally {
      enCours = false;
    }
  }

  async function activer() {
    const ok = await executer(
      () => api.activerSauvegardeAuto(dossier, mdp),
      'Sauvegarde automatique activée : une première sauvegarde vient d\'être faite, les suivantes le seront à chaque fermeture.',
    );
    if (ok) {
      viderMdp();
      dossier = '';
    }
  }

  async function changerMdp() {
    const ok = await executer(
      () => api.changerMotDePasseAuto(mdp),
      'Mot de passe remplacé, et nouvelle sauvegarde faite. Les sauvegardes précédentes gardent l\'ancien mot de passe.',
    );
    if (ok) {
      viderMdp();
      changement = false;
    }
  }

  async function desactiver() {
    confirmerDesactivation = false;
    await executer(() => api.desactiverSauvegardeAuto(), 'Sauvegarde automatique désactivée. Les fichiers déjà écrits restent dans le dossier.');
  }

  async function restaurer() {
    const r = restauration;
    const ok = await executer(
      () => api.restaurerPointAuto(r.fichier, r.demanderMdp ? r.mdp : null),
      'Données restaurées. Une copie de sécurité des données précédentes a été faite dans le dossier de données.',
    );
    if (ok) {
      restauration = null;
      await charger();
    } else if (!r.demanderMdp) {
      // Sauvegarde antérieure à un changement de mot de passe : on demande le sien.
      restauration = { ...r, demanderMdp: true };
    }
  }
</script>

<section class="carte">
  <h3>Sauvegarde automatique</h3>
  {#if message}<p class="message {message.classe}">{message.texte}</p>{/if}

  {#if demo.actif}
    <p class="discret">{INDISPONIBLE}.</p>
  {:else if e && !e.active}
    <p>
      À chaque fermeture d'€scarcell, une sauvegarde chiffrée de vos données est écrite dans le dossier de votre choix ;
      les {e.gardees} plus récentes sont gardées. Rien n'est écrit si vos données n'ont pas changé.
    </p>
    <p class="discret petit">
      Choisissez un autre endroit que l'ordinateur lui-même : une clé USB, un disque externe ou un dossier synchronisé
      (OneDrive, Google Drive, Nextcloud…). Même chiffrement que la sauvegarde chiffrée ci-dessous.
    </p>
    <div class="actions">
      <button onclick={choisirDossier}>{dossier ? 'Changer de dossier…' : 'Choisir le dossier…'}</button>
      {#if dossier}<code class="petit">{dossier}</code>{/if}
    </div>
    {#if deconseille}
      <p class="message attention">
        Ce dossier est celui des données d'€scarcell : une sauvegarde à côté de la base ne protège ni d'une panne du
        disque ni d'un vol. Préférez une clé USB ou un dossier synchronisé.
      </p>
    {/if}
    {#if dossier}
      <p class="message attention">
        Le mot de passe est confié au coffre de votre système (Gestionnaire d'identification sous Windows, trousseau sous Linux) pour que la
        sauvegarde se fasse sans rien vous demander. <b>Notez-le aussi ailleurs</b> : sans lui, les sauvegardes sont
        illisibles, par exemple après une réinstallation.
      </p>
      <div class="champs">
        <label>Mot de passe ({LONGUEUR_MIN} caractères minimum)
          <input type="password" bind:value={mdp} autocomplete="new-password" /></label>
        <label>Mot de passe, une seconde fois
          <input type="password" bind:value={mdp2} autocomplete="new-password" /></label>
        <label class="case"><input type="checkbox" bind:checked={compris} /> J'ai compris qu'un mot de passe oublié rend les sauvegardes illisibles.</label>
        {#if mdp2 && mdp !== mdp2}<p class="erreur petit">Les deux saisies diffèrent.</p>{/if}
      </div>
      <button class="principal" onclick={activer} disabled={!mdpValide || enCours}>{enCours ? 'Activation…' : 'Activer la sauvegarde automatique'}</button>
    {/if}
  {:else if e}
    <p>
      Activée, vers <code>{e.dossier}</code>.
      {#if e.derniere}Dernière sauvegarde : <b>{date(e.derniere)}</b>.{/if}
    </p>
    {#if e.dossier_deconseille}
      <p class="message attention">Ce dossier est celui des données d'€scarcell : il ne protège ni d'une panne du disque ni d'un vol.</p>
    {/if}
    {#if e.erreur}<p class="message alerte">Dernière tentative échouée : {e.erreur}</p>{/if}

    {#if changement}
      <div class="champs">
        <label>Nouveau mot de passe ({LONGUEUR_MIN} caractères minimum)
          <input type="password" bind:value={mdp} autocomplete="new-password" /></label>
        <label>Nouveau mot de passe, une seconde fois
          <input type="password" bind:value={mdp2} autocomplete="new-password" /></label>
        <label class="case"><input type="checkbox" bind:checked={compris} /> J'ai compris que les sauvegardes déjà faites gardent l'ancien mot de passe.</label>
      </div>
      <div class="actions">
        <button class="principal" onclick={changerMdp} disabled={!mdpValide || enCours}>Remplacer le mot de passe</button>
        <button class="discret" onclick={() => { changement = false; viderMdp(); }}>Annuler</button>
      </div>
    {:else}
      <div class="actions">
        <button onclick={() => (changement = true)}>Changer le mot de passe</button>
        {#if confirmerDesactivation}
          <button class="danger" onclick={desactiver} disabled={enCours}>Confirmer la désactivation</button>
          <button class="discret" onclick={() => (confirmerDesactivation = false)}>Annuler</button>
        {:else}
          <button onclick={() => (confirmerDesactivation = true)}>Désactiver</button>
        {/if}
      </div>
    {/if}

    <h4>Points de restauration ({e.points.length} / {e.gardees})</h4>
    {#if !e.points.length}
      <p class="vide">Aucune sauvegarde automatique dans ce dossier pour l'instant.</p>
    {:else}
      <div class="defilement">
        <table>
          <thead><tr><th>Date</th><th class="nombre">Taille</th><th></th></tr></thead>
          <tbody>
            {#each e.points as p (p.fichier)}
              <tr>
                <td>{date(p.horodatage)}</td>
                <td class="nombre">{ko(p.taille)}</td>
                <td class="actions">
                  {#if restauration?.fichier === p.fichier}
                    {#if restauration.demanderMdp}
                      <input type="password" class="court" bind:value={restauration.mdp} placeholder="Mot de passe de cette sauvegarde" />
                    {/if}
                    <button class="danger" onclick={restaurer} disabled={enCours || (restauration.demanderMdp && !restauration.mdp)}>Remplacer mes données</button>
                    <button class="discret" onclick={() => (restauration = null)}>Annuler</button>
                  {:else}
                    <button class="discret" onclick={() => (restauration = { fichier: p.fichier, mdp: '', demanderMdp: false })}>Restaurer…</button>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if restauration}
        <p class="discret petit">La restauration remplace toutes vos données par celles de cette sauvegarde ; une copie de sécurité des données actuelles est faite avant.</p>
      {/if}
    {/if}
  {/if}
</section>
