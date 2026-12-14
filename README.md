<p align="center">
  <img src="docs/images/logo.svg" alt="Logo €scarcell" width="120">
</p>

<h1 align="center">€scarcell</h1>

<p align="center">
  <strong>Logiciel libre, gratuit et local pour suivre ses livrets réglementés, son PEA et son PEA-PME.</strong><br>
  Vos données restent sur votre ordinateur : pas de compte, pas de serveur, pas de connexion à votre banque.
</p>

> [!NOTE]
> **Projet en pause** (décembre 2026). Le développement reprendra plus tard. La dernière version publiée (0.8) reste utilisable, mais aucune nouvelle fonction ni correction n'est prévue pour l'instant.

<p align="center">
  <a href="https://github.com/ChatCarbo/escarcell/actions/workflows/ci.yml"><img src="https://github.com/ChatCarbo/escarcell/actions/workflows/ci.yml/badge.svg" alt="Intégration continue"></a>
  <a href="https://github.com/ChatCarbo/escarcell/releases/latest"><img src="https://img.shields.io/github/v/release/ChatCarbo/escarcell?label=version" alt="Dernière version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-blue" alt="Licence GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://github.com/ChatCarbo/escarcell/releases/latest"><strong>Télécharger (Windows, Linux, Raspberry Pi)</strong></a> ·
  <a href="docs/GUIDE.md">Guide d'utilisation</a> ·
  <a href="CHANGELOG.md">Nouveautés</a>
</p>

---

€scarcell répond à des questions simples, avec des calculs exacts et expliqués :

- *Combien m'ont rapporté mes livrets, et quel jour verser ou retirer pour ne rien perdre ?*
- *Que vaut mon PEA, que me rapportent mes dividendes, et quand vais-je les toucher ?*
- *Mon épargne est-elle bien répartie, et où placer mon prochain versement ?*
- *Combien d'impôt paierais-je si je retirais de l'argent de mon PEA ?*
- *Cette action est-elle éligible au PEA, et respecte-t-elle mes propres critères ?*

> **Nouveau nom.** €scarcell s'appelait *Escarcelle* avant la 0.4. Vos données sont reprises automatiquement (voir [Ancien nom](#ancien-nom--escarcelle)).

## Fonctionnalités

