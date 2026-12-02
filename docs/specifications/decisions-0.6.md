# €scarcell 0.6 — décisions prises au développement

Ce document complète `specifications-0.5-0.6.md`. En cas de désaccord, il fait foi.

**Organisation des pages (01/12/2026, décisions de l'utilisateur)** :
- la page « Recherche » s'appelle **Analyse des actions** ;
- les **critères personnels et la liste de surveillance** sont sur la page Analyse des actions, sous la recherche (section « Mes critères et ma liste de surveillance ») : ils servent à **choisir de nouvelles valeurs**, pas à juger les lignes détenues. Ils ne sont plus dans le Tableau de bord. Le tableau ne montre que les valeurs suivies ; les critères sur le portefeuille sont repliés en bas de la section ;
- les **outils de tracé** ne sont que sur la courbe de la fiche ouverte depuis Analyse des actions (pas sur les pages PEA et PEA-PME) ;
- le **plan de versements** est en pause (retiré de l'interface, voir plus bas).

## 01/12/2026 — lot 1 (référentiel Euronext)

**Prix en millionièmes, pas de `rust_decimal`.** Cours, historique et prix des tracés restent en millionièmes entiers (`i64`, type `Price`), comme dans le reste du code. C'est exact jusqu'à 6 décimales, donc sans perte pour les cotations au 1/10 000 €. Le cœur reste sans dépendance. Partout où la spécification dit `Decimal` stocké en `TEXT`, il faut lire : millionièmes entiers, stockés en `INTEGER` (les prix des tracés sont stockés en texte exact dans le JSON des points). Pour les comptes des sociétés (lot 3), voir la section « lot 3 » ci-dessous.

**Noms en français.** Les tables et les colonnes gardent la convention du code : `instruments` (mnemonique, statut_pea, statut_pme, forcage_pea, forcage_pme, disparue_le, maj), migration 15.

**Format réel de la liste d'Euronext**, vérifié sur l'export du 01/12/2026 :
- CSV séparé par `;`, encodé en UTF-8 avec BOM ;
- en-tête `Name;ISIN;Symbol;Market;Currency;"Open Price";…;"Closing Price DateTime"` (15 colonnes) ;
- trois lignes de titre : « European Equities », la date (« 01 Dec 2026 »), un avertissement ;
- la colonne **Market contient des noms de marché, pas des MIC** (« Euronext Paris », « Euronext Growth Paris », « Oslo Børs »…). Une ligne peut citer plusieurs places : « Euronext Paris, Brussels », « Euronext Growth Paris, Brussels ».

**Téléchargement direct vérifié.** Requête `POST https://live.euronext.com/pd_es/data/stocks/download?mics=dm_all_stock`, avec le corps `args[fe_type]=csv`, `args[fe_decimal]=.` et `args[fe_date_format]=d/m/Y`, et l'agent `escarcell/<version> (+https://github.com/ChatCarbo/Escarcell)`. Réponse 200 et même fichier que l'export du site (test du 01/12/2026 depuis le poste de l'utilisateur). Page Analyse des actions : bouton « Télécharger la liste », avec l'import d'un fichier en secours.

**Périmètre de la liste.**
- Seules les cotations en **EUR** sont gardées. C'est un **choix de périmètre d'€scarcell, et non une règle légale** (correction du 01/12/2026) :
  - l'éligibilité au PEA dépend du **siège de la société** (Union européenne, ou Islande, Norvège, Liechtenstein), et non de la devise de cotation. Une société norvégienne cotée en NOK à Oslo est légalement éligible ;
  - la plupart des courtiers français ne proposent toutefois que des titres en euros, et €scarcell ne gère pas les devises (cours, PRU et plafonds sont en euros) ;
  - les 298 lignes hors euro écartées peuvent donc contenir des valeurs éligibles. La documentation et la page Analyse des actions l'indiquent : « Les titres cotés dans une autre devise que l'euro ne sont pas gérés par €scarcell, même s'ils peuvent être éligibles au PEA. »
  - Appliqué le 01/12/2026 : les messages de l'application qui disaient « un PEA ne contient que des titres cotés en euros » (ajout d'une ligne, actualisation des cours, import) disent maintenant « €scarcell ne gère que les titres cotés en euros ». Commentaires du code, SPEC.md et GUIDE.md corrigés de la même façon.
- Les marchés secondaires sont ignorés : Euronext Global Equity Market, EuroTLX et Trading After Hours. Ce sont des cotations de titres déjà cotés ailleurs, avec des mnémoniques préfixés (2AIR, 4AIR…).
- Résultat sur le fichier réel : 1 536 valeurs gardées, 298 lignes hors euro, 2 009 sur des marchés secondaires, 0 ISIN invalide.

**Table des places corrigée** (dans `params.rs`).
- Euronext Milan utilise le MIC **MTAA**, et non XMIL. Euronext Growth Milan utilise **EXGM**. Ces deux codes sont confirmés par les adresses de live.euronext.com.
- Ajouts : ALXB et MLXB (Growth et Access Bruxelles), ALXL et ENXL (Growth et Access Lisbonne), XESM (Growth Dublin), MERK (Growth Oslo), XOAS (Expand Oslo). Ces codes ne sont pas vérifiés. Ils servent seulement au symbole Yahoo, puisqu'il n'y a plus d'historique Euronext.

**Historique Euronext abandonné (01/12/2026).**
- L'adresse `getFullDownloadAjax` de la spécification renvoie une page HTML, et non un CSV.
- Sur la page d'une valeur, le bouton « Cours historiques » ne fait qu'exporter, côté navigateur, le tableau affiché : 5 séances, avec un en-tête en français (`Date, Ouverture, Haut, Bas, Clot., Vol.`).
- Le seul appel de données repéré, `intraday_chart/getDetailedQuoteAjax/{ISIN}-{MIC}/full`, renvoie un JSON **chiffré** (clés `ct`, `iv`, `s`). Le déchiffrer reviendrait à contourner une protection, ce que le principe 1 interdit. Le bloc `related-instruments-block-content/…/indices1` ne donne que les indices de la valeur, sans cours ni mention du PEA-PME.
- Conséquence : **Yahoo reste la seule source des cours et de l'historique.** Les sections 4.1 (historique en complément), 4.3 (« Historique »), 4.6 (historique incrémental et politique réseau de la file) et 4.7 (`HistoryProvider`) sont sans objet tant qu'Euronext ne publie pas d'export ouvert. Le code pur déjà écrit est gardé, sans être branché : la lecture d'un historique CSV et le calcul de la dernière séance (fériés d'Euronext). La table `cours` n'est pas modifiée.

**SIIC.** `catalogue/siic.toml` : 24 sociétés (01/12/2026), toutes **à vérifier** par l'utilisateur avant la release. 9 viennent de la liste de Meilleurtaux Placement (ISIN compris) ; 15 d'une liste historique des sociétés ayant opté pour le régime SIIC, avec l'année de l'option (ouvrage Springer, chapitre « French REITs »), leurs ISIN étant relevés dans la liste Euronext du 01/12/2026. Une société a pu quitter le régime depuis. Société de la Tour Eiffel, SFL et MRM sont absentes de la liste Euronext du 01/12/2026 (radiées ?). Une SIIC absente du fichier est marquée « probable » à tort ; le statut se corrige à la main.

**PEA-PME (appliqué le 01/12/2026).** Euronext publie la liste des émetteurs qui se déclarent éligibles en **classeur Excel** sur connect2.euronext.com (page « PEA-PME - list », lien depuis euronext.com/pea-pme ; version du 27/11/2026 : `liste_pea_pme_27_November_2026.xlsx`). Le nom du fichier change à chaque mise à jour : pas de téléchargement automatique (il faudrait lire le HTML de la page), mais un **import du fichier** depuis la page Analyse des actions. Lecture (`referentiel::lire_liste_pea_pme`) : toute cellule qui est un ISIN valide est retenue, les intitulés de colonnes n'étant pas connus ; moins de 10 ISIN : fichier rejeté. Les ISIN sont gardés (paramètre `pea_pme.isins`, avec la date d'import) et réappliqués à chaque mise à jour du référentiel : « déclarée » pour la liste, « non déclarée » pour les autres, « inconnue » tant qu'aucune liste n'est importée. Les statuts forcés restent prioritaires.

**Le forçage porte sur l'ISIN.** Un statut forcé s'applique à toutes les cotations d'un même ISIN, puisque l'éligibilité concerne la société.

**Lien avec les lignes du PEA et du PEA-PME.** Rapprochement par ISIN ; la cotation retenue est celle dont le symbole Yahoo est celui de la ligne, sinon Paris d'abord. Une ligne est signalée « non éligible (indicatif) » quand le référentiel le dit, et donne accès à la fiche de la valeur.

**Agent HTTP honnête (appliqué le 01/12/2026).** Toutes les requêtes portent l'agent `escarcell/<version> (+https://github.com/ChatCarbo/Escarcell)` (`cours::USER_AGENT`), au lieu de l'ancien `Mozilla/5.0 (…) Escarcell/<version>`. Test du 01/12/2026 depuis le poste de l'utilisateur : Yahoo (séries fondamentales et recherche) répond 200, comme Euronext. Le graphique (`v8/finance/chart`) n'a pas été testé séparément : à surveiller après la mise à jour.

## 01/12/2026 — lot 3 : unités des comptes des sociétés (appliqué)

**Problème.** Un `i64` va jusqu'à environ 9,2 × 10^18. En millionièmes, un chiffre d'affaires de 100 milliards d'euros vaut 10^17 et tient encore. Mais le **produit** de deux valeurs déjà en millionièmes dépasse vite la limite : par exemple DPA × nombre d'actions pour le taux de distribution, ou BPA × un ratio.

**Unités de stockage retenues** (table `fondamentaux`, migration 16) :
- **montants des comptes** (chiffre d'affaires, EBITDA, EBIT, résultat net, dette, trésorerie, capitaux propres) : **unités entières de la devise de publication** (`i64`, colonne `INTEGER`). Les comptes publiés sont arrondis au million ou au millier, donc aucune précision n'est perdue. Saisie et affichage en millions dans la fiche ;
- **nombre d'actions** : entier (`i64`) ;
- **montants par action** (BPA, DPA) : **millionièmes** (`i64`), comme les cours.

**Calculs (`escarcell-core::ratios`) :**
- tous les calculs intermédiaires se font en **`i128`** (multiplications et additions contrôlées) ;
- le résultat est ramené en millionièmes (`i64`), avec un **arrondi explicite** au plus proche et un **contrôle de dépassement**. Un dépassement donne `Ratio::Indisponible("valeurs hors des limites de calcul")`, jamais une valeur fausse ni un plantage ;
- la dette nette (soustraction) est contrôlée de la même façon ;
- seule la croissance annualisée (racine n-ième) passe par un `f64`, arrondi en millionièmes.

**Tests en place :** très grande capitalisation (100 milliards d'euros de chiffre d'affaires, 5 milliards d'actions, DPA de 10 €) sans dépassement ; très petite valeur cotée au 1/10 000 € (BPA de 0,004 €) sans perte ; dépassements forcés (BPA, dette nette, taux de distribution) rendus indisponibles.

## 01/12/2026 — lot 3 : récupération automatique depuis Yahoo (appliqué)

**Source vérifiée.** `GET https://query2.finance.yahoo.com/ws/fundamentals-timeseries/v1/finance/timeseries/{symbole}?type=…&period1=…&period2=…` répond 200 **sans cookie ni jeton** (test du 01/12/2026 depuis le poste de l'utilisateur, NRO.PA). Le parcours « cookie puis jeton » de la section 6.3 de la spécification n'est donc pas nécessaire.

**Format** : `{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"asOfDate":"2025-12-31","currencyCode":"EUR","reportedValue":{"raw":8.57175E8,"fmt":"857.17M"}}, …]}, …]}}`. Un point peut valoir `null` ; une série sans données n'a pas de tableau.

**Séries lues** : annualTotalRevenue, annualEBITDA, annualOperatingIncome, annualNetIncomeCommonStockholders, annualTotalDebt, annualCashAndCashEquivalents, annualStockholdersEquity, annualBasicAverageShares et annualDilutedAverageShares (le dilué remplace le nombre de base). Exercice = année de `asOfDate`. **Le dividende par action n'est pas dans ces séries** : il reste à saisir.

**Lecture sans `serde_json`.** Le cœur a son propre lecteur JSON (`escarcell-core::json`, sans dépendance). Les nombres y sont gardés en texte et convertis **exactement** en entiers (mantisse et exposant, `6.65379E8` → 665 379 000), jamais par un nombre à virgule. La lecture (`ratios::lire_series_yahoo`) est pure et testée sur une réponse d'exemple écrite à la main. Une structure inattendue (champ absent, valeur illisible, devises différentes dans un même exercice) fait rejeter toute la réponse : rien n'est enregistré.

**Cache et déclenchement** : à l'ouverture de la fiche si la dernière tentative a plus de 30 jours, ou par le bouton « Actualiser » ; jamais en arrière-plan. La date de tentative est notée **même en cas d'échec** : il n'y a pas de nouvel essai automatique avant 30 jours, et « Actualiser » reste possible. Une récupération n'écrit que des lignes `source = 'yahoo'` : les saisies manuelles ne sont jamais touchées.

**Messages** : « Données automatiques indisponibles — vous pouvez les saisir » (échec, données en cache conservées), « Yahoo Finance n'a pas de données pour cette valeur », « Symbole de cotation inconnu ».

**Profil de la société (appliqué le 01/12/2026)** : secteur (traduit en français) et industrie tirés de la recherche Yahoo (`v1/finance/search`, champs `sector` et `industry`), récupérés en même temps que les fondamentaux (même cache de 30 jours). Enregistrés avec `source = 'yahoo'` seulement si l'utilisateur n'a pas saisi son profil (une saisie manuelle remplace tout le profil et n'est jamais écrasée). Pays du siège et site web : à saisir (les obtenir demanderait `quoteSummary`, protégé par cookie et jeton).

**Petites courbes (appliqué le 01/12/2026)** : chiffre d'affaires, BPA et DPA, du plus ancien au plus récent exercice, dans la fiche (dès deux exercices connus).

## 01/12/2026 — lot 4 : critères personnels et liste de surveillance (appliqué)

**Tables en français** (migration 17) : `criteres` (id, nom, portee, mesure, operateur, seuil, enveloppe, actif, cree_le) et `surveillance` (isin, mic, note, ajoutee_le). Aucun critère n'est créé à l'installation ni par une migration (test « base vierge »).

**Ajout à la spécification : colonne `enveloppe`** (`PEA`, `PEA_PME` ou `TOUS`, par défaut `TOUS`) sur `criteres`. Elle indique le portefeuille évalué par un critère de portée « portefeuille » (section 7.2 : « par enveloppe ou sur PEA + PEA-PME »).

**Seuils** : nombres en millionièmes (un pourcentage saisi en % : 5 % → 50 000 ; un PER de 15 → 15 000 000 ; 10 lignes → 10 000 000), `oui`/`non` pour l'éligibilité, texte pour le secteur et le pays. Un seuil illisible ou une mesure absente du catalogue rend le critère « non évaluable ». Pour le texte et le oui/non, seuls « est » et « n'est pas » sont permis.

**Catalogue (21 mesures)** : PER, rendement, taux de distribution, marges opérationnelle et nette, dette nette / EBITDA, gearing, ROE, croissance sur 5 ans (chiffre d'affaires, BPA, dividende), exercices de dividende stable ou en hausse, cours, éligibilité PEA et PEA-PME, secteur, pays du siège ; pour le portefeuille : poids de chaque ligne, nombre de lignes, poids de chaque secteur, poids de chaque pays.

**Évaluation du portefeuille** : chaque ligne, secteur ou pays est évalué ; l'ensemble est respecté seulement si chaque élément l'est, non respecté dès qu'un élément ne l'est pas, sinon non évaluable (secteur ou pays inconnu, portefeuille vide). Secteur d'une ligne : celui de la fiche (profil saisi ou récupéré), sinon celui du profil du titre (corrigé à la main, sinon d'après Yahoo). Pays : celui de la ligne (code ISO, servant à la retenue à la source).

**Tableau de suivi : valeurs suivies seulement** (changement du 01/12/2026, l'utilisateur ayant jugé le suivi plus utile pour la recherche de nouvelles actions). Les lignes détenues n'y entrent plus d'office ; une ligne détenue suivie y figure avec son badge PEA ou PEA-PME. Sans appel réseau : derniers cours enregistrés et fondamentaux déjà récupérés. Pour cela, la fiche enregistre dans la table `cours` le cours qu'elle récupère (cotations en euros seulement) ; une valeur suivie dont aucune fiche n'a été ouverte a donc ses critères liés au cours « non évaluables » jusqu'à la première ouverture.

**Affichage** : ✓ respecté, ✗ non respecté, — non évaluable, sans couleur ; la valeur mesurée apparaît au survol.

## 01/12/2026 — lot 4 : simulation d'un achat (appliqué) et plan de versements (en pause)

**Simulation « Si j'achète X € »** : dans la fiche d'une valeur. Cours = dernier cours connu (ligne détenue, sinon cours enregistré par la fiche) ; sans cours, la simulation est refusée avec un message. L'« indicateur de diversification de la 0.4 » est rendu par deux faits simples : le nombre de lignes et le poids de la plus grosse ligne, avant et après. Les critères « portefeuille » sont évalués avant et après sur leur portefeuille (enveloppe de l'achat ou PEA + PEA-PME) ; un critère sur l'autre enveloppe est omis, l'achat ne le changeant pas.

**Plan de versements : EN PAUSE (décision de l'utilisateur, 01/12/2026).** Essayé dans l'application, il « ne fonctionne pas du tout » : il est **retiré de l'interface** (plus appelé depuis la page PEA ni PEA-PME). Tout le reste est **conservé** pour une reprise : le calcul `escarcell-core::versements` (testé), les commandes Tauri `plan_versements`, `enregistrer_cibles_versement` et `enregistrer_plan_versement`, les tables `cibles_versement` et `plans_versement` (migration 18, conservées pour ne pas casser les bases), et le composant `app/src/lib/PlanVersements.svelte`. La cause n'est pas encore analysée : à la reprise, commencer par reproduire le problème avec l'utilisateur (saisie de la cible, des réglages, affichage du résultat).

**Conception du plan (pour la reprise).**
- **Cible par valeur, propre au plan.** La spécification prévoyait de réutiliser les cibles de la 0.4, complétées par `target_allocation`. Les cibles de la 0.4 sont par catégorie (classe d'actifs, secteur, pays ou ligne) et ne donnent pas de poids par valeur dans tous les cas : le plan a donc sa propre table `cibles_versement` (enveloppe, isin, poids_micro). Paramètres dans `plans_versement` (enveloppe, montant_cents, frequence, ordre_min_cents, tolerance_micro, maj). La somme à 100 % est contrôlée au calcul, pas à l'enregistrement.
- **Lignes détenues sans cible** : elles ne reçoivent rien, ne comptent pas dans le total T du calcul, et sont signalées.
- **Algorithme** : celui de la section 7.5, avec ces précisions : le total T des manques porte sur toutes les lignes de la cible ; le retrait sous le minimum ne concerne que les lignes qui recevaient un montant ; en cas d'égalité, la plus petite ligne retirée est celle au plus petit montant théorique, puis la première dans l'ordre ; le reliquat s'arrête dès que le cours de la ligne au plus grand manque restant ne tient plus dans le reliquat.
- **Projection** : à cours constants, au plus 600 versements. **Plafond** : capacité restante de l'enveloppe (versements bruts), date du dernier versement au rythme du plan (`Date::plus_mois`), dernier versement plafonné.

## 01/12/2026 — lot 2 : outils de tracé (appliqué)

**Où** : seulement sur la courbe de la fiche ouverte depuis Analyse des actions (prop `outilsTrace` du composant `Graphique`). Les pages PEA et PEA-PME gardent leur courbe sans outils ; la ligne « Mon PRU » y est affichable ou non.

**Stockage** : table `traces` (migration 19 ; id, cle, outil `hline|trendline|fib|rect`, unite `daily|weekly|monthly`, points, style, visible, cree_le, maj). Clé : ISIN de préférence, sinon symbole. Points `[{"ts":…,"price":"64.52"}]` (prix en texte exact), style `{"color":"#rrggbb","width":1..6}`.

**Calcul** (`escarcell-core::traces`, testé) : aimantation OHLC (priorité H, L, C, O ; clôture seule possible), niveaux de Fibonacci, index de bougie (recherche dichotomique ; extrapolation à la cadence moyenne au-delà de la dernière bougie), prix d'une droite en entier exact, validation, points confondus (droite non dessinée et comptée « trop courte », rectangle et Fibonacci sur une bougie). L'interface reçoit une géométrie déjà calculée (commande `traces_graphique`) et l'aimant passe par la commande `aimanter`.

**Interface** : outils Curseur (Échap), Ligne horizontale (H), Droite (T), Fibonacci (F), Rectangle (R), aimant (M), affichage des tracés ; sélection d'un tracé par clic, couleur (6 au choix), épaisseur, suppression (Suppr). La pose se fait par une zone transparente `role="button"` posée sur la courbe pendant la pose (accessibilité : pas de clic sur le `<svg role="img">`) ; Entrée pose un point sur la séance survolée à son cours de clôture.

**Limites** : pas de pose au-delà de la dernière séance (une droite se prolonge quand même jusqu'au bord) ; l'unité mensuelle n'existe pas sur la courbe (jour et semaine seulement) ; Échap annule la pose mais ferme aussi la fiche (corrigé en 0.6.5).

## État de la 0.6 (01/12/2026)

Tous les lots sont faits, sauf le plan de versements (en pause, hors 0.6). **Avant la release** : passage de vérification par l'utilisateur (`npm run check`, page Analyse des actions : téléchargement de la liste, import de la liste PEA-PME, fiche, tracés, critères ; vérifier que les courbes s'affichent toujours avec le nouvel agent HTTP) et relecture de `catalogue/siic.toml`.
