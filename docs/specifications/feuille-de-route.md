# €scarcell — Feuille de route jusqu'à la V2 (révisée le 06/12/2026)

**Objectif :** devenir un outil complet de suivi de l'épargne française en euros, avec une interface moderne, et sortir plus tôt les versions Linux et mobile.

**Points forts d'€scarcell :**
* une application installée avec une base SQLite, des sauvegardes chiffrées et des migrations ;
* des calculs fiscaux exacts ;
* des sources tracées : chaque donnée garde son origine et sa date ;
* des faits, jamais de recommandation.

## Charte d'€scarcell (filtre pour toute nouvelle fonction)
1. **Local et discret :** aucun serveur, aucun relais, aucune base communautaire. Seul l'identifiant d'un titre (ticker, ISIN) sort de la machine, jamais un montant ni une position.
2. **Exact :** un calcul juste ou rien. Sinon, l'application affiche « indisponible » plutôt qu'une approximation.
3. **Transparent :** chaque donnée affiche sa source et sa date, chaque calcul s'explique.
4. **Des faits, jamais de conseil.**
5. **Simple :** une seule façon de faire chaque chose, avec de bons réglages par défaut. Pas de notifications.
6. **Respectueux des sources :** identification honnête, aucune protection contournée, aucune donnée redistribuée.
7. **Sûr :** sauvegarde avant toute modification risquée, et base de données toujours compatible d'une version à l'autre.
8. **Euro uniquement :** pas de devises.

**Décisions du 02/12/2026 :**
* ~~le CTO revient~~ → **annulé le même jour : pas de CTO** ;
* **euro uniquement** : €scarcell ne gère que des actifs libellés en euros, sans conversion de devises ;
* la projection des dividendes est ajoutée ;
* l'import des relevés PDF reste refusé ;
* **pas de cryptos** (02/12/2026) ;
* proposition du 02/12 (import multi-sources, référentiel de 4 000 actifs, synchronisation Google Sheets / GitHub / WebDAV dans la 0.6.5) **écartée** : contraire à la charte ; la 0.6.5 reste inchangée ;
* pas d'alertes de prix (cohérent avec « pas de notifications »).