### Tableau de bord
- **Mon épargne** : épargne de précaution par rapport à votre objectif, versements du PEA par rapport au plafond de 150 000 €, livrets bien ou mal répartis selon leur taux, composition et diversification du PEA. Des faits vérifiables, chacun avec sa règle, pas de conseil.
- **Évolution du patrimoine** mois par mois (livrets, PEA, PEA-PME), sans aucune valeur inventée, et en **euros constants** (indice des prix de l'Insee).
- **Repères** en base 100 sur la même période : CAC 40, Euro Stoxx 50, STOXX Europe 600, MSCI World et S&P 500 (ETF en euros), prix à la consommation ; sur leur propre graphique, jamais superposés à votre patrimoine.
- **Chiffres clés** : patrimoine, montant investi, plus-value latente et **variation du jour**, exacte ou « indisponible », avec sa séance ; une carte par enveloppe (intérêts estimés de l'année, plus-value, dividendes nets).
- **À venir** : détachements de dividendes et assemblées générales des 45 prochains jours.
- **Masquer les montants** en un clic, pour partager une capture d'écran.

### Livrets réglementés (Livret A, LDDS, LEP)
- Soldes, plafonds et intérêts calculés par quinzaines, avec l'historique officiel des taux depuis 2020.
- Intérêts cumulés, maximum possible de l'année, détail année par année.
- **Le bon jour pour verser ou retirer**, avec une frise des quinzaines et le gain en euros d'une meilleure date.
- Répartition conseillée d'un versement ou d'un retrait entre vos livrets.
- **Import du relevé de votre banque** (CSV ou Excel, export BoursoBank reconnu tel quel) : le livret est reconnu, les intérêts crédités par la banque sont retenus, et le solde final est celui de la banque.

### PEA
- Lignes, cours automatiques, plus ou moins-values, dividende net après retenue à la source du pays.
- **Import en un clic** des exports Moning, BoursoBank et Fortuneo (CSV ou Excel), ou d'un historique d'opérations : les PRU sont recalculés, frais compris.
- **Calendrier des dividendes** : détachements des 12 prochains mois (annoncés ou estimés), dividendes perçus, histogramme par mois.
- **Positions** : toutes les lignes du PEA et du PEA-PME dans un seul tableau, triable et exportable, avec la variation du jour.
- **Répartition de tous les plans** par classe, secteur, pays et **entreprise** (une société détenue dans les deux plans comptée une fois), livrets en option, et concentration en trois chiffres.
- **Répartition et rééquilibrage** par plan : classe d'actifs, secteur, pays ou ligne ; allocation cible avec tolérance ; répartition de votre prochain versement en nombre entier de titres, frais compris selon la formule de votre courtier (Fortuneo, Bourse Direct, BoursoBank, Saxo, Trade Republic ou grille personnalisée, plafond légal de 0,50 % sur le PEA) ; ventes en option.
- **Mon versement** : combien acheter de chaque valeur à votre prochain versement (une fois, chaque mois ou chaque trimestre), en trois questions, frais du courtier compris, réponse en phrases ; sans vente.
- **Fiscalité** : simulation d'un retrait du PEA (part de gain, impôt sur le revenu, prélèvements sociaux, net perçu, clôture avant 5 ans) et d'un versement sur un PER (impôt en moins calculé complètement : barème, quotient familial, décote).
- **Courbes et analyse technique** : ligne, chandeliers, barres, Heikin Ashi ; moyennes mobiles, Bollinger, RSI, MACD, volumes, supports et résistances ; signaux expliqués en clair.

### Analyse des actions
- **Liste des actions cotées en euros sur Euronext**, téléchargée à la demande puis consultable hors ligne : recherche par nom, mnémonique ou ISIN, éligibilité indicative au PEA et au PEA-PME.
- **Fiche d'une valeur** : cours, courbe, profil de la société, données fondamentales sur 10 ans et ratios calculés (PER, rendement, marges, endettement, ROE, croissance), notes personnelles.
- **Vos critères** et votre **liste de surveillance** : chaque valeur suivie est évaluée « respecté », « non respecté » ou « non évaluable ». Aucun critère n'est fourni : vous créez les vôtres.
- **Si j'achète…** : poids de la ligne avant et après, capacité de versement restante, critères avant et après.
- **Outils de tracé** sur la courbe : lignes, droites, retracement de Fibonacci, rectangles, aimant sur les cours.

### Interface
- **Menu regroupé** : Patrimoine, Analyses, Outils ; €scarcell rouvre la dernière page affichée.
- **Thèmes clair et sombre**, ou celui du système.
- **Recherche partout (Ctrl + K)** : une page, une de vos lignes, un livret, une valeur Euronext ou une action rapide, au clavier, sans connexion.
- **Fenêtre étroite** : le menu se replie et les tableaux n'affichent que l'essentiel, jusqu'à 360 pixels de large.
- **Mode démo** : découvrez l'application avec des données fictives, sans toucher à vos données ni vous connecter à Internet.

### Vos données
- **Sauvegarde chiffrée** par mot de passe (Argon2id et XChaCha20-Poly1305), restauration, effacement.
- **Sauvegarde automatique** à chaque fermeture, chiffrée, dans le dossier de votre choix (clé USB, OneDrive…), avec les 10 derniers points de restauration.
- **Copie de sécurité automatique** avant chaque import, restauration et mise à jour de la base.
- **Exports** en CSV (Excel) et en image PNG.

## Captures d'écran

Captures faites en **mode démo** : toutes les données sont fictives.

### Tableau de bord et synthèse « Mon épargne »
![Tableau de bord en mode démo : synthèse Mon épargne (épargne de précaution, plafonds du PEA et du PEA-PME, livrets, composition et diversification), chiffres clés et évolution du patrimoine](docs/images/tableau-de-bord.png)

### PEA
![Page PEA : valeur, investi, plus-value, dividendes et rendement, puis les lignes avec cours, valeur, variation sur un an et rendement](docs/images/pea.png)

### Analyse des actions et fiche d'une valeur
![Analyse des actions : recherche dans la liste Euronext, critères personnels et tableau de suivi de la liste de surveillance](docs/images/analyse-des-actions.png)

![Fiche d'une valeur : cours, éligibilité indicative, courbe sur un an avec moyennes mobiles, supports, volumes, RSI et MACD, bouton Agrandir et tracer](docs/images/fiche-valeur.png)

### Évolution du patrimoine
![Courbe mois par mois des livrets, du PEA, du PEA-PME et du total](docs/images/evolution.png)

### Livrets
![Livrets : soldes, plafonds et intérêts du LEP, du Livret A et du LDDS, nouveau virement et frise des quinzaines](docs/images/livrets.png)

### Thème sombre
![Paramètres en thème sombre : mode démo, choix du thème, règle de diversification et retenues à la source](docs/images/theme-sombre.png)

<details>
<summary><strong>Autres écrans</strong> : PEA-PME, répartition, dividendes, retrait du PEA, paramètres, sauvegarde, aide</summary>

#### PEA-PME
![Page PEA-PME : trois lignes, chiffres clés et boutons vers la répartition, le calendrier des dividendes et la simulation d'un retrait](docs/images/pea-pme.png)

#### Répartition et rééquilibrage
![Répartition du PEA par classe d'actifs : anneau, tableau et allocation cible](docs/images/repartition.png)

#### Calendrier des dividendes
![Dividendes des 12 prochains mois, estimés d'après les détachements passés](docs/images/dividendes.png)

#### Simulation d'un retrait du PEA
![Simulateur de retrait : montant, date, valeur du plan, versements et date d'ouverture](docs/images/retrait-pea.png)

#### Paramètres
![Paramètres en thème clair : mode démo, thème, règle de diversification, retenues à la source](docs/images/parametres.png)

#### Sauvegarde
![Page Sauvegarde en thème sombre : sauvegarde chiffrée, restauration et effacement, désactivés en mode démo](docs/images/sauvegarde.png)

#### Aide et à propos
![Aide et à propos : version, mention, liens vers la documentation et vérification des nouvelles versions](docs/images/aide.png)

</details>

## Installation

### Windows 10 et 11

1. Téléchargez l'installateur `Escarcell_x.y.z_x64-setup.exe` sur la page [Versions](https://github.com/ChatCarbo/escarcell/releases/latest).
2. Lancez-le. L'installateur n'est pas signé : si Windows affiche « Windows a protégé votre ordinateur », cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.
3. Ouvrez €scarcell depuis le menu Démarrer.

Un installateur `.msi` est aussi proposé, pour un déploiement géré.

### Linux (PC)

Ubuntu 22.04 ou plus récent, Debian 12, Linux Mint 21 et leurs dérivées. Sur la page [Versions](https://github.com/ChatCarbo/escarcell/releases/latest) :

- **Paquet .deb** (Debian, Ubuntu, Mint) : téléchargez `Escarcell_x.y.z_amd64.deb`, puis
  ```sh
  sudo apt install ./Escarcell_x.y.z_amd64.deb
  ```
  €scarcell apparaît dans le menu des applications (catégorie Bureautique ou Finance).
- **AppImage** (toute distribution, sans installation) : téléchargez `Escarcell_x.y.z_amd64.AppImage`, puis
  ```sh
  chmod +x Escarcell_x.y.z_amd64.AppImage
  ./Escarcell_x.y.z_amd64.AppImage
  ```
  Si l'AppImage refuse de démarrer en parlant de FUSE : `sudo apt install libfuse2` (Ubuntu 22.04) ou `libfuse2t64` (Ubuntu 24.04).

### Raspberry Pi

Raspberry Pi 3 B+, 4 ou 5 sous **Raspberry Pi OS 64 bits** (Debian 12 ou plus récent). Sur un Pi 3, le démarrage est lent, puis l'utilisation reste fluide ; un Pi 4 ou 5 est plus confortable. Le Raspberry Pi OS 32 bits n'est pas pris en charge.

```sh
sudo apt install ./Escarcell_x.y.z_arm64.deb
```

Ou l'AppImage `Escarcell_x.y.z_aarch64.AppImage`, comme sur PC.

La **sauvegarde automatique** garde son mot de passe dans le trousseau du système (GNOME Keyring, KWallet), présent sur les bureaux courants. Sans trousseau, elle ne peut pas être activée ; tout le reste fonctionne.

### Depuis le code source

Voir [Compiler et lancer](docs/COMPILER.md) : Rust 1.77 ou plus, Node.js 20 ou plus, puis `npm run tauri build`.

## Premiers pas

Pour faire le tour sans rien saisir : **Découvrir avec des données fictives** au premier lancement, ou **Paramètres → Mode démo**.

1. **Livrets** : cliquez sur « J'ai un Livret A » (ou LDDS, LEP), puis saisissez vos virements, ou **Importer un relevé…** avec l'export de votre banque.
2. **PEA** : **Importer…** avec l'export de votre courtier (Moning, BoursoBank, Fortuneo), ou ajoutez vos lignes une à une, puis **Actualiser les cours**.
3. **Tableau de bord** : dans « Mon épargne », renseignez votre objectif d'épargne de précaution et le total de vos versements sur le PEA.
4. **Sauvegarde** : faites une première **sauvegarde chiffrée**.

Le [guide d'utilisation](docs/GUIDE.md) détaille chaque écran.

## Vos données sont protégées

- Tout est enregistré dans un seul fichier sur votre ordinateur (sous Windows : `%APPDATA%\fr.chatcarbo.escarcell\escarcell.db` ; sous Linux : `~/.local/share/fr.chatcarbo.escarcell/escarcell.db`).
- **Copie de sécurité automatique** dans le même dossier (`escarcell-avant-…db`, les 5 dernières de chaque sorte), juste avant un **import**, une **restauration** et chaque **mise à jour de la structure de la base** lors d'une nouvelle version. Sans copie réussie, la mise à jour n'est pas faite.
- **Restauration** de n'importe laquelle de ces copies, ou d'une sauvegarde chiffrée, depuis la page **Sauvegarde**.
- Une base reste lisible par toutes les versions suivantes : chaque version ajoute ses changements sans effacer les données.

## Confidentialité et connexions réseau

€scarcell lit des données publiques (cours, dividendes), mais **ne transmet aucune de vos données**. Il se connecte seulement aux services suivants :

| Service | Quand | Ce qui est envoyé |
| :--- | :--- | :--- |
| Yahoo Finance | Pages PEA et PEA-PME, fiche d'une valeur : recherche d'un titre, cours, dividendes, courbes, secteur, données fondamentales. Page Évolution : historique des repères, seulement si vous cliquez sur « Télécharger les repères » ou « Actualiser » | Le nom, l'ISIN ou le symbole du titre (par exemple `MC.PA`), ou du repère (par exemple `^STOXX50E`). Jamais vos quantités, PRU ni montants. |
| Insee | Page Évolution, seulement si vous cliquez sur « Télécharger les repères » ou « Actualiser » (au plus une fois par jour) | L'identifiant de la série de l'indice des prix (001759970). |
| Euronext | Seulement si vous cliquez sur « Télécharger la liste » ou « Mettre à jour » (page Analyse des actions) | Une demande de la liste des actions. |
| GitHub | Seulement si vous activez « Vérifier les nouvelles versions » (**désactivé par défaut**), ou si vous cliquez sur « Vérifier maintenant » | Une demande de la liste des versions publiées. |

€scarcell s'y présente sous son nom (`escarcell/<version>`). Comme pour toute connexion à Internet, ces services voient votre adresse IP. Les pages Livrets et Tableau de bord, et la recherche Ctrl + K, fonctionnent hors ligne. En **mode démo**, €scarcell ne se connecte à rien. Les imports se font à partir de fichiers que vous choisissez : €scarcell ne se connecte jamais à votre banque.

## Ancien nom : Escarcelle

Le logiciel s'appelait **Escarcelle** avant la 0.4. Il a été renommé **€scarcell** en 0.4 pour ne pas être confondu avec un logiciel homonyme.

- **Vos données sont reprises** : au premier lancement, la base d'Escarcelle est copiée dans le dossier d'€scarcell. L'originale n'est pas modifiée. Une fois vos données vérifiées, vous pouvez désinstaller Escarcelle.
- Les sauvegardes chiffrées `.escarcelle` se restaurent normalement ; les nouvelles portent l'extension `.escarcell`.
- L'ancienne adresse `github.com/ChatCarbo/escarcelle` redirige vers ce dépôt. Pour mettre à jour un clone : `git remote set-url origin https://github.com/ChatCarbo/escarcell.git`

## Documentation

- [Guide d'utilisation](docs/GUIDE.md)
- [Nouveautés de chaque version](CHANGELOG.md)
- [Spécification](docs/SPEC.md)
- [Compiler et lancer](docs/COMPILER.md)
- [Publier une version](docs/PUBLIER.md)
- [Recette et journal des vérifications](docs/RECETTE.md)

## Feuille de route

| Version | Contenu |
| :--- | :--- |
| 0.4 (publiée) | Imports, relevés de livret, synthèse « Mon épargne », calendrier des dividendes, répartition et rééquilibrage, simulation d'un retrait, sauvegarde chiffrée, nouveau nom |
| 0.5 (publiée) | PEA-PME (plafond partagé de 225 000 €), évolution du patrimoine |
| 0.6 (publiée) | Analyse des actions (référentiel Euronext, fiche, ratios, critères, liste de surveillance), outils de tracé |
| **0.6.5** (publiée) | Interface : menu regroupé, thèmes clair et sombre, petits écrans, recherche Ctrl + K, mode démo |
| **0.7** (publiée) | Version Linux (PC et Raspberry Pi), sauvegarde automatique chiffrée, tests de compatibilité |
| **0.7.5** (publiée) | Tableau de bord unifié et variation du jour, page Positions, répartition de tous les plans par entreprise, euros constants et repères de marché |
| **0.8** (publiée) | Frais des courtiers, plan de versements « Mon versement », saisie guidée des ETF MSCI World, page Fiscalité avec simulation d'un versement sur un PER |
| 0.8.5 | Android (première version de test), autonome : vos données passent d'un appareil à l'autre par la sauvegarde chiffrée |
| 0.9 | Historique des opérations, bilan annuel, projection des dividendes |
| 1.0 | Android stable |

Le détail est dans la [spécification](docs/SPEC.md#9-feuille-de-route).

## Développement

```
crates/escarcell-core   Calculs (livrets, imports, dividendes, répartition, retrait du PEA, recherche, données de démo…), sans dépendance ni réseau
app/src-tauri           Application de bureau Tauri v2 (Rust) : base SQLite, cours, commandes
app/src                 Interface Svelte 5
docs/                   Documentation
.github/                Intégration continue (format, lint, tests) et modèle d'issue
```

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings
cargo test                       # cœur de calcul : 265 tests, sans réseau
cd app/src-tauri && cargo test   # application : 111 tests, dont la compatibilité des bases de chaque version publiée
cd .. && npm install && npm run tauri dev
```

Ces vérifications tournent sur GitHub à chaque envoi.

Principes : montants en centimes, aucun flottant pour l'argent, chaque règle couverte par un test, aucun code mort. Les règles sont testées contre les textes officiels (BOFiP, service-public.fr) cités dans `tests/fiscalite.rs` et `tests/reference.rs` ; `tests/proprietes.rs` compare le moteur des livrets à un oracle indépendant sur 600 scénarios générés ; `tests/robustesse.rs` vérifie qu'aucun calcul ne plante sur des données vides ou mal formées.

Un problème ? Ouvrez une [issue](https://github.com/ChatCarbo/escarcell/issues/new?template=probleme.md), avec si possible la source du bon résultat (relevé, service-public.fr, BOFiP).

## Avertissement

€scarcell fournit des calculs et des simulations à titre informatif. Il ne remplace ni un conseiller en investissements financiers (CIF) ni l'administration fiscale. La répartition proposée est une aide à la décision, pas un conseil : aucun ordre n'est transmis. L'analyse technique décrit le passé et ne constitue pas un conseil d'achat ou de vente.

## Licence

Copyright © 2026 ChatCarbo

€scarcell est un logiciel libre distribué sous licence [GNU GPL v3.0 ou ultérieure](LICENSE). Vous pouvez l'utiliser, l'étudier, le modifier et le redistribuer. Toute version modifiée que vous distribuez doit rester sous la même licence, avec son code source.

Les cours de bourse affichés proviennent de Yahoo Finance et ne sont pas couverts par cette licence.
