# Guide d'utilisation d'€scarcell

€scarcell vous aide à suivre vos **livrets réglementés** (Livret A, LDDS, LEP), et votre **PEA**, directement sur votre ordinateur. Vos données ne quittent jamais votre machine : pas de compte à créer, pas de banque à connecter. €scarcell lit seulement des cours publics sur Internet, sans rien transmettre de vos données.

---

## Sommaire

1. [Installer et lancer €scarcell](#1-installer-et-lancer-escarcell)
2. [Découvrir l'écran](#2-découvrir-lécran)
3. [Suivre ses livrets](#3-suivre-ses-livrets)
4. [Choisir le bon jour pour verser ou retirer](#4-choisir-le-bon-jour-pour-verser-ou-retirer)
5. [Suivre son PEA](#5-suivre-son-pea)
6. [Dividendes, impôts et assemblées générales](#6-dividendes-impôts-et-assemblées-générales)
7. [Lire la courbe et l'analyse technique](#7-lire-la-courbe-et-lanalyse-technique)
8. [Sauvegarde, paramètres et nouvelles versions](#8-sauvegarde-paramètres-et-nouvelles-versions)
9. [Questions fréquentes](#9-questions-fréquentes)

---

## 1. Installer et lancer €scarcell

### Avec l'installateur

**Windows** : téléchargez `Escarcell_x.y.z_x64-setup.exe` depuis la page **Releases** du dépôt GitHub, lancez-le et suivez les étapes. €scarcell apparaît ensuite dans le menu Démarrer.

**Linux (PC)** : Ubuntu 22.04 ou plus récent, Debian 12, Linux Mint 21.
- Paquet `.deb` : `sudo apt install ./Escarcell_x.y.z_amd64.deb`, puis €scarcell dans le menu des applications.
- AppImage, sans installation : `chmod +x Escarcell_x.y.z_amd64.AppImage`, puis double-clic ou `./Escarcell_x.y.z_amd64.AppImage`. S'il manque FUSE : `sudo apt install libfuse2` (ou `libfuse2t64` sous Ubuntu 24.04).

**Raspberry Pi** (Pi 3 B+, 4 ou 5, Raspberry Pi OS **64 bits** ; démarrage lent sur un Pi 3) : `sudo apt install ./Escarcell_x.y.z_arm64.deb`, ou l'AppImage `aarch64`.

Les fichiers de chaque version sont accompagnés de `SHA256SUMS.txt`, pour vérifier un téléchargement : `sha256sum -c SHA256SUMS.txt --ignore-missing` sous Linux.

### Depuis le code source (Windows)

Installez une seule fois :
- **Rust** : https://rustup.rs
- **Node.js** (version LTS) : `winget install OpenJS.NodeJS.LTS`
- **Visual Studio Build Tools**, avec l'option « Développement Desktop en C++ »

Fermez et rouvrez PowerShell, puis dans le dossier `escarcell\app` :

```powershell
npm install
npm run tauri icon src-tauri/icons/logo.svg   # une seule fois
npm run tauri dev                             # lance €scarcell
npm run tauri build                           # crée l'installateur
```

La première compilation prend plusieurs minutes. L'installateur est créé dans `app\target\release\bundle\nsis\`.

---

## 2. Découvrir l'écran

À gauche, le menu, regroupé par thème :

| Groupe | Entrées | À quoi ça sert |
| :--- | :--- | :--- |
| | **Tableau de bord** | Vue d'ensemble : patrimoine, montant investi, plus-value, variation du jour, une carte par enveloppe, évolution, événements à venir |
| Patrimoine | **Livrets** · **PEA** · **PEA-PME** · **Positions** | Une page par enveloppe : virements et conseils de dates pour les livrets ; lignes, cours, dividendes et courbes pour les plans. Positions : toutes les lignes des deux plans dans un seul tableau |
| Analyses | **Analyse des actions** · **Répartition** · **Dividendes** · **Évolution du patrimoine** | Recherche et fiche des valeurs ; répartition et rééquilibrage ; calendrier des dividendes ; courbe mois par mois |
| Outils | **Fiscalité** | Simulation de l'impôt d'un retrait du PEA ; versement sur un PER |
| *(en bas)* | **Paramètres** · **Sauvegarde** · **Aide et à propos** | Thème et réglages ; sauvegarde, restauration et effacement ; version, nouvelles versions et documentation |

La page affichée est mise en évidence dans le menu, et son nom est rappelé dans le bandeau en haut de la fenêtre. Au redémarrage, €scarcell rouvre la dernière page affichée. Les boutons Précédent et Suivant de la souris reviennent aux pages déjà vues.

**Fenêtre étroite** (moins de 1 024 pixels de large) : le menu se replie, et les cartes passent sur deux colonnes, puis sur une seule sous 640 pixels. Les grands tableaux (lignes du PEA, comptes, historique des livrets, recherche, liste de surveillance) n'affichent alors que leurs colonnes principales : touchez une ligne pour voir les autres en dessous. Le bouton ☰, en haut à gauche, l'ouvre par-dessus la page ; il se referme quand vous choisissez une page, en cliquant à côté, avec la touche Échap ou en le faisant glisser vers la gauche.

Les pages **Dividendes** et **Fiscalité** (onglet Retrait du PEA) portent sur le PEA ou le PEA-PME : choisissez l'enveloppe en haut à droite. La page **Répartition** propose en plus **Tous les plans**, son choix par défaut. Depuis la page PEA ou PEA-PME, les boutons sous les lignes ouvrent ces pages directement sur la bonne enveloppe.

**Rechercher partout** : **Ctrl + K**, ou la loupe en haut à droite, ouvre une fenêtre de recherche. Tapez quelques lettres : une page (« impôt » trouve *Fiscalité*, « réglages » trouve *Paramètres*), une de vos lignes (nom, mnémonique ou ISIN : sa fiche s'ouvre), un de vos livrets, une valeur de la liste Euronext déjà téléchargée (sa fiche s'ouvre dans Analyse des actions), ou une action rapide : **Actualiser les cours**, **Faire une sauvegarde**, **Basculer le thème**. Flèches ↑ ↓ pour choisir, Entrée pour ouvrir, Échap pour fermer. La recherche porte sur vos données, sur l'ordinateur : rien n'est envoyé sur Internet. Au-delà de 5 valeurs trouvées, **Voir tout dans Analyse des actions** reprend la recherche sur cette page.

**Mode démo** : pour découvrir €scarcell sans saisir vos données, ou le montrer à quelqu'un, ouvrez **Paramètres → Mode démo** (ou tapez « démo » dans la recherche). Au tout premier lancement, quand €scarcell est encore vide, il est proposé d'emblée. Les livrets, lignes, cours et sociétés sont **fictifs** (« Démo Industrie SA »…). Un bandeau jaune le rappelle en haut de la fenêtre ; **Quitter la démo** vous ramène à vos données.
- Votre base réelle n'est pas ouverte pendant la démo : rien de ce que vous faites en démo ne la touche.
- La démo repart de zéro à chaque fois : vos modifications y sont perdues en la quittant.
- Pas de connexion à Internet en démo (cours, liste Euronext, nouvelles versions), et ni sauvegarde ni restauration.

**Échap** ferme seulement la fenêtre du dessus : la recherche, puis le graphique agrandi, puis la fiche, puis le menu.

**Thème** : clair, sombre, ou celui du système (par défaut), dans **Paramètres**. Le changement est immédiat.

Le numéro de version d'€scarcell est affiché dans **Aide et à propos**. Si vous y activez la vérification des nouvelles versions (désactivée par défaut), un bandeau vert vous signale au démarrage qu'une nouvelle version est publiée, avec un lien vers la page de téléchargement.

Tous les montants sont en euros, au format français (1 234,56 €). Les gains apparaissent en vert, les pertes en rouge.

---

### Chiffres clés et enveloppes

En haut du tableau de bord :
- **Patrimoine** : vos livrets et vos titres (PEA, PEA-PME) au dernier cours connu.
- **Investi dans les titres** : ce que vos titres vous ont coûté (quantité × prix de revient). Ce n'est pas le total de vos versements.
- **Plus-value latente** : ce que vos titres ont gagné ou perdu par rapport à ce coût, en euros et en %.
- **Variation du jour** : l'écart entre le dernier cours de chaque titre et la clôture de la séance précédente, avec la date et l'heure de la séance. Les livrets ne varient pas d'un jour à l'autre. Une ligne dont le cours est saisi à la main, ou dont la séance est plus ancienne, est mise de côté : « sur 12 lignes sur 14 » le signale, et passer la souris dessus en donne la liste. Juste après la mise à jour vers la 0.7.5, cliquez sur **Actualiser les cours** (page PEA) : la variation apparaît.

Dessous, une carte par enveloppe (Livrets réglementés, PEA, PEA-PME) donne sa valeur, sa part du patrimoine et, selon le cas, les intérêts estimés de l'année ou la plus-value, les dividendes nets et la variation du jour. Cliquez sur une carte pour ouvrir sa page.

### Mon épargne

Sous les cartes, le bloc **Mon épargne** résume la situation en faits vérifiables, chacun avec le critère qui le produit. Il ne donne ni note ni conseil.

| Ligne | Ce qui est affiché |
| :--- | :--- |
| Épargne de précaution | Total des livrets rapporté à votre objectif (« 82 % de 3 mois de revenu, soit 7 500 € »). **Définir un objectif** : montant fixe, ou revenu net mensuel × N mois, ou dépenses mensuelles × N mois (N de 1 à 12). Aucune méthode ne fait l'unanimité : 3 à 6 mois sont les valeurs les plus citées. |
| PEA | Versements rapportés au plafond légal de 150 000 €. Le total versé n'apparaît pas dans les exports de portefeuille : **Le renseigner** (avec la date d'ouverture). Sans saisie, il est calculé d'après les versements importés. |
| Livrets | « Répartition par taux respectée » si aucun euro n'est sur un livret moins rémunéré alors qu'un livret détenu mieux rémunéré a de la place ; sinon le montant et les deux livrets concernés. |
| Composition du PEA | Part en ETF et en actions, en valeur. |
| Diversification | « Diversifié » ou « Concentré » selon une règle affichée en clair : au moins 50 % en ETF larges (MSCI World, S&P 500…), ou au moins 10 actions sur au moins 5 secteurs sans ligne au-dessus de 20 %. Seuils modifiables dans Paramètres. **Voir les lignes et corriger** : le type, la case « ETF large » et le secteur de chaque ligne ; une correction n'est jamais écrasée. Le secteur vient de Yahoo Finance quand vous actualisez les cours. |

**Masquer les montants** (bouton en haut du tableau de bord) remplace tous les montants de l'application par « •••• € » et laisse les pourcentages : pratique pour une capture d'écran. Le choix est mémorisé.

## 3. Suivre ses livrets

### Déclarer ses livrets

Dans **Livrets**, trois cartes s'affichent : LEP, Livret A, LDDS. Pour chaque livret que vous possédez, cliquez sur **« J'ai un … »**.

### Saisir un virement

1. Choisissez **Versement** ou **Retrait**.
2. Choisissez le livret.
3. Indiquez la **date de valeur** (celle qui figure sur votre relevé, pas forcément le jour où vous avez fait le virement). €scarcell connaît les taux depuis le **1er février 2020** : pour un livret plus ancien, commencez par un **solde de départ** (voir ci-dessous).
4. Indiquez le montant, puis **Enregistrer**.

€scarcell refuse un versement qui dépasserait le plafond (22 950 € pour le Livret A, 12 000 € pour le LDDS, 10 000 € pour le LEP) et un retrait supérieur au solde. Le contrôle se fait **à la date de valeur** : un versement daté de 2021 est comparé au solde de 2021, sans les intérêts gagnés depuis.

> **Pour démarrer : le solde de départ.** Inutile de ressaisir des années de virements. Choisissez **Solde de départ**, puis indiquez le solde de votre dernier relevé annuel, **intérêts compris** (par exemple le solde au 31 décembre 2025), daté du **1er janvier** suivant (daté du 31 décembre, c'est pareil). Ce solde rapporte dès le 1er janvier, et il peut dépasser le plafond si les intérêts l'ont fait grossir. Saisissez ensuite les virements faits depuis. Un seul solde de départ par livret ; pour le changer, supprimez-le dans l'historique.

### Importer un relevé de votre banque

Sur la page **Livrets**, **Importer un relevé…** lit l'export de votre livret fait depuis le site de votre banque (CSV ou Excel). Le même fichier choisi depuis **Importer…** sur la page PEA est aussi reconnu.

1. **Livret** : reconnu au nom du compte quand le relevé le donne (BoursoBank : « LIVRET DEVELOPPEMENT DURABLE SOLIDAIRE » → LDDS) ; sinon, choisissez Livret A, LDDS ou LEP.
2. **Solde de départ** (facultatif) : l'argent présent avant la première opération du relevé. S'il est vide et que le relevé a une colonne de solde, €scarcell le déduit (solde le plus récent − somme des opérations du relevé). Sans solde de départ, un retrait peut être refusé faute de solde.
3. **Aperçu** puis **Importer** : chaque ligne est contrôlée comme un historique d'opérations (plafond, solde, doublons), avec une copie de sécurité avant l'enregistrement.

Lecture du relevé : un crédit est un versement, un débit un retrait. La **date de valeur** est retenue quand le relevé la donne, sinon la date d'opération. Les lignes sans date ou sans montant (titres, soldes, totaux) sont ignorées. Les **intérêts** (libellé contenant « intérêts », « inter. bruts », « rémunération » ou « capitalisation », ou catégorie « revenus d'épargne ») sont retenus tels que la banque les a crédités, pour chaque année terminée, et comparés au calcul d'€scarcell : le solde final est celui de la banque. L'export Excel ou CSV de BoursoBank est reconnu.

### Ce que vous voyez

Chaque carte affiche le **solde**, une **jauge** de remplissage du plafond, les **intérêts estimés** de l'année et les **intérêts cumulés** depuis votre première opération. **Détail par année** déplie, pour chaque année, le taux moyen appliqué, les intérêts et le solde au 31 décembre. Les intérêts sont ajoutés au solde chaque 31 décembre, comme le fait votre banque.

### Où verser, où retirer ?

Quand vous tapez un montant, €scarcell propose une répartition :
- pour un **versement** : d'abord le LEP (le mieux rémunéré), puis le Livret A, puis le LDDS, sans dépasser les plafonds ;
- pour un **retrait** : d'abord le livret le moins rémunéré ; à taux égal, le LDDS avant le Livret A (on garde plein le livret qui a le plus grand plafond).

Cette suggestion est calculée sur les soldes d'aujourd'hui, tous livrets confondus : elle ne dépend pas du livret choisi dans le formulaire.

### Corriger une erreur

Dans **Historique**, cliquez sur ✕ à côté du virement, puis sur **Confirmer ?**.

---

## 4. Choisir le bon jour pour verser ou retirer

Les livrets ne comptent pas les intérêts au jour près mais par **quinzaine** : du 1er au 15, et du 16 à la fin du mois.

### Les deux règles à retenir

🟢 **Versez avant le 15 ou avant la fin du mois.**
L'argent rapporte à partir du 16 ou du 1er suivant. Verser le 2 ou le 14 donne exactement le même résultat : inutile de se précipiter, mais ne laissez pas passer la fin de la quinzaine.

🔴 **Retirez le 1er ou le 16.**
Un retrait fait perdre toute la quinzaine en cours. Retirer le 14 coûte autant que retirer le 1er. En revanche, attendre le 16 fait gagner la quinzaine du 1er au 15.

### La frise colorée

Pendant la saisie, €scarcell dessine les jours autour de la date choisie :

| Couleur | Signification |
| :--- | :--- |
| 🟩 Vert | L'argent rapporte |
| 🟧 Orange | Versement en attente : il ne rapporte pas encore |
| 🟥 Rouge | Quinzaine perdue pour le montant retiré |
| ⬜ Gris | L'argent n'est pas sur le livret |
| ▼ | La date que vous avez choisie |
| ★ | La date limite (versement) ou la date conseillée (retrait) |

**Exemple : retrait de 2 400 € le 14 mars sur un Livret A à 1,70 %.**
Le message indique que ce montant ne rapporte plus depuis le 1er mars, et que si vous pouvez attendre le 16 mars, vous gagnez 1,70 €. Si vous avez besoin de l'argent tout de suite, retirer le 14 ou le 15 revient au même.

> **Attention aux dates de valeur** : un virement fait un vendredi 15 peut être daté du lundi 17 par votre banque. Prévoyez un ou deux jours ouvrés de marge.

---

## 5. Suivre son PEA

> €scarcell suit le **PEA** et, depuis la 0.5, le **PEA-PME** (page du même nom, voir plus bas). Le compte-titres n'est pas suivi.

€scarcell ne vous demande pas l'historique de vos achats : vous saisissez simplement ce que vous détenez, comme sur l'écran de votre banque.

### Ajouter une ligne au PEA

1. Dans **Ajouter une ligne**, tapez le nom, le mnémonique ou le code ISIN du titre : « LVMH », « MC », « FR0000121014 », « MSCI World »…
2. La liste se remplit pendant que vous tapez. Chaque résultat indique l'**éligibilité au PEA** :
   - **probable** : société européenne ;
   - **à vérifier** : ETF ou titre coté en Allemagne ;
   - **non** : société hors d'Europe.
3. Cliquez sur le bon titre (de préférence celui coté à **Paris**, en tête de liste). Sa courbe s'affiche pour vous aider à le reconnaître.
4. Saisissez la **quantité** et le **PRU** (prix de revient unitaire) tels qu'affichés par votre banque, puis **Ajouter**. Le PRU de la banque inclut déjà les frais de courtage : rien d'autre à saisir.

> L'éligibilité affichée est indicative. En cas de doute, vérifiez auprès de votre banque avant d'acheter.

### Le tableau des lignes

| Colonne | Signification |
| :--- | :--- |
| Quantité, PRU | Ce que vous avez saisi |
| Cours | Dernier cours connu, avec son heure |
| Valeur | Quantité × cours |
| +/− value | Valeur − (quantité × PRU), en euros et en % |
| 1 an | Évolution du cours sur les 12 derniers mois |
| Rend. | Rendement du dividende : dividende annuel ÷ cours |

En haut, deux rangées de chiffres :
- valeur, montant investi, plus ou moins-value, impôt (aucun tant que l'argent reste dans le plan) ;
- dividendes annuels bruts et nets, rendement et croissance moyenne du dividende.

En bas : un camembert de répartition de vos lignes.

### Les cours

- Ils se mettent à jour à l'ouverture de la page, puis **toutes les 5 minutes** tant que la page reste ouverte. Le bouton **Actualiser les cours** force une mise à jour. Les dividendes sont récupérés en même temps, une fois par jour.
- Ils viennent de Yahoo Finance et ont en général **environ 15 minutes de retard**.
- Si un titre n'a pas de cours, cliquez sur **Cours** (ou **saisir**) pour l'entrer vous-même.

### Modifier après un achat ou une vente

Cliquez sur **Modifier**, mettez à jour la quantité et le PRU affichés par votre banque, puis **Enregistrer**. Le menu **Pays** permet de corriger le pays de la société s'il est mal deviné (voir ci-dessous). Pour une ligne vendue entièrement, cliquez sur ✕ puis **Confirmer ?**.

Une ligne marquée **importée** est calculée à partir des achats et ventes d'un import CSV (voir ci-dessous) : sa quantité et son PRU ne se modifient pas à la main, seul son pays se corrige. La supprimer supprime aussi ses achats et ventes importés.

### Importer son portefeuille

Sur la page **PEA**, cliquez sur **Importer…** et choisissez un fichier exporté de votre banque ou de votre application de suivi : export CSV de **Moning**, export des positions de **BoursoBank**, export Excel « portefeuille simple » de **Fortuneo**, classeur **Excel** (.xlsx, .xls) ou OpenDocument (.ods), ou tout tableau qui contient, pour chaque titre, sa **quantité**, son **prix de revient (PRU)** et son **ISIN**, son **symbole** ou son **nom**. Rien à régler : €scarcell reconnaît seul le format, la ligne d'en-tête (même après des lignes de titre), les colonnes en français ou en anglais, la virgule ou le point décimal.

Un aperçu indique, titre par titre, ce qui va se passer : **Nouvelle** ligne, **Mise à jour** (ancienne et nouvelle quantité, ancien et nouveau PRU), **Inchangée**, ou **Erreur** (ISIN dont la clé est fausse, titre coté dans une autre devise que l'euro…). Les lignes de total et de liquidités sont ignorées. Cliquez sur **Importer** : tout est enregistré en une fois, après une copie de sécurité de vos données.

- Un titre déjà présent est retrouvé par son ISIN ou son symbole : sa quantité et son PRU sont remplacés, son pays est gardé.
- Les lignes de votre PEA absentes du fichier ne sont pas touchées, sauf si vous cochez « Supprimer aussi… ».
- Fortuneo écrit le mnémonique entre parenthèses (« TOTALENERGIES (TTE) ») : il sert à trouver le cours. Une ligne d'actions à prime de fidélité (« AIR LIQUIDE PF28 », ISIN provisoire) est retrouvée d'après son nom ; l'aperçu vous demande de vérifier.
- Un export de **PEA-PME** importé depuis la page PEA est refusé quand son titre l'indique : importez-le depuis la page **PEA-PME**. Ce n'est pas toujours indiqué : vérifiez que vous importez le bon export sur la bonne page.
- Un titre présent deux fois dans le fichier est regroupé (quantités additionnées, PRU moyen pondéré).
- Importer deux fois le même fichier ne change rien.
- Une **copie de sécurité** de vos données est faite avant chaque import, dans le dossier de données : en cas d'erreur, restaurez-la dans **Sauvegarde → Restaurer une sauvegarde** (fichier `escarcell-avant-import-…db`).

### Importer un historique d'opérations

Si le fichier choisi avec **Importer…** contient des **opérations datées** (colonnes date, compte, type : achats, ventes, dividendes, versements, retraits, et aussi les virements des livrets), €scarcell ouvre l'import détaillé. Le modèle de fichier se télécharge depuis cet écran.

1. **Colonnes** : reconnues seules si elles suivent le modèle ; sinon, associez chaque colonne à un champ et enregistrez cette correspondance sous un nom pour la prochaine fois.
2. **Aperçu** : *Valide* ; *Avertissement* (importée, à vérifier) ; *Erreur* (non importée : vente de plus de titres que vous n'en déteniez à cette date, retrait supérieur au solde…) ; *Doublon* (déjà enregistrée) ; *Non importée* (intérêts d'un livret de l'année en cours, ou compris dans le solde de départ).
3. **Importer** : les lignes retenues sont enregistrées toutes ensemble ou pas du tout.

Bon à savoir :

- Pour un achat ou une vente, le **montant est calculé** (quantité × prix) ; les **frais** s'ajoutent au PRU. Les lignes du PEA calculées ainsi sont marquées **importée** : leur quantité et leur PRU ne se modifient plus à la main.
- Les **intérêts des livrets** d'une année terminée sont retenus tels que la banque les a crédités : ils remplacent le calcul d'€scarcell pour cette année, qui reste affiché pour comparaison. Dans **Livrets → Détail par année**, ces années portent la mention *banque* ; **calcul** revient au calcul d'€scarcell.
- Pour un livret, €scarcell connaît les taux depuis le 1er février 2020 : remplacez les opérations plus anciennes par une ligne `solde`.

---

### Évolution du patrimoine

La page **Évolution du patrimoine** (menu Analyses) trace la valeur de votre épargne à la fin de chaque mois (1, 3 ou 5 ans, ou tout).

- **Livrets** : la courbe remonte jusqu'à votre première opération, à partir des versements et retraits enregistrés.
- **PEA et PEA-PME** : €scarcell ne connaît pas l'historique de vos achats. Il enregistre la valeur du plan à chaque **actualisation des cours** ; la courbe commence donc le jour de votre première actualisation. Pour remonter plus loin, ouvrez **Valeurs du PEA et du PEA-PME** et **ajoutez des valeurs passées**, par exemple la valeur au 31 décembre indiquée sur chaque relevé annuel de votre courtier.
- Un mois sans valeur reste vide : rien n'est inventé. Le total n'est tracé que lorsque toutes les enveloppes sont connues.
- La variation affichée compte vos versements : ce n'est pas un rendement.
- Le tableau de bord en affiche la courbe seule ; le lien **Détail, valeurs passées et export** ouvre la page.
- **Euros constants** : une fois l'indice des prix téléchargé (voir *Repères* ci-dessous), €scarcell indique de combien les prix ont augmenté sur la période, et la case **Montrer le total en euros constants** trace votre patrimoine ramené aux prix du dernier mois publié par l'Insee. On voit ainsi si l'épargne a suivi la hausse des prix. Le mois en cours reste vide : son indice paraît le mois suivant.

### Repères : marchés et inflation

Sous la courbe du patrimoine, le graphique **Repères** montre, sur la même période, des indices et des ETF en euros : **CAC 40** (dividendes réinvestis s'il est disponible, sinon sans dividendes, et c'est indiqué), **Euro Stoxx 50**, **STOXX Europe 600**, **MSCI World** (ETF Amundi CW8) et **S&P 500** (ETF BNP Paribas Easy ESE), ainsi que les **prix à la consommation** (Insee).

- **Télécharger les repères** récupère l'indice des prix et 10 ans d'historique, puis les garde sur votre ordinateur ; **Actualiser** les met à jour, au plus une fois par jour. Seul l'identifiant de la série est envoyé à l'Insee, et le symbole de chaque repère à Yahoo Finance.
- Cochez les repères à afficher (le choix est mémorisé). Chacun part de 100 au début de la période ; une phrase donne son évolution (« MSCI World : +34,9 % du 01/12/2023 au 04/12/2026 »).
- Ces courbes ne sont **jamais superposées à votre patrimoine** : votre courbe contient vos versements, et un versement n'est pas une performance. Pour comparer, regardez plutôt la plus-value de vos lignes.
- Un indice « hors dividendes » (CAC 40, Euro Stoxx 50, STOXX 600) progresse moins qu'un placement réel dans ces actions, qui touche les dividendes ; un ETF a ses frais déjà déduits.

### Toutes les positions

La page **Positions** (menu Patrimoine) réunit les lignes du PEA et du PEA-PME dans un seul tableau : plan, quantité, PRU, cours (« saisi » s'il est manuel), valeur et poids dans les titres, plus-value, variation du jour, secteur et pays (ceux de la répartition). Elle est en **lecture seule** : cliquez sur le plan d'une ligne pour la modifier sur sa page, et sur son nom pour ouvrir sa fiche.

- **Trier** : cliquez sur l'en-tête d'une colonne (Titre, Plan, Valeur, Plus-value, Jour, Secteur) ; un second clic inverse l'ordre. Par défaut, les plus grosses lignes en premier.
- **Filtrer** : Tous les plans, PEA ou PEA-PME ; le total sous le tableau suit le filtre.
- **Exporter en CSV** : les lignes affichées, avec leurs poids dans les titres et dans le patrimoine.

### Le PEA-PME

La page **PEA-PME** fonctionne exactement comme la page PEA, sur ses propres lignes : import de l'export de votre courtier, cours, dividendes. Le calendrier des dividendes, la répartition et la simulation d'un retrait s'ouvrent sur le PEA-PME depuis les boutons de la page, ou en choisissant PEA-PME sur ces pages.

- **Plafond** : les versements du PEA et du PEA-PME ne peuvent pas dépasser **225 000 € au total**, dont 150 000 € au plus sur le PEA. Un PEA rempli à 150 000 € laisse donc 75 000 € au PEA-PME ; un PEA-PME seul peut recevoir 225 000 €.
- Le plafond porte sur les **versements**, pas sur la valeur : les plus-values ne le consomment pas, et un retrait ne libère pas de place.
- Dans **Mon épargne** (tableau de bord), renseignez le total versé et la date d'ouverture de chaque plan : la ligne PEA-PME affiche le plafond commun et ce qu'il reste possible de verser sur chaque plan.

## 6. Dividendes, impôts et assemblées générales

Cliquez sur le **nom d'une ligne** : sa fiche s'ouvre au-dessus de la courbe.

### Les dividendes

| Donnée | Signification |
| :--- | :--- |
| Dividende / action, 12 derniers mois | Somme des dividendes **détachés** ces 12 derniers mois (période affichée), et rythme (annuel, semestriel, trimestriel) |
| Rendement | Dividende des 12 derniers mois ÷ cours actuel |
| Croissance | Hausse moyenne par an du total des dividendes d'une année civile complète, entre les années affichées (6 ans au plus). Pour le PEA : moyenne des lignes, pondérée par leur dividende |
| Prochain détachement | Date estimée d'après celle de l'an dernier : à confirmer sur le site de la société |

€scarcell compte ce qui a **déjà été versé**. Une hausse annoncée n'apparaît qu'une fois le dividende détaché : une application qui projette les prochains versements (Moning, par exemple) peut afficher un montant plus élevé. Exemple fin novembre 2026 : TotalEnergies a détaché 0,85 € trois fois puis 0,90 € (3,45 € sur 12 mois), alors que les acomptes annoncés sont de 0,90 € (3,60 € par an).

### Du brut au net

La fiche détaille ce que vous touchez vraiment sur un an :

1. **Dividende brut** : dividende par action × quantité.
2. **Retenue à la source** : prélevée par le pays de la société (0 % en France, 26,375 % en Allemagne, 15 % aux Pays-Bas…). Le pays est deviné à partir de l'ISIN ou de la place de cotation ; corrigez-le avec **Modifier** si besoin (par exemple Stellantis ou Airbus, cotées à Paris mais néerlandaises).
3. **Dividende net encaissé** : brut − retenue. Aucun impôt français tant que l'argent reste dans le PEA.

| 100 € de dividende brut | PEA |
| :--- | ---: |
| Société française | 100,00 € |
| Société néerlandaise (15 %) | 85,00 € |
| Société allemande (26,375 %) | 73,62 € |

> Dans un PEA, la retenue étrangère est **perdue** : il n'y a pas d'impôt français sur lequel la déduire. C'est pourquoi les actions françaises sont souvent privilégiées dans ces plans pour toucher des dividendes.

### Le calendrier des dividendes

La page **Dividendes** (menu Analyses) rassemble ce que vos lignes vous ont rapporté et ce qu'elles devraient rapporter.

- **À venir** : les détachements des 12 prochains mois, mois par mois, avec le montant net attendu. *Annoncé* : date et montant publiés par la source. *Estimé* : même date que l'an dernier et montant du même coupon l'an dernier ; si le dernier dividende a changé, le même changement est appliqué (TotalEnergies : acomptes passés de 0,85 € à 0,90 € → les suivants sont estimés à 0,90 €). Un changement de plus de 50 % (dividende exceptionnel) n'est pas appliqué. Les ETF capitalisants n'ont pas de dividende et n'apparaissent pas.
- **Dividendes détachés à enregistrer** : de 15 à 90 jours après un détachement, s'il n'y a pas d'opération correspondante, €scarcell propose de l'enregistrer, avec le montant net prérempli (quantité détenue aujourd'hui × dividende, moins la retenue à la source). Corrigez-le d'après votre relevé, puis **Enregistrer** ; **Ignorer** ne le propose plus.
- **Perçus** : les dividendes enregistrés (ou importés avec un historique d'opérations) ; ✕ en supprime un.
- **Année** : histogramme des dividendes nets par mois. En vert, les **perçus** : dividendes enregistrés, et dividendes détachés ces 12 derniers mois pas encore enregistrés (calculés avec la quantité détenue aujourd'hui) ; en bleu, les annoncés ; en bleu clair, les estimés.
- **Synthèse** : dividendes nets des 12 derniers mois et des 12 prochains, rendement sur la valeur actuelle et sur le prix de revient (PRU), et les lignes qui rapportent le plus.

### Répartition et rééquilibrage

En haut de la page **Répartition** (menu Analyses), choisissez **Tous les plans** (par défaut), **PEA** ou **PEA-PME**.

**Tous les plans** additionne le PEA et le PEA-PME, en lecture seule, selon quatre axes : **Classe d'actifs**, **Secteur**, **Pays** et **Entreprise**. Une même société détenue dans les deux plans (même ISIN) ne compte qu'une fois ; un ETF compte pour une seule entreprise, à son nom. **Inclure les livrets** ajoute une catégorie « Livrets réglementés » sur chaque axe (décoché par défaut). Sur l'axe Entreprise, trois faits mesurent la **concentration** des titres : la part de la première entreprise, celle des 5 premières, et le nombre d'entreprises qui font la moitié des titres. Ce ne sont pas des jugements. Pour fixer une cible ou préparer un versement, choisissez un plan : un versement se fait toujours dans un plan précis.

Sur un plan, la page montre votre épargne selon cinq axes : **Enveloppe** (livrets, PEA), **Classe d'actifs** (actions, ETF), **Secteur**, **Pays** et **Ligne**. La part *Inconnu* est toujours affichée.

- **Secteur** : celui des actions vient de Yahoo Finance ; corrigez-le dans « Mon épargne » (tableau de bord). **Pays** : d'après l'ISIN ou la place de cotation ; corrigez-le en modifiant la ligne.
- **ETF** : un ETF n'a ni secteur ni pays unique. Sur l'onglet Secteur ou Pays, **Ventiler…** permet de saisir ses parts. Le reste jusqu'à 100 % est compté *Non ventilé*.
- **Saisie guidée** (ETF suivant le MSCI World : CW8, EWLD, DCAM, WPEA, WPEH, LWLD) : **Saisie guidée…** montre les 23 pays et les 11 secteurs de l'indice, prêts à remplir. **Ouvrir la page officielle de l'indice** ouvre la page de MSCI dans votre navigateur : recopiez ses pourcentages et la date des données. La répartition d'un tel ETF est celle de l'indice, pas celle des titres que le fonds détient (souvent des actions européennes, échangées contre la performance de l'indice). Une saisie sert à tous vos ETF du même indice si vous les cochez. €scarcell ne télécharge rien et ne fournit aucun pourcentage. Au-delà de 6 mois, la répartition affiche « pensez à la mettre à jour ».
- **Allocation cible** : sur un axe du PEA, indiquez la part visée de chaque catégorie (total = 100 %) et une tolérance (5 points par défaut). Sur les axes Secteur et Pays, le nom des catégories se modifie et l'on peut en ajouter ; **✕** retire une catégorie de la cible, **Ajouter les catégories détenues** remet celles du portefeuille. €scarcell affiche l'écart de chaque catégorie et signale celles **hors tolérance**. Une catégorie détenue mais absente de la cible est visée à 0 %.
- **Inconnu et Non ventilé** ne font jamais partie de la cible : parts et écarts se calculent sur la partie classée, et un ETF non ventilé n'est ni acheté ni vendu pour le rééquilibrage. Sur les axes Secteur et Pays, **✕** à côté de ces lignes les masque de l'affichage (parts calculées sur le reste) ; **Les afficher** les remet.
- **Mon courtier** : choisissez la formule de frais de votre courtier (Fortuneo Starter, Progress ou Trader Pro, Bourse Direct, BoursoBank Découverte, Saxo, Trade Republic, ou une banque traditionnelle en repère), puis **Enregistrer la formule**. €scarcell affiche la source de la grille, sa date, et les frais estimés pour des ordres de 100 € à 10 000 €. La même formule sert à « Mon versement ». Votre formule n'y est pas ? Choisissez **Personnalisée** et saisissez la grille de votre courtier, tranche par tranche (montant jusqu'auquel la tranche s'applique, frais fixes, pourcentage, minimum, plafond), et si besoin le montant minimal d'un ordre. Sur le PEA et le PEA-PME, les frais ne dépassent jamais 0,50 % du montant de l'ordre (plafond légal). Si vous aviez réglé des frais dans une version précédente, ils sont repris en grille personnalisée. Les offres promotionnelles ne sont pas simulées.
- **Ordre gratuit du mois** (Fortuneo Starter) : €scarcell ne sait pas si vous avez déjà passé un ordre ce mois-ci. Les totaux comptent donc les frais, et la proposition indique quel ordre passer en premier pour qu'ils soient offerts.
- **Prochain versement** : saisissez le montant à investir, puis **Proposer**. €scarcell achète, titre par titre, celui qui réduit le plus l'écart à la cible, en nombres entiers de titres, au dernier cours connu, tant que le versement couvre le titre et ses frais. Un ordre plus petit que le montant minimal de votre courtier n'est pas proposé (la ligne est signalée). Exemple : 7 000 € d'ETF, 3 000 € d'actions, cible 50/50, versement de 2 000 € : 2 000 € d'actions, aucun ETF.
- **Avec ventes** : €scarcell vend aussi des titres des catégories en excès au-delà de la tolérance, jusqu'à les y ramener, et réinvestit le produit. Une vente dans le PEA, sans retrait, n'est pas imposée.
- Seules les lignes déjà détenues peuvent être achetées : une catégorie visée sans ligne est signalée. Un versement qui ferait dépasser le plafond de 150 000 € est signalé.
- C'est un **calcul d'aide à la décision, pas un conseil** : aucun ordre n'est transmis.

### Simuler un retrait du PEA

L'onglet **Retrait du PEA** de la page **Fiscalité** (menu Outils) estime ce que coûte un retrait du PEA ou du PEA-PME. Rien n'est enregistré.

- **À saisir** : le montant (ou **Tout retirer**), la date du retrait, la date d'ouverture du plan. La **valeur du plan** est préremplie avec la valeur des titres : ajoutez vos liquidités. Les **versements nets** sont repris des réglages de « Mon épargne » ou de vos opérations : total versé, moins le capital des retraits passés. À défaut, ils sont estimés avec le montant investi (quantité × PRU), signalé en orange : ce n'est qu'une approximation, car les gains des ventes passées et les dividendes réinvestis augmentent l'investi sans être des versements ; or ce sont des gains, imposés au retrait. Le total des versements figure sur les relevés de votre courtier.
- **Part de gain** : seule la part de gain contenue dans le retrait est taxée. Part de gain = retrait × (valeur − versements) / valeur. Plan de 20 000 € dont 12 000 € versés, retrait de 5 000 € : 2 000 € de gain.
- **Plan de 5 ans et plus** : pas d'impôt sur le revenu, prélèvements sociaux de 18,6 % (17,2 % pour un retrait avant 2026). Dans l'exemple : 372 €, net perçu 4 628 €. Le plan reste ouvert.
- **Plan de moins de 5 ans** : le retrait **clôture le plan**, sauf création ou reprise d'entreprise, licenciement, invalidité ou mise à la retraite anticipée. Prélèvement forfaitaire unique : 12,8 % d'impôt sur le revenu + 18,6 % de prélèvements sociaux, soit 31,4 %. Dans l'exemple : 628 €. L'option pour le barème progressif est signalée, pas calculée.
- **Plan en perte** : aucun prélèvement.
- **Plan ouvert avant 2018** : une partie des gains relève des taux historiques des prélèvements sociaux ; le calcul au taux actuel est marqué *approximatif*.

### Les assemblées générales

Sur la fiche d'une ligne, saisissez la **date de l'AG** (et une note si vous voulez : lieu, vote par correspondance…), puis **Ajouter l'AG**. Les sociétés françaises publient cette date au **BALO** (sur journal-officiel.gouv.fr) et dans l'espace « Actionnaires » de leur site, en général au printemps.

### Le bloc « À venir » du tableau de bord

Il liste, pour les 45 prochains jours, les **détachements de dividendes estimés** et les **assemblées générales** que vous avez saisies.

---

### Rechercher une valeur

La page **Analyse des actions** cherche dans une liste des actions cotées sur Euronext enregistrée sur votre ordinateur : elle fonctionne hors ligne.

1. Sur la page **Analyse des actions**, cliquez sur **Télécharger la liste** : €scarcell la demande à Euronext (aucune donnée personnelle n'est transmise).
2. Tapez un nom, un mnémonique ou un ISIN : les résultats s'affichent au fil de la frappe.

Sans connexion, ou si Euronext refuse l'accès : sur **live.euronext.com**, ouvrez **Actions → Toutes les actions**, téléchargez la liste au format **CSV**, puis cliquez sur **Importer un fichier…**.

Seules les actions cotées en euros sont gardées : les titres cotés dans une autre devise que l'euro ne sont pas gérés par €scarcell, même s'ils peuvent être éligibles au PEA. Une valeur cotée sur plusieurs places (Paris et Bruxelles, par exemple) apparaît une fois par place.

**Éligibilité, à titre indicatif** :
- **PEA** : « probable » quand le pays de l'ISIN fait partie de l'Espace économique européen et que la société n'est pas une foncière SIIC ; sinon « non ». Le pays de l'ISIN n'est pas forcément celui du siège social : vérifiez auprès de votre courtier.
- **PEA-PME** : « déclarée » si la société figure sur la liste publiée par Euronext. Téléchargez-la sur **euronext.com/pea-pme** (fichier Excel), puis cliquez sur **importez-la…** en bas de la page. Sans cette liste, le statut est « inconnue ».
- Cliquez sur un statut pour le corriger à la main (« oui », « non », ou « calcul » pour revenir au calcul). Une correction n'est jamais écrasée par une mise à jour de la liste.

**Mettre à jour la liste** : €scarcell le propose au-delà de 30 jours, sans jamais le faire seul. Cliquez sur **Mettre à jour** en bas de la page. Une valeur qui n'est plus dans la liste reste enregistrée, marquée « absente de la liste ».

### La fiche d'une valeur

Cliquez sur le nom d'une valeur dans la page **Analyse des actions**, ou sur **fiche** sous une ligne du PEA ou du PEA-PME. La fiche réunit :
- le cours, l'éligibilité indicative et votre position ;
- la courbe des cours ;
- le profil de la société : secteur et industrie récupérés sur Yahoo Finance, pays du siège et site à saisir ;
- de petites courbes du chiffre d'affaires, du bénéfice et du dividende par action ;
- les **données fondamentales** : €scarcell les récupère sur Yahoo Finance (10 ans au plus, de nouveau après 30 jours ou avec **Actualiser**). Complétez ou corrigez-les depuis le rapport annuel de la société (montants en millions) : vos saisies l'emportent toujours. Le dividende par action est à saisir. €scarcell calcule lui-même les ratios : PER, rendement, taux de distribution, marges, dette nette, gearing, ROE, croissance sur 3 et 5 ans. Survolez un ratio pour sa définition et ses limites. « n. s. » signifie non significatif (par exemple un PER en cas de perte) ;
- **vos notes** : votre thèse et, si vous le souhaitez, les avantages concurrentiels que vous reconnaissez à la société.

La fiche présente des données et des calculs : ce n'est pas un conseil en investissement.

### Suivre des valeurs avec vos critères

Sous la recherche de la page **Analyse des actions**, la section **Mes critères et ma liste de surveillance** évalue les règles que **vous** vous fixez, pour vous aider à choisir de nouvelles valeurs. €scarcell n'en propose aucune.

1. Créez un critère : un nom, ce qu'il mesure (par exemple le PER, le rendement, l'éligibilité au PEA, ou pour le portefeuille le poids d'une ligne), une condition et un seuil. Exemple : « PER < 15 », « poids d'une ligne ≤ 10 % » sur le PEA.
2. Ajoutez des valeurs à suivre avec le bouton **Suivre** des résultats de recherche. Une valeur que vous détenez déjà n'y figure que si vous la suivez.
3. Le tableau affiche, pour chaque valeur et chaque critère : ✓ respecté, ✗ non respecté, — non évaluable (donnée manquante). Survolez une case pour voir la valeur mesurée.

Les critères sur le portefeuille, repliés en bas de la section, sont détaillés ligne par ligne, secteur par secteur ou pays par pays ; la simulation « Si j'achète… » montre leur état avant et après un achat. Le tableau utilise les derniers cours enregistrés et les données déjà récupérées : ouvrez la fiche d'une valeur pour les actualiser.

### Mon versement : quoi acheter à chaque versement

Sur la page **PEA** ou **PEA-PME**, l'encadré **Mon versement** répond à une question : avec mon prochain versement, combien acheter de chaque valeur ? Trois étapes :

1. **Combien, et à quel rythme ?** Le montant, et chaque mois, chaque trimestre ou une seule fois.
2. **Quoi acheter, et dans quelles proportions ?** Au départ, €scarcell propose les proportions actuelles de vos lignes ; modifiez-les, retirez une ligne (✕) ou ajoutez une valeur que vous n'avez pas encore. Le total s'affiche en permanence : il doit faire 100 %.
3. **Chez quel courtier ?** La formule de frais de « Mon courtier » (**Changer** pour la modifier ici). Chez Trade Republic, cochez la case si le versement passe par le plan d'investissement programmé : les frais sont offerts.

La réponse s'affiche aussitôt, en phrases : « achetez 6 TotalEnergies, environ 342 € (frais 1,19 €) », les frais estimés, l'ordre à passer en premier dans le mois pour que ses frais soient offerts (Fortuneo Starter), ce qui restera sur le compte espèces (un titre ne se coupe pas), et pour un rythme régulier, le nombre de versements pour atteindre vos proportions à cours constants. **Enregistrer mon plan** garde vos réponses. Les proportions sont par valeur ; pour une cible par secteur ou par pays, voyez la page Répartition. Les **réglages avancés** permettent de changer l'écart accepté (1 point) et de fixer un montant minimal d'ordre.

C'est un calcul au cours du jour : €scarcell n'enregistre aucun achat (saisissez-les comme d'habitude), ne propose jamais de vente et ne dit rien du moment d'acheter.

### Verser sur un PER

L'onglet **PER** de la page **Fiscalité** (menu Outils) estime l'impôt en moins pour un versement volontaire sur un plan d'épargne retraite. Saisissez :
- la **situation** (personne seule ou couple) et le **nombre de parts**, tels que sur votre avis d'impôt ; cochez **Parent isolé** si c'est votre cas ;
- le **revenu net imposable** du foyer ;
- votre **plafond épargne retraite disponible**, recopié de l'avis d'impôt (il comprend les plafonds non utilisés des années précédentes). Sans avis, cochez la case et indiquez vos revenus professionnels de 2025 : €scarcell calcule un plafond indicatif (10 %, entre 4 710 € et 37 680 €), sans les reports ;
- le **montant envisagé**, et si vous aurez moins de 70 ans au moment du versement (après 70 ans, un versement n'est plus déductible).

La réponse donne la part déductible, l'impôt sans et avec le versement (barème, quotient familial, décote), l'impôt en moins, le coût net du versement, votre tranche et jusqu'à combien elle reste la même. Le calcul est complet : près de la décote, l'impôt baisse plus que « versement × tranche ». Il utilise le dernier barème publié (revenus 2025). À la sortie, la déduction se paie : en capital, les versements déduits sont imposés au barème. Rien n'est enregistré ; ce n'est pas un conseil.

### Simuler un achat

Dans la fiche d'une valeur, **Si j'achète…** calcule, pour un montant donné, le nombre d'actions que vous obtiendriez au dernier cours, les poids de vos lignes avant et après, et ce qu'il resterait sous le plafond de versements (si l'achat est financé par un nouveau versement). Vos critères sur le portefeuille sont évalués avant et après. Rien n'est enregistré.

## 7. Lire la courbe et l'analyse technique

Cliquez sur le **nom d'une ligne** (ou sur un résultat de recherche) pour ouvrir sa courbe.

### La courbe

- Choisissez la période : 3 mois, 6 mois, 1 an, 2 ans ou 5 ans.
- Choisissez **Jour** ou **Semaine** : en hebdomadaire, chaque bougie résume une semaine ; c'est la vue des investisseurs à long terme, avec moins de « bruit ».
- Choisissez la représentation :
  - **Ligne** : les cours de clôture, le plus simple ;
  - **Chandeliers** : pour chaque séance, un corps entre l'ouverture et la clôture (vert si hausse, rouge si baisse) et des mèches jusqu'au plus haut et au plus bas ;
  - **Barres** : les mêmes informations, en traits (ouverture à gauche, clôture à droite) ;
  - **Heikin Ashi** : des chandeliers lissés, où les tendances apparaissent plus nettement (une suite de bougies vertes = hausse).
- La ligne **orange pointillée** est votre PRU : au-dessus, vous êtes gagnant.
- Les pastilles violettes **D** marquent les détachements de dividendes (le cours baisse mécaniquement ce jour-là du montant du dividende).
- Sous la courbe, les **volumes** : le nombre de titres échangés. Une hausse accompagnée de volumes en hausse est plus solide. Une séance exceptionnelle dépasse le haut de la zone : sa barre est coupée pour garder les autres lisibles.
- **Exporter en image** enregistre la courbe, les volumes, le RSI et le MACD dans un fichier PNG.
- Passez la souris sur la courbe pour voir la date, le cours, le RSI et, en bougies, l'ouverture, le plus haut et le plus bas.

### Les indicateurs, en clair

| Indicateur | Ce qu'il montre |
| :--- | :--- |
| **Moyennes mobiles** 20, 50, 200 jours | La tendance à court, moyen et long terme. Un cours au-dessus de sa moyenne 200 jours est en tendance haussière de fond. |
| **Bandes de Bollinger** | Une zone « normale » autour du cours. En sortir signale un excès ; des bandes très resserrées annoncent souvent un mouvement fort. |
| **Supports** (vert) et **résistances** (rouge) | Des prix où le cours a déjà rebondi ou buté plusieurs fois. Le nombre entre parenthèses indique combien de fois. |
| **RSI** | La vitesse des variations récentes, de 0 à 100. Au-dessus de 70, le titre a beaucoup monté (surachat) ; en dessous de 30, il a beaucoup baissé (survente). |
| **MACD** | L'élan du cours. Quand la ligne bleue passe au-dessus de l'orange, l'élan devient positif. |

Cochez ou décochez les cases au-dessus de la courbe pour afficher ce qui vous intéresse.

### Les signaux

Sous les graphiques, €scarcell liste les signaux détectés, chacun avec son explication :

| Signal | Ce qu'il veut dire |
| :--- | :--- |
| **Cassure de résistance** | Le cours a franchi un plafond qui le bloquait. Plus solide si les volumes augmentent. |
| **Cassure de support** | Le cours est passé sous un plancher qui le soutenait. |
| **Rebond possible sur support** | Le cours repart à la hausse juste au-dessus d'un plancher. |
| **Croisement doré / de la mort** | La moyenne 50 jours passe au-dessus / en dessous de la 200 jours. |
| **Surachat / survente** | Le titre a beaucoup monté / baissé récemment. |
| **Compression des bandes** | Un mouvement fort se prépare, sans indication de sens. |
| **Plus hauts et plus bas croissants / décroissants** | La définition même d'une tendance haussière / baissière. Sinon : marché sans direction (range), le cours oscille entre support et résistance. |
| **Tendance confirmée en hebdomadaire** | La tendance des derniers jours se voit aussi en semaines : signal plus fiable. « En désaccord » appelle à la prudence. |
| **Double sommet / double fond** | Le cours bute deux fois au même niveau : possible retournement, confirmé quand il franchit le creux (ou le sommet) entre les deux. |
| **Doji** | Ouverture et clôture presque égales : le marché hésite. |
| **Marteau / étoile filante** | Longue mèche après une baisse (une hausse) : possible retournement. |
| **Avalement haussier / baissier** | La bougie du jour « avale » celle de la veille : les acheteurs (vendeurs) reprennent la main. |

Une **synthèse** résume l'ensemble : plutôt à la hausse, plutôt à la baisse, ou pas de tendance nette.

> ⚠️ **À lire avant de s'en servir.** L'analyse technique décrit le passé du cours. Elle ne prédit pas l'avenir de façon fiable, et beaucoup de signaux se révèlent faux, surtout sur quelques jours. Ce n'est pas un conseil d'achat ou de vente. Pour un investissement à long terme dans un PEA, la diversification et la durée comptent bien plus que le moment d'achat.

---

### Tracer sur la courbe

Dans la fiche d'une valeur ouverte depuis la page **Analyse des actions**, la courbe affiche vos tracés. Pour en poser, cliquez sur **⤢ Agrandir et tracer**, en haut à droite de la courbe : elle occupe alors toute la fenêtre, avec les outils à gauche. **⤡ Réduire** ou Échap ramène à la fiche, au même endroit (si un tracé est en cours de pose, un premier Échap l'annule). La période, l'unité de temps, le PRU et les tracés sont conservés. Les autres courbes ont un bouton **⤢ Agrandir**, sans outils.

Choisissez un outil : **Ligne horizontale** (un clic), **Droite**, **Fibonacci** ou **Rectangle** (deux clics). Raccourcis : H, T, F, R ; Échap pour annuler. Avec l'**Aimant OHLC** (M), chaque point se cale sur l'ouverture, le plus haut, le plus bas ou la clôture la plus proche. Cliquez sur un tracé pour changer sa couleur ou son épaisseur, ou le supprimer (Suppr). Les tracés sont enregistrés et retrouvés à la prochaine ouverture, en journalier comme en hebdomadaire. Une droite dont les deux points tombent dans la même semaine n'est pas dessinée en hebdomadaire : elle réapparaît en journalier.

## 8. Sauvegarde, paramètres et nouvelles versions

Sauvegarde, restauration et effacement se font sur la page **Sauvegarde** ; le thème, la règle de diversification et les retenues à la source dans **Paramètres** ; les nouvelles versions dans **Aide et à propos**. Ces trois entrées sont en bas du menu.

### Sauvegarde automatique

En haut de la page **Sauvegarde** : choisissez un dossier (de préférence une clé USB, un disque externe ou un dossier synchronisé comme OneDrive ou Google Drive), puis un mot de passe. Ensuite, **à chaque fermeture d'€scarcell**, une sauvegarde chiffrée de vos données y est écrite, sans rien vous demander.

- Le mot de passe est gardé par le système (Gestionnaire d'identification sous Windows ; sous Linux, le trousseau GNOME Keyring ou KWallet, qui doit être présent et ouvert), pas par €scarcell. **Notez-le aussi ailleurs** : après une réinstallation, il faudra le retrouver.
- Les **10 dernières** sauvegardes sont gardées : ce sont vos points de restauration, listés sur la page avec leur date. **Restaurer…** remplace vos données par l'une d'elles, après une copie de sécurité.
- Rien n'est écrit si vos données n'ont pas changé, ni en mode démo.
- Si la sauvegarde n'a pas pu être faite (clé USB retirée, par exemple), un bandeau vous le dit au lancement suivant. La fermeture n'est jamais bloquée.
- Les autres fichiers du dossier ne sont jamais touchés.

### Sauvegarder (chiffré)

1. Dans **Sauvegarde chiffrée**, choisissez un mot de passe d'au moins 12 caractères (une phrase de quatre ou cinq mots est facile à retenir et solide), tapez-le deux fois.
2. Cochez **J'ai compris qu'un mot de passe oublié rend la sauvegarde illisible**.
3. Cliquez sur **Sauvegarder (chiffré)…** et choisissez l'emplacement : le fichier `escarcell-2026-11-25-2130.escarcell` peut aller sur une clé USB ou dans un dossier synchronisé (OneDrive, Google Drive…), son contenu est illisible sans le mot de passe.

> **Le mot de passe n'est conservé nulle part.** Si vous l'oubliez, personne ne peut ouvrir la sauvegarde. Notez-le dans un gestionnaire de mots de passe.

Une sauvegarde par mois est un bon rythme, et une avant chaque mise à jour d'€scarcell. Une copie **non chiffrée** (`.db`) reste possible avec le lien sous le bouton.

### Restaurer

Cliquez sur **Choisir une sauvegarde…** et sélectionnez un fichier `.escarcell` (ou `.escarcelle`, nom d'avant 0.4) (tapez son mot de passe, puis **Ouvrir**) ou `.db`. €scarcell affiche la date, l'ordinateur et la version de la sauvegarde ; confirmez avec **Oui, restaurer**. **Toutes les données actuelles sont remplacées**, mais €scarcell en fait d'abord une copie de sécurité dans son dossier de données (`escarcell-avant-restauration-….db`, les cinq dernières sont gardées). Une sauvegarde faite avec une version plus récente d'€scarcell est refusée : mettez d'abord €scarcell à jour.

### Tout effacer

Tapez **EFFACER** en majuscules, puis cliquez sur **Tout effacer**. Livrets, virements, lignes du PEA, cours, dividendes, AG et réglages sont supprimés définitivement. Faites une sauvegarde avant.

### Retenues à la source

Le tableau liste le taux retenu par chaque pays sur les dividendes. Les valeurs proposées sont indicatives : si votre relevé montre un autre taux (par exemple parce que votre banque applique le taux réduit d'une convention fiscale), cliquez sur **Modifier**. **Rétablir** revient à la valeur proposée.

### Thème

**Système** (par défaut) suit le réglage clair ou sombre de votre système, et change avec lui ; **Clair** et **Sombre** l'imposent. Le choix est mémorisé.

### Nouvelles versions

Dans **Aide et à propos**, la case **Vérifier au démarrage** est **décochée par défaut** : €scarcell ne contacte pas GitHub sans votre accord. Cochez-la pour être prévenu des nouvelles versions, ou cliquez de temps en temps sur **Vérifier maintenant**. €scarcell ne fait que lire la liste des versions publiées : aucune de vos données n'est envoyée, et rien n'est téléchargé ni installé sans vous.

> **Connexions à Internet.** €scarcell communique avec l'extérieur pour lire des données publiques, sans jamais transmettre vos données : Yahoo Finance pour les cours, les dividendes et les repères (seul le nom, l'ISIN ou le symbole du titre est envoyé, jamais vos quantités ou montants), l'Insee pour l'indice des prix (seul l'identifiant de la série est envoyé, quand vous téléchargez les repères), et GitHub uniquement pour la vérification des versions. Les livrets et le tableau de bord fonctionnent hors ligne.

### Où sont mes données ?

L'emplacement exact est affiché sur la page **Sauvegarde**. Sous Windows : `%APPDATA%\fr.chatcarbo.escarcell\escarcell.db` ; sous Linux (Raspberry Pi compris) : `~/.local/share/fr.chatcarbo.escarcell/escarcell.db`.

Avant chaque mise à jour de la structure de la base (nouvelle version), €scarcell en fait une copie complète à côté, `escarcell-avant-migration-v<version>-…db` (5 dernières gardées), restaurable depuis la page Sauvegarde.

Au premier lancement après le changement de nom (Escarcelle → €scarcell), la base d'Escarcelle (`%APPDATA%\fr.chatcarbo.escarcelle\escarcelle.db`) est **copiée** automatiquement : vous retrouvez vos données, et l'ancienne base reste en place. Les sauvegardes chiffrées `.escarcelle` faites avant se restaurent normalement.

---

### Exporter

- **Exporter en CSV** (tableau de bord, livrets, PEA) : un fichier qui s'ouvre directement dans Excel ou LibreOffice, avec toutes les colonnes et un total.
- **Exporter en image** (courbe d'un titre) : une image PNG nette, prête à coller dans un document ou un message.

Une fenêtre vous demande où enregistrer le fichier.

---

## 9. Questions fréquentes

**Les intérêts calculés ne correspondent pas exactement à mon relevé.**
Vérifiez que les dates saisies sont bien les **dates de valeur** du relevé. Si vous avez démarré avec un versement unique égal à votre solde, les intérêts de la première année sont sous-estimés (les quinzaines antérieures ne sont pas connues d'€scarcell).

**€scarcell refuse un virement daté d'avant 2020.**
Les taux des livrets sont connus depuis le 1er février 2020. Saisissez un **solde de départ** (le solde d'un relevé, intérêts compris, daté du 1er février 2020 ou après), puis les virements suivants.

**Un titre est introuvable dans la recherche.**
Essayez son code ISIN, ou son nom en anglais. Seuls les titres cotés **en euros** apparaissent.

**Le dividende net ne correspond pas à mon relevé.**
Vérifiez le **pays** de la société (bouton **Modifier**) et le **taux de retenue** de ce pays dans **Paramètres**. Le dividende annuel est celui des 12 derniers mois : si la société l'a augmenté ou baissé depuis, le prochain sera différent.

**Aucun dividende n'apparaît.**
La société n'a rien versé ces 12 derniers mois, ou les dividendes n'ont pas encore été récupérés : cliquez sur **Actualiser les cours**. Les ETF capitalisants ne versent pas de dividendes.

**Le cours ne se met pas à jour.**
Vérifiez votre connexion Internet. Si Yahoo Finance ne répond pas, un message apparaît en haut de la page : en attendant, saisissez le cours à la main avec le bouton **Cours**.

**Le graphique affiche « historique trop court ».**
Le titre est coté depuis moins de 30 séances, ou la source ne fournit pas son historique.

**Les taux des livrets ont changé.**
Les taux sont révisés au 1er février et au 1er août. Ils sont inclus dans €scarcell : mettez à jour le logiciel après chaque révision.

**€scarcell peut-il passer des ordres ou se connecter à ma banque ?**
Non. €scarcell est un outil de suivi : il ne se connecte à aucune banque et ne passe aucun ordre.

---

*€scarcell est un logiciel libre (licence GPL-3.0), développé par ChatCarbo. Simulations à titre informatif : ne remplace ni un conseiller en investissements financiers ni l'administration fiscale.*
