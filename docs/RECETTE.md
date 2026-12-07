# Recette

Ce document rassemble les vérifications faites à la main, en plus des tests automatiques (CI) :
1. la **recette avant publication**, à refaire avant chaque version ;
2. le **journal**, version par version : ce qui a été vérifié, les anomalies trouvées, leur cause et leur correction.

Les règles de calcul vérifiées contre les sources officielles, avec leurs tests, sont dans la [spécification](SPEC.md), § 7.9.

---

## 1. Recette avant publication

À faire sur la version construite (`npm run tauri build`, ou `npm run tauri dev`), **avant de poser l'étiquette** (étape 5 de [Publier une version](PUBLIER.md)). Une case non cochée bloque la publication.

**Automatique**
- [x] CI verte sur `main` : cœur, version minimale de Rust, application Windows et Linux, paquets Linux x86_64 et arm64.
- [x] Chez soi : `npm run check` (0 erreur, 0 avertissement) et `cargo test` dans `app/src-tauri`.

**Ouverture et données**
- [x] L'application s'ouvre sur une base existante : migration faite sans message d'erreur, données présentes.
- [x] Mode démo : entrée, chaque page du menu s'ouvre, sortie, et la base réelle est retrouvée intacte.
- [x] Chaque page du menu s'ouvre aussi en mode normal, sans blocage (un blocage a déjà eu lieu en 0.7.5 : Répartition).

**Calculs**
- [x] Un livret : solde et intérêts de l'année comparés au relevé de la banque. 302.87€ intérêt du relevé = intérêt par €scarcell 
- [x] Le PEA : valeur, plus-value et dividendes nets cohérents avec le relevé du courtier.
- [x] Actualisation ok = correspond aux données de moning (page PEA) : cours, heure et variation du jour affichés.

**Fonctions de la version**
- [x] Chaque nouveauté du CHANGELOG essayée au moins une fois, avec de vraies données.

