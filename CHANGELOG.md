# Nouveautés

Toutes les versions d'€scarcell (anciennement Escarcelle). Le détail de chaque fonction est dans la [spécification](docs/SPEC.md).

## 0.8.5 — en cours

- **Android, lot 1** : application construite pour Android par la CI (APK de test arm64, signée avec la clé de débogage, à installer à la main). Une seule base de code : le cœur de l'application devient une bibliothèque commune au bureau et à Android. Sur Android, pas de sauvegarde automatique (pas de coffre) : la page Sauvegarde invite à la sauvegarde chiffrée à la demande. L'interface tient compte de la barre d'état et de la barre de navigation d'Android (le bouton du menu n'était plus accessible sous la barre d'état). Fiche d'une valeur sur téléphone : en-tête sous la barre d'état et blocs écrasés (graphique minuscule) corrigés. Icône de l'application sur Android, refaite à partir de l'icône actuelle (bouclier bleu, blanc, rouge) au lieu d'une ancienne version.
- Fiche d'une valeur : elle s'ouvre tout de suite avec les données enregistrées, puis le cours est mis à jour par Yahoo (l'ouverture attendait la réponse du réseau, lente surtout sur téléphone).

## 0.8.0 — 07/12/2026

- **Mon courtier** (lot 1) : formule de frais de courtage par plan (PEA, PEA-PME), utilisée par le rééquilibrage. Formules prêtes avec leur source et leur date : Fortuneo Starter (premier ordre du mois gratuit jusqu'à 500 €), Progress et Trader Pro, Bourse Direct, BoursoBank Découverte, Saxo, Trade Republic, banque traditionnelle (repère) ; ou grille personnalisée par tranches (fixe, pourcentage, minimum, plafond) avec un montant minimal d'ordre. Plafond légal de 0,50 % sur le PEA et le PEA-PME appliqué partout. Frais estimés affichés pour des ordres de 100 € à 10 000 €. Les anciens réglages de frais sont repris en grille personnalisée.
- **Mon versement** (lot 2) : le plan de versements revient sur les pages PEA et PEA-PME, refait en trois questions (combien et à quel rythme, quoi acheter, chez quel courtier) avec une réponse en phrases qui se recalcule à chaque changement : titres à acheter, frais estimés selon la formule du courtier, ordre à passer en premier dans le mois, reste sur le compte espèces, nombre de versements pour atteindre vos proportions. Versement unique possible ; proportions actuelles proposées par défaut ; plan programmé (Trade Republic) sans frais ; un seul bouton « Enregistrer mon plan ». Le total des ordres et des frais ne dépasse jamais le versement.
- **Saisie guidée des ETF MSCI World** (lot 3) : pour CW8, EWLD, DCAM, WPEA, WPEH et LWLD, les 23 pays et les 11 secteurs de l'indice sont prêts à remplir, avec un lien vers la page officielle de MSCI ; vous recopiez les pourcentages et leur date (aucun n'est fourni ni téléchargé). Une saisie sert à tous vos ETF du même indice. Provenance et date affichées ; « pensez à la mettre à jour » au-delà de 6 mois.
- **Page Fiscalité** (lot 4), menu Outils : onglet « Retrait du PEA » (l'ancienne page) et nouvel onglet **PER** : impôt en moins pour un versement, calculé complètement (barème 2026 des revenus 2025, quotient familial plafonné, décote), part déductible selon le plafond de votre avis d'impôt, coût net, tranche, rappel de l'imposition à la sortie. Vérifié sur les neuf exemples chiffrés de service-public.
- Rééquilibrage : l'ordre dont les frais seraient offerts s'il est passé en premier dans le mois est indiqué (les totaux ne comptent pas cette gratuité) ; un ordre sous le montant minimal du courtier n'est plus proposé.

## 0.7.5 — 05/12/2026

Notes complètes : [docs/notes-de-version/0.7.5.md](docs/notes-de-version/0.7.5.md).

- **Tableau de bord unifié** : patrimoine, montant investi, plus-value latente et **variation du jour** en tête ; une carte par enveloppe (Livrets, PEA, PEA-PME) qui ouvre sa page, à la place du camembert.
- **Variation du jour exacte** : cours et clôture précédente lus dans la même réponse de Yahoo Finance ; les lignes à cours saisi ou d'une séance antérieure sont écartées et listées ; « indisponible » plutôt qu'un chiffre faux. Migration de la base (schéma 20), couverte par les tests de compatibilité.
- **Page Positions** (menu Patrimoine) : toutes les lignes du PEA et du PEA-PME dans un seul tableau (plan, cours, valeur et poids, plus-value, variation du jour, secteur et pays), tri par colonne, filtre par plan, export CSV ; lecture seule.
- **Répartition « Tous les plans »** (par défaut) : PEA et PEA-PME ensemble par classe, secteur, pays et **entreprise** (même société dans les deux plans comptée une fois) ; livrets en option ; concentration (première entreprise, 5 premières, nombre d'entreprises pour la moitié des titres). La cible et le rééquilibrage restent par plan.
- **Euros constants** (page Évolution) : hausse des prix sur la période et total du patrimoine aux prix du dernier mois publié, d'après l'indice des prix à la consommation de l'Insee.
- **Repères** (page Évolution) : CAC 40 (dividendes réinvestis s'il est disponible, sinon sans dividendes, signalé), Euro Stoxx 50, STOXX Europe 600, MSCI World (ETF CW8) et S&P 500 (ETF ESE), en base 100 sur la période, avec les prix à la consommation ; graphique séparé, jamais superposé au patrimoine. Téléchargés à la demande (Insee : identifiant de la série ; Yahoo Finance : symboles), au plus une fois par jour, gardés hors ligne. Migration de la base (schéma 21).

## 0.7.0 — 04/12/2026

Notes complètes : [docs/notes-de-version/0.7.0.md](docs/notes-de-version/0.7.0.md).

- **Sauvegarde automatique** : à chaque fermeture, une sauvegarde chiffrée (même chiffrement que la sauvegarde manuelle) dans le dossier de votre choix ; mot de passe gardé par le coffre du système ; les 10 dernières sont gardées et restaurables depuis la page Sauvegarde ; rien n'est écrit si vos données n'ont pas changé.
- **Tests de compatibilité** : une base et une sauvegarde de chaque version publiée (0.3 à 0.6.5) s'ouvrent sans perte et donnent les mêmes résultats ; vérification de l'interface (svelte-check) dans l'intégration continue.
- **Version Linux** : paquets `.deb` et AppImage pour PC (x86_64) et **Raspberry Pi** 3 B+, 4 et 5 (Raspberry Pi OS 64 bits), construits par l'intégration continue et joints à chaque version ; tests de l'application aussi sous Linux. `SHA256SUMS.txt` couvre désormais tous les fichiers publiés.

## 0.6.5 — 02/12/2026

Notes complètes : [docs/notes-de-version/0.6.5.md](docs/notes-de-version/0.6.5.md).


- **Menu latéral regroupé** : Tableau de bord ; Patrimoine (Livrets, PEA, PEA-PME) ; Analyses (Analyse des actions, Répartition, Dividendes, Évolution du patrimoine) ; Outils (Retrait du PEA) ; en bas, Paramètres, Sauvegarde, Aide et à propos. Icônes, page affichée mise en évidence, dernière page rouverte au démarrage.
- **Fenêtre étroite** : sous 1 024 pixels, le menu se replie derrière le bouton ☰ du bandeau.
- **Thèmes clair et sombre**, ou celui de Windows (par défaut), dans Paramètres.
- Répartition, calendrier des dividendes, simulation d'un retrait et évolution du patrimoine ont leur propre page ; le tableau de bord garde la courbe d'évolution.
- Sauvegarde, restauration et effacement passent sur la page Sauvegarde ; version et nouvelles versions dans Aide et à propos.
- **Petits écrans** : €scarcell reste utilisable dans une fenêtre de 360 pixels de large ; cartes sur 2 puis 1 colonne, formulaires sur une colonne, grandes zones à toucher. Les grands tableaux n'affichent que leurs colonnes principales : toucher une ligne déplie les autres.
- **Graphique agrandi** : « Agrandir et tracer » ouvre la courbe en plein écran avec les outils de tracé à gauche ; dans la fiche, les tracés sont affichés sans outils. Échap annule la pose, puis referme.
- Correction : les boutons de fin de ligne (Modifier, Cours, ✕) déformaient la dernière colonne des tableaux.
- **Recherche partout (Ctrl + K)** : pages, lignes détenues, livrets, valeurs Euronext déjà téléchargées et actions rapides (actualiser les cours, faire une sauvegarde, basculer le thème), au clavier ; sans connexion.
- Correction : Échap ne ferme plus que la fenêtre du dessus (il fermait aussi la fiche d'une valeur).
- **Mode démo** : données fictives (livrets, PEA, PEA-PME, cours, sociétés) dans une base à part, recréée à chaque fois ; votre base reste fermée pendant la démo. Proposé au premier lancement, dans Paramètres et dans la recherche. Sans connexion, sans sauvegarde ni restauration.

## 0.6.0 — 02/12/2026

Notes complètes : [docs/notes-de-version/0.6.0.md](docs/notes-de-version/0.6.0.md).


- **Analyse des actions** : nouvelle page, liste locale des actions cotées en euros sur Euronext (téléchargée à la demande sur live.euronext.com, ou importée depuis le fichier du site), recherche hors ligne par nom, mnémonique ou ISIN, éligibilité indicative au PEA (pays de l'EEE, hors foncières SIIC) et au PEA-PME, statut modifiable à la main, valeurs détenues signalées.
- **Fiche d'une valeur** (depuis la recherche ou une ligne du PEA) : cours, éligibilité, position détenue, courbe, profil de la société, données fondamentales par exercice (récupérées sur Yahoo Finance tous les 30 jours au plus, corrigeables à la main) et ratios calculés par €scarcell (PER, rendement, marges, endettement, ROE, croissance), notes personnelles. Des faits, pas de conseil.
- **Mes critères et ma liste de surveillance** (page Analyse des actions) : critères personnels (aucun n'est fourni : vous créez les vôtres) évalués « respecté », « non respecté » ou « non évaluable » sur chaque valeur suivie, et sur le portefeuille (poids d'une ligne, d'un secteur, d'un pays, nombre de lignes) ; liste de surveillance alimentée depuis la recherche.
- **Si j'achète…** (fiche d'une valeur) : nombre d'actions, poids avant et après, capacité de versement restante, critères avant et après. Rien n'est enregistré.
- **Outils de tracé** sur la courbe de la fiche (page Analyse des actions) : ligne horizontale, droite, retracement de Fibonacci, rectangle, aimant sur l'ouverture, le plus haut, le plus bas ou la clôture, couleur et épaisseur, tracés enregistrés ; PRU affichable ou non.
- **Liste PEA-PME d'Euronext** : import du fichier des sociétés qui se déclarent éligibles ; statut « déclarée » ou « non déclarée » dans Analyse des actions.
- Fiche d'une valeur : secteur et industrie récupérés automatiquement ; petites courbes du chiffre d'affaires, du bénéfice et du dividende par action.
- €scarcell s'identifie sous son nom auprès de Yahoo Finance et d'Euronext (plus d'agent de navigateur).
- Liste des SIIC complétée (24 sociétés, à vérifier).
- Lignes du PEA et du PEA-PME : signalées « non éligible (indicatif) » d'après le référentiel.
- Liens (nouvelle version, notes de version, site d'une société) : ouverts dans le navigateur par défaut, et non plus dans la fenêtre d'€scarcell.
- Base de données : schéma version 19 (référentiel des valeurs, données fondamentales, critères et liste de surveillance, plan de versements, tracés).

## 0.5.0 — 01/12/2026

Notes complètes : [docs/notes-de-version/0.5.0.md](docs/notes-de-version/0.5.0.md).


- **Évolution du patrimoine** sur le tableau de bord : une valeur par fin de mois ; livrets reconstitués à partir des opérations ; PEA et PEA-PME d'après une valeur enregistrée à chaque actualisation des cours ou des valeurs passées saisies ; rien n'est inventé pour un mois sans valeur ; export CSV.
- **PEA-PME** : page dédiée (même moteur que le PEA : lignes, cours, dividendes, calendrier, répartition, retrait), import de l'export du courtier, plafond commun de 225 000 € avec le PEA (versements bruts, retraits sans effet), jauge et capacités restantes dans « Mon épargne », PEA-PME dans le tableau de bord.
- Correction : l'export PNG d'un graphique appliquait deux fois la mise à l'échelle (image tronquée).
- Base de données : schéma version 14 (valorisations du PEA et du PEA-PME).

## 0.4.0 — 30/11/2026

Notes complètes : [docs/notes-de-version/0.4.0.md](docs/notes-de-version/0.4.0.md).

- **Nouveau nom : €scarcell** (anciennement Escarcelle) et nouvelle icône ; données d'Escarcelle reprises au premier lancement, sauvegardes `.escarcelle` toujours restaurables.
- **Imports** : exports Moning, BoursoBank et Fortuneo (CSV ou Excel), historiques d'opérations, relevés de livret de la banque (export BoursoBank reconnu, intérêts crédités par la banque retenus).
- **Tableau de bord** : synthèse « Mon épargne » (épargne de précaution, plafond du PEA, répartition des livrets, diversification), masquage des montants.
- **PEA** : calendrier des dividendes, répartition et rééquilibrage, simulation d'un retrait et de son impôt.
- **Livrets** : intérêts cumulés, maximum de l'année, détail par année.
- **Sécurité** : sauvegarde chiffrée par mot de passe ; copie de sécurité automatique avant chaque import, restauration et mise à jour de la base.
- Base de données : schéma version 13 (migrations 8 à 13).

## 0.3 — stabilisation

- Compte-titres et PEA-PME retirés (code consultable sous l'étiquette `v0.2.0`).
- Historique des taux des livrets depuis 2020, contrôles de saisie côté Rust, code mort supprimé.
- Vérification des nouvelles versions désactivée par défaut ; intégration continue ; fiscalité testée contre des sources officielles.

## 0.2.0

- Première version publique : tableau de bord, livrets, PEA et compte-titres, dividendes, assemblées générales, analyse technique, exports CSV et PNG.