**Décisions du 05/12/2026 :**
* **Google Finance retiré** : pas d'accès officiel, le lire serait de la lecture de sites ;
* **plan de versements (DCA) repris** en 0.8, avec les **formules de frais des courtiers** (cas Fortuneo Starter : premier ordre du mois gratuit sous 500 €) ;
* **ventilation des ETF** en 0.8 : secteurs proposés par Yahoo (seulement si aucune protection n'est à contourner), et exposition des indices des ETF conseillés par Avenue des Investisseurs en **cases prêtes, pourcentages recopiés** par l'utilisateur (aucun pourcentage livré dans l'application).

**Décision du 06/12/2026 : pas de synchronisation entre appareils.**
* Chaque version (Windows, Linux, Raspberry Pi, Android) est **autonome**, avec sa propre base.
* Pour passer ses données d'un appareil à l'autre, on utilise la **sauvegarde chiffrée** existante : on la dépose où l'on veut (clé USB, dossier synchronisé par le système, envoi à soi-même), puis on la **restaure** sur l'autre appareil.
* Conséquences :
  * plus de « synchronisation entre appareils » dans la 2.0, ni d'« appareil principal » dans la 0.8.5 ;
  * une restauration **remplace** toute la base : il n'y a pas de fusion. L'écran de restauration doit donc montrer clairement la date de la sauvegarde, l'appareil d'origine et les données qu'elle contient, avant de remplacer quoi que ce soit, avec copie de sécurité de la base actuelle (existant) ;
  * **Android : pas de sauvegarde automatique** (décision du 06/12/2026), seulement la **sauvegarde chiffrée à la demande**. L'emplacement est choisi avec le sélecteur de fichiers d'Android : stockage du téléphone ou de la tablette, ou **Google Drive** (proposé par le système si l'application Drive est installée). €scarcell n'utilise aucune API de Google et ne se connecte à aucun compte : c'est Android qui écrit le fichier. Le mot de passe est saisi à chaque sauvegarde et n'est jamais gardé : pas besoin du coffre d'Android. Même format `.escarcell` : une sauvegarde faite sur Android se restaure sur PC, et inversement.

| Version | Contenu |
| :--- | :--- |
| 0.6 | Publiée : référentiel Euronext, fiche action et fondamentaux, critères et liste de surveillance, tracés. Plan de versements en pause. |
| 0.6.5 | **Publiée le 02/12/2026** : menu latéral fixe et regroupé, thèmes jour et nuit, mise en page adaptée aux petits écrans, graphique agrandi pour tracer (PC), recherche globale Ctrl + K, mode démo |
| 0.7 | **Publiée le 04/12/2026** : version Linux (AppImage et .deb, PC x86_64 et Raspberry Pi arm64, construits par la CI ; vérifiée sur un Pi 3 B+ : démarrage lent, puis fluide), sauvegarde chiffrée automatique à la fermeture avec 10 points de restauration, tests de compatibilité des bases et des sauvegardes, svelte-check et tests Linux dans la CI |
| 0.7.5 | **Publiée le 05/12/2026** (étiquette v0.7.5 ; recette de publication complète, notée le 06/12/2026) : tableau de bord unifié et variation du jour exacte ; page Positions ; répartition de tous les plans (entreprise, concentration) ; euros constants (Insee) et repères en base 100 sur un graphique séparé (CAC 40, Euro Stoxx 50, STOXX 600, ETF MSCI World et S&P 500) ; tests des commandes avec détection des doubles verrous de la base |
| **0.8** | En cours. **Lot 1 fait** (06/12/2026) : formules de frais des courtiers (« Mon courtier »), utilisées par le rééquilibrage. **Lot 2 fait** (06/12/2026) : plan de versements refait, « Mon versement » en trois questions, frais compris. Lots 1 et 2 validés par l'utilisateur. À venir : lot 3, ventilation des ETF (exposition des indices en cases prêtes, d'après la fiche de l'indice chez son fournisseur) ; lot 4, PER (TMI, intérêt de défiscaliser, montant à verser) et page Fiscalité. Spécification : `claude/specifications-escarcell-v0.8.md` |
| **0.8.5** | Android en alpha : application **autonome** (consultation et saisie, sa propre base) ; sauvegarde chiffrée **à la demande** (stockage local ou Google Drive, par le sélecteur de fichiers d'Android), sans sauvegarde automatique ; données échangées avec les autres appareils par cette sauvegarde (restauration), sans synchronisation |
| **0.9** | Historique : transactions, bilan annuel, frais, heatmap ; projection des dividendes ; batteries de tests |
| **0.9.5** | Imports Finary, Portfolio Performance et tableurs (association des colonnes par l'utilisateur, aperçu obligatoire), guide intégré et visite guidée |
| **1.0** | Android stable, présentation publique (hardware.fr, Reddit) |
| **1.5** | Assurance-vie (UC cotées, fonds euros, OPCVM en saisie), PEE et PERCOL (VL de l'AMF si accès ouvert), livrets bancaires et comptes à terme, fichier JSON des paramètres |
| **1.x** | Immobilier et crédits (capital restant dû calculé), SCPI (saisie), crowdfunding et non coté (saisie), or (saisie ou cotation en euros) |
| **2.0** | Patrimoine complet (hors CTO et cryptos), graphiques complets. Pas de synchronisation entre appareils (décision du 06/12/2026) |

**Données :** cours automatiques seulement par des sources qui ne reçoivent que l'identifiant du titre (Yahoo, AMF) ; inflation par l'Insee (identifiant de la série) ; exposition des ETF recopiée par l'utilisateur depuis la fiche de l'indice chez son fournisseur ; tout le reste en saisie manuelle. Ni relais, ni base communautaire, ni lecture de sites (scraping).

**Toujours en attente :**
* ventilation des ETF (lot 3) : fiche « MSCI World Index » de MSCI, puis celles des autres indices ;
* PER (lot 4) : recherche à jour des règles fiscales avant rédaction.
