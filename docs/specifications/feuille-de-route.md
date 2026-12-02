# €scarcell — Feuille de route jusqu'à la V2 (révisée le 02/12/2026)

**Objectif (décision de l'utilisateur) :** rattraper Keep Your Folio (KYF), en s'inspirant fortement de ses idées, et sortir plus tôt les versions Linux et mobile.

**Limites de l'inspiration :** on reprend les idées (organisation, fonctions, ergonomie), jamais le code, les textes ou les visuels. La licence de KYF n'est pas connue.

**Ce qu'€scarcell garde en propre :**
* une application installée avec une base SQLite, des sauvegardes chiffrées et des migrations ;
* des calculs fiscaux exacts ;
* des sources tracées : chaque donnée garde son origine et sa date ;
* des faits, jamais de recommandation.

## Charte d'€scarcell (filtre pour toute fonction reprise de KYF)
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

| Version | Contenu |
| :--- | :--- |
| 0.6 | Fait : référentiel Euronext, fiche action et fondamentaux, critères et liste de surveillance, tracés. Plan de versements en pause. |
| **0.6.5** | Fait le 02/12/2026, en recette : menu latéral fixe et regroupé, thèmes jour et nuit, mise en page adaptée aux petits écrans, graphique agrandi pour tracer (PC), recherche globale Ctrl + K, mode démo |
| **0.7** | Version Linux (AppImage et .deb dans la CI), batteries de tests, sauvegarde chiffrée automatique vers un dossier choisi par l'utilisateur, avec points de restauration |
| **0.7.5** | Tableau de bord unifié : patrimoine, montant investi, variation du jour ; tableau de toutes les positions ; répartition par pays, secteur et entreprise ; courbe comparée aux indices et à l'inflation |
| **0.8** | PER (TMI, intérêt de défiscaliser, montant à verser), page Fiscalité (simulateurs PEA et PER), Google Finance en secours de Yahoo |
| **0.8.5** | Android en alpha : consultation et saisie, synchronisation par le fichier chiffré de sauvegarde (un appareil principal, le PC) |
| **0.9** | Historique : transactions, bilan annuel, frais, heatmap ; projection des dividendes ; batteries de tests |
| **0.9.5** | Imports Finary, Portfolio Performance et tableurs (association des colonnes par l'utilisateur, aperçu obligatoire), guide intégré et visite guidée |
| **1.0** | Android stable, présentation publique (hardware.fr, Reddit) |
| **1.5** | Assurance-vie (UC cotées, fonds euros, OPCVM en saisie), PEE et PERCOL (VL de l'AMF si accès ouvert), livrets bancaires et comptes à terme, fichier JSON des paramètres |
| **1.x** | Immobilier et crédits (capital restant dû calculé), SCPI (saisie), crowdfunding et non coté (saisie), or (saisie ou cotation en euros) |
| **2.0** | Patrimoine complet (hors CTO et cryptos), graphiques complets, synchronisation entre appareils |

**Données :** cours automatiques seulement par des sources qui ne reçoivent que l'identifiant du titre (Yahoo, Google Finance, AMF) ; tout le reste en saisie manuelle. Ni relais, ni base communautaire, ni lecture de sites (scraping).

**Toujours en attente :** reprise du plan de versements (DCA). Il faudra d'abord reproduire le problème avec l'utilisateur.