**Réseau** (seulement ce que l'utilisateur déclenche)
- [x] Vérification des versions (Aide et à propos OK et Vérifier maintenant fonctionnel ainsi que le lien de la version).
- [x] Téléchargements de la version (cours, repères…), sans message en rouge.

**Sauvegarde**
- [x] Sauvegarde chiffrée manuelle, puis restauration.
- [x] Sauvegarde automatique : fermeture, fichier `escarcell-auto-…` créé.

**Linux et Raspberry Pi** (paquets récupérés dans l'onglet Actions ou sur le brouillon de release)
- [x] Installation du `.deb` arm64 sur le Raspberry Pi, ouverture, mode démo.

**Après publication**
- [x] La release contient 7 fichiers (2 Windows, 4 Linux, `SHA256SUMS.txt`).
- [x] Une version précédente propose la nouvelle dans **Aide et à propos → Vérifier maintenant**. Tout est OK
- [x] Ligne ajoutée au journal ci-dessous.

---

## 2. Journal

Le journal est tenu depuis la 0.6. Il est reconstitué à partir des échanges de développement et des documents de spécification.
Avant la 0.6 :
- la **0.3** a été essayée au fur et à mesure du développement sur de vrais relevés, mais la version était encore instable et les résultats n'ont pas été notés : il n'en reste aucune trace publiée. Ces essais ne comptent donc pas comme une vérification. Ce qui est vérifié est noté dans ce journal (depuis la 0.6, avec les chiffres mesurés) ou couvert par les tests automatiques (§ 7.9 de la spécification) ;
- la **0.4** a repris un schéma de base neuf, compatible depuis ;
- la **0.5** a ajouté le PEA-PME et l'évolution du patrimoine.

Le détail de ces versions n'est pas repris ici.

### 0.6.0 (publiée le 02/12/2026)

**Vérifié**
- Par l'utilisateur, avant la release :
  - `npm run check` ;
  - page Analyse des actions : téléchargement de la liste Euronext, import de la liste PEA-PME, fiche d'une valeur, tracés, critères ;
  - courbes toujours affichées après le changement d'identification auprès de Yahoo et d'Euronext.
- Relecture de la liste des SIIC (24 sociétés, marquée « à vérifier »).

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| Le plan de versements « ne fonctionne pas du tout » | Interface incompréhensible : deux cibles sans lien, jargon, trois boutons « Enregistrer », pas de phrase qui dise quoi acheter (analyse du 05/12/2026) | Retiré de l'interface le 01/12/2026, calcul conservé ; refonte prévue en 0.8 |
| Les liens (nouvelle version, notes, site d'une société) s'ouvraient dans la fenêtre d'€scarcell, puis le lien vers GitHub n'ouvrait plus rien | Liens ouverts par la fenêtre de l'application au lieu du navigateur | Module « opener » de Tauri : liens ouverts dans le navigateur par défaut |

### 0.6.5 (publiée le 02/12/2026)

**Vérifié**
- Maquettes rendues dans Chrome à 360, 800 et 1 440 px : aucun débordement, tableaux dépliés, graphique agrandi.
- Contraste calculé : texte d'au moins 4,5:1 dans les deux thèmes, couleurs de tracé d'au moins 3:1, bandeau de démo au-delà de 7:1.
- Isolation du mode démo : empreinte du fichier de la base réelle identique avant, pendant et après la démo (test).
- Recette de l'utilisateur, puis 14 nouvelles captures d'écran pour le README.

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| La dernière colonne des tableaux (Modifier, Cours, ✕) était déformée | La classe `.actions` (mise en flex) s'appliquait aussi aux cellules `td.actions` | Style limité aux conteneurs de boutons |
| Échap fermait aussi la fiche d'une valeur sous le graphique agrandi | Plusieurs écouteurs d'Échap indépendants | Pile des fenêtres ouvertes : Échap ne ferme que celle du dessus |
| Titre écrasé par le bandeau de démo sur téléphone | Manque de place sous 640 px | Titre masqué en mode démo sur petit écran |
| Une 0.6.0 ne proposait pas la 0.6.5 | La vérification des versions ne compte que les releases publiées (pas les brouillons) : comportement voulu | Aucune ; procédure de publication précisée |
| Envoi refusé, puis conflit sur `docs/SPEC.md` pendant la publication | Spécifications fusionnées sur GitHub pendant le développement local | `git rebase --abort` puis `git merge origin/main` ; à l'avenir, `git pull` avant de commencer |

### 0.7.0 (publiée le 04/12/2026)

**Vérifié**
- Sauvegarde automatique (Windows) par l'utilisateur :
  - activation et première sauvegarde ;
  - sauvegarde à la fermeture après une modification ;
  - aucune sauvegarde sans modification ;
  - points de restauration ;
  - entrée dans le Gestionnaire d'identification.
- Tests de compatibilité : une base et une sauvegarde de chaque version publiée (0.3 à 0.6.5) s'ouvrent dans la 0.7 avec les mêmes résultats.
- CI : premiers paquets Linux (x86_64 et arm64) construits et verts.
- **Raspberry Pi 3 B+** (Raspberry Pi OS 64 bits) : installation du `.deb`, fonctionnement correct, démarrage lent. La durée de la sauvegarde automatique à la fermeture n'a pas été mesurée (jugé sans gravité par l'utilisateur).

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| Message « Failed to unregister class Chrome_WidgetWin_0 » à la fermeture (console de développement) | Message de WebView2 quand l'application se termine par programme | Aucune : sans effet, invisible dans la version installée |
| Le flux « Release Linux » échouait à l'envoi des paquets | Les artefacts gardent leurs sous-dossiers `deb/` et `appimage/` ; le script envoyait les dossiers | Envoi des seuls fichiers `.deb` et `.AppImage`, au nombre de 4 contrôlé |
| `gh release create` : notes de version introuvables | Archive pas extraite avant le commit : l'étiquette portait un commit sans les notes | Étiquette supprimée et reposée sur le bon commit |
| Avertissements LF/CRLF et « Node.js 20 is deprecated » | Fins de ligne converties par Git sous Windows ; actions GitHub anciennes | `.gitattributes` (LF partout), actions passées sur Node 24 (06/12/2026) |

### 0.7.5 (publiée le 05/12/2026)

**Vérifié**
- Par l'utilisateur : **tous les tests de calcul** de la version, sans écart (05/12/2026).
- Maquettes du tableau de bord, de la page Positions et du graphique des repères, à 360 et 1 100 px, dans les deux thèmes.
- Tests de compatibilité étendus aux schémas 20 et 21.
- Recette de publication par l'utilisateur (liste complète cochée, notée le 06/12/2026) : téléchargements de la version (cours, repères) sans message d'erreur ; variation du jour après actualisation identique à celle de Moning ; release à 7 fichiers ; une version précédente propose la 0.7.5.

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| La page Répartition bloquait l'application, en mode démo comme en mode normal | La commande verrouillait la base deux fois (calcul des livrets pendant que la base était déjà verrouillée) : verrou non réentrant | Livrets calculés avant de verrouiller ; **nouveau test** des commandes elles-mêmes, en mode normal et en démo ; en test, un second verrou échoue au lieu de bloquer |
| Les frais d'un courtier comme Fortuneo (premier ordre du mois gratuit sous 500 €) ne pouvaient pas être saisis | Modèle de frais limité à « le plus grand d'un minimum et d'un pourcentage » | En attendant : 0 et 0 ; formules des courtiers prévues en 0.8 |
| Les ETF ne se ventilent qu'à la main | Aucune source ouverte de composition par identifiant ; les ETF synthétiques détiennent un panier de substitution | Saisie guidée de l'exposition des indices prévue en 0.8 |

### 0.8 (en cours)

**Vérifié**
- Lot 1, formules de frais des courtiers : grilles relevées le 06/12/2026 sur les sites de Fortuneo, Bourse Direct et Saxo, et sur Avenue des Investisseurs (BoursoBank, Trade Republic, repère banque) ; tests aux bornes des tranches et du plafond légal de 0,50 % ; reprise des anciens frais vérifiée sur chaque version publiée (tests de compatibilité).
- Maquettes de « Mon courtier » et de « Mon versement » à 360 et 1 200 px, dans les deux thèmes.
- Lot 2, plan de versements : propriété testée sur six courtiers et cinq montants (ordres + frais + reste = versement, jamais de reste négatif).
- Lot 3 : liste des 23 pays développés relevée sur la fiche MSCI World Index (MSCI) ; page officielle consultée le 06/12/2026 (répartition affichée en graphique, données au 30/11/2026).
- Lot 4 : impôt vérifié au centime sur les neuf exemples de service-public (A14660) et les deux exemples de décote ; règles du PER relevées sur la fiche F34982 (vérifiée le 12/10/2026).
- Par l'utilisateur, le 06/12/2026 : lots 1 et 2 essayés, **conformes**, aucune anomalie.
  - Livret : intérêts de l'année du relevé de la banque **302,87 €**, calculés par €scarcell **302,87 €**, écart **0,00 €**.
  - Cours et variation du jour après actualisation : identiques à ceux de Moning.
  - Frais de « Mon versement » conformes à ceux affichés par le courtier (montants non notés).
- Documents d'émetteurs pour la ventilation (fiches iShares WPEA et WPEH, fichiers Amundi « Actifs du fonds » CW8, EWLD, DCAM) : inutilisables pour l'exposition (panier de substitution) ; la source retenue est la fiche de l'indice chez son fournisseur.

**À vérifier sur la version installée**
- Répartition d'un plan : choisir une formule (ex. Fortuneo Starter), enregistrer, comparer les exemples de frais à la grille du courtier, puis Tout est ok. Même frais (grille que courtier) : formule citée, ordre gratuit du mois signalé. OK
- Une base réglée avant la 0.8 (frais minimum et pourcentage) : grille personnalisée reprise, mêmes frais (sauf au-delà de 0,50 %). c'est également OK tout est conforme et j'ai vérifié également sur mon courtier
- Mon versement : votre vrai versement mensuel, avec votre courtier ; comparer les titres et les frais proposés à ce que le courtier affiche avant de passer l'ordre. testé avec fortuneo Starter il y a bien 0€ pour 1er paiement du mois et 1.75% après (frais affichés par €scarcell et par le courtier). OK
- Lot 3 : sur un ETF MSCI World détenu, Amundi DCAM, ouvrir la page MSCI, recopier pays, secteurs et date ; vérifier la répartition par pays et par secteur obtenue, et la provenance affichée. Tout est conforme les pays et les secteurs.
- Lot 4 : onglet PER avec les chiffres de votre avis d'impôt (revenus 2025) ; C'est conforme.  l'impôt de l'avis et celui calculé par €scarcell sans versement (écart attendu : moins d'un euro, l'avis arrondit à l'euro ; réductions et crédits d'impôt non compris).

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| Frais de Fortuneo Starter impossibles à saisir (journal 0.7.5) | Modèle « minimum ou pourcentage » | Barème par tranches, ordre gratuit du mois et plafond légal (lot 1) ; tests `courtage::tests` |
| Plan de versements incompréhensible (mis en pause le 01/12/2026) | Deux cibles sans lien, jargon, trois boutons « Enregistrer », résultat en tableau | « Mon versement » en trois questions et réponse en phrases (lot 2) ; tests `versements::tests::versement_frais_compris`, `mon_versement_frais_compris` |

---

## 3. Tenir le journal

À chaque version :
1. Copier le modèle ci-dessous sous le titre de la version.
2. Noter ce qui a été vérifié, par qui (utilisateur sous Windows, Linux ou Raspberry Pi ; CI ; maquette) et avec quelles données.
3. Pour chaque anomalie : la cause, la correction, et le test ajouté pour qu'elle ne revienne pas.

```markdown
### x.y.z (publiée le JJ/MM/AAAA)

**Vérifié**
- …

**Anomalies**

| Anomalie | Cause | Correction |
| :--- | :--- | :--- |
| … | … | … |
```
