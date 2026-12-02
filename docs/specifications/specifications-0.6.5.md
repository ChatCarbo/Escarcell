# Spécifications — €scarcell 0.6.5 : fondations de l'interface

**Statut : validée le 02/12/2026.**

**Décisions de l'utilisateur intégrées :**
* une page par enveloppe et un menu fixe ;
* le menu devient escamotable sur mobile (bouton ☰) ;
* mode démo dans une base séparée ;
* pas de notifications ;
* un seul affichage, sans réglage de densité, de police ou de couleurs ;
* outils de tracé présents sur PC, uniquement dans un graphique agrandi, et absents d'Android ;
* le simulateur de retrait du PEA passe dans le groupe Outils ;
* le mode démo est proposé au premier lancement.

**Objectif :** restructurer l'interface en s'inspirant de l'ergonomie de Keep Your Folio, dans le respect de la charte (voir `feuille-de-route.md`).
* La version prépare aussi l'arrivée du mobile : Android en 0.8.5.
* **Aucune nouvelle fonction métier et aucune migration de schéma**, sauf le stockage du thème dans les préférences existantes.

**Contenu :**
1. menu latéral fixe et regroupé ;
2. mise en page adaptée aux petits écrans ;
3. thèmes jour et nuit ;
4. recherche globale Ctrl + K ;
5. mode démo.

**Hors périmètre :**
* réglages d'affichage (densité, police, couleurs) ;
* cadres déplaçables ;
* menu personnalisable ;
* notifications ;
* nouvelles pages métier.

---

## 1. Menu latéral

### 1.1 Structure (fixe)
| Groupe | Entrées | Remarque |
| :--- | :--- | :--- |
| — | **Tableau de bord** | Page d'accueil |
| **Patrimoine** | Livrets · PEA · PEA-PME | Une page par enveloppe (pages existantes) |
| **Analyses** | Analyse des actions · Répartition · Dividendes · Évolution du patrimoine | Pages existantes ; l'évolution du patrimoine devient une page à part entière, et le tableau de bord garde sa courbe réduite |
| **Outils** | Retrait du PEA | Le simulateur existant sort de la page PEA. Le groupe accueillera la page Fiscalité en 0.8 |
| *(en bas)* | Paramètres · Sauvegarde · Aide et à propos | |

**Règles :**
* **Pas d'entrée vide :** une fonction prévue mais pas encore livrée n'apparaît pas dans le menu (pas de mention « bientôt »).
* **Ordre et libellés figés :** l'utilisateur ne peut ni masquer ni réordonner les entrées.
* **Repères visuels :**
  * l'entrée de la page affichée est mise en évidence ;
  * chaque groupe a un titre discret.
* **Icônes :** chaque entrée a une icône et un libellé. Il n'y a pas de mode réduit avec les icônes seules.
* **Lien direct :** chaque page a une adresse stable dans le routage existant. Elle sert à la recherche Ctrl + K et au retour sur la dernière page ouverte au redémarrage.

### 1.2 Comportement selon la largeur
| Largeur de la fenêtre | Menu |
| :--- | :--- |
| ≥ 1024 px | Toujours visible à gauche (≈ 240 px) |
| < 1024 px | Masqué. Le bouton ☰, en haut à gauche, l'ouvre par-dessus le contenu, avec un fond assombri. Il se ferme par un choix, par un clic sur le fond, par Échap ou par un glissement vers la gauche |

* **Bandeau supérieur**, affiché sur toutes les pages :
  * le bouton ☰ quand le menu est masqué ;
  * le titre de la page ;
  * l'accès à la recherche (icône loupe, et le raccourci Ctrl + K rappelé en infobulle) ;
  * le bandeau « Mode démo » s'il est actif (§ 5).

---

## 2. Mise en page adaptée aux petits écrans

**Objectif :** l'application est utilisable dès **360 px** de large, comme la fenêtre d'un téléphone. Pour la 0.6.5, la vérification se fait en réduisant la fenêtre Windows.

| Élément | Règle |
| :--- | :--- |
| Points de rupture | Deux seulement : **< 640 px** (téléphone) et **≥ 1024 px** (ordinateur). Entre les deux, la mise en page est intermédiaire et fluide |
| Grilles de cartes (tableau de bord, Mon épargne) | 1 colonne sous 640 px, 2 entre 640 et 1024 px, 3 au-delà |
| Tableaux (lignes PEA, livrets, liste de surveillance) | Chaque colonne a une **priorité** (1 à 3). Sous 640 px, seules les colonnes de priorité 1 restent visibles. Un appui sur la ligne déplie le reste en dessous. La première colonne reste fixe en cas de défilement horizontal |
| Formulaires | Un champ par ligne sous 640 px, avec les libellés au-dessus des champs |
| Zones tactiles | Au moins 44 × 44 px pour tout élément cliquable |
| Graphiques | Largeur 100 %, hauteur proportionnelle. **Outils de tracé : selon la plateforme, et non la largeur.** Ils sont toujours présents sur PC (Windows, Linux), quelle que soit la taille de la fenêtre. Ils sont absents de la version Android (0.8.5). Les tracés faits sur PC y restent affichés en lecture seule |
| Fenêtres de dialogue | Plein écran sous 640 px |

**Contrainte technique :**
* tout passe par du CSS (variables, `grid`, `@media`) et par un utilitaire commun pour les tableaux à colonnes prioritaires ;
* **seule exception à la règle de la largeur :** les outils de tracé, activés selon la plateforme par un indicateur unique (`plateforme.outilsTrace`), lu au démarrage ;
* aucune largeur fixe en pixels pour le contenu ;
* aucun code spécifique au mobile dans les pages.

### 2.1 Graphique agrandi pour tracer (PC)
* **Dans la fiche,** le graphique s'affiche en taille normale, **sans barre d'outils de tracé**. Les tracés existants restent visibles.
* **Ouverture :** un bouton **« Agrandir et tracer »** (icône ⤢), en haut à droite du graphique, ouvre le **graphique agrandi**.
  * Le graphique agrandi occupe toute la zone de contenu, menu latéral masqué.
  * La barre d'outils de tracé est à gauche : curseur, ligne horizontale, droite, Fibonacci, rectangle, aimant, affichage des tracés.
* **La barre d'outils n'existe que dans le graphique agrandi.** Tracer se fait donc toujours sur la plus grande surface possible, quelle que soit la taille de la fenêtre.
* **Ce que le graphique agrandi conserve :**
  * l'unité de temps et la période affichée ;
  * l'affichage de la ligne du PRU ;
  * les tracés, enregistrés au fur et à mesure comme aujourd'hui.
* **Fermeture :** bouton « Réduire » ou touche Échap.
  * Si un tracé est en cours de pose, Échap annule d'abord la pose, puis un second Échap ferme le graphique agrandi.
  * On revient à la fiche, au même endroit.
* **Sur Android :** pas de bouton « Agrandir et tracer ». Un bouton « Agrandir » simple permet de consulter le graphique en plein écran, sans outils.

---

## 3. Thèmes jour et nuit

* **Trois choix dans Paramètres :** **Système** (par défaut, suit `prefers-color-scheme`), **Clair** ou **Sombre**.
* **Persistance :** le choix est stocké dans les préférences existantes, sous la clé `interface.theme` (`systeme`, `clair` ou `sombre`). Aucune migration n'est nécessaire si la table des préférences existe déjà ; sinon, une migration minimale.
* **Mise en œuvre :**
  * un seul jeu de **variables CSS** (couleurs du fond, des surfaces, du texte, des bordures, d'accent, des valeurs positives et négatives, des graphiques), défini deux fois (clair et sombre) ;
  * aucune couleur écrite en dur dans les composants.
* **Accessibilité :** contraste du texte d'au moins **4,5:1** (niveau WCAG AA) dans les deux thèmes, y compris pour les axes et les légendes des graphiques.
* **Couleurs des tracés (lot 2 de la 0.6) :** les 6 couleurs proposées doivent rester lisibles sur les deux fonds. Une couleur déjà enregistrée n'est pas modifiée.
* **Logo :** le bouclier bleu nuit reçoit un liseré clair en thème sombre pour rester visible.

---

## 4. Recherche globale (Ctrl + K)

### 4.1 Ouverture
* **Raccourcis :** Ctrl + K, ou ⌘ + K sur macOS par principe. Le bouton loupe du bandeau ouvre aussi la recherche, ce qui est indispensable au tactile.
* **Fenêtre :** elle s'ouvre centrée, ou en plein écran sous 640 px. Le curseur est placé dans le champ.

### 4.2 Ce qui est cherché (local uniquement, jamais d'appel réseau)
| Catégorie | Contenu | Action |
| :--- | :--- | :--- |
| Pages | Toutes les entrées du menu, avec des synonymes (ex. « impôt » → Retrait du PEA, « réglages » → Paramètres) | Ouvre la page |
| Mes lignes | Lignes détenues dans le PEA et le PEA-PME (nom, mnémonique, ISIN) | Ouvre la fiche de la valeur |
| Mes livrets | Livrets de l'utilisateur | Ouvre le livret |
| Valeurs | Référentiel Euronext déjà téléchargé (nom, mnémonique, ISIN) | Ouvre la fiche (Analyse des actions) |
| Actions rapides | « Actualiser les cours », « Faire une sauvegarde », « Basculer le thème », « Ouvrir le mode démo » | Exécute l'action |

### 4.3 Règles de recherche (`escarcell-core::recherche`, fonction pure)
* **Normalisation :** minuscules, accents retirés, espaces multiples réduits. La normalisation est la même que pour la page Analyse des actions : un seul code.
* **Ordre des résultats :**
  1. correspondance exacte de l'ISIN ou du mnémonique ;
  2. début de mot ;
  3. contenu.

  À score égal, l'ordre des catégories est : Mes lignes, Pages, Mes livrets, Valeurs, Actions.
* **Nombre de résultats :** au plus 5 par catégorie et 20 au total. Un lien « Voir tout dans Analyse des actions » s'affiche quand le référentiel en compte davantage.
* **Rapidité :** au plus 50 ms pour 2 000 valeurs. Les index sont construits au chargement et à chaque mise à jour des données.

### 4.4 Clavier
* ↑ et ↓ pour se déplacer, Entrée pour ouvrir, Échap pour fermer.
* **Correctif :** Échap ferme seulement la fenêtre la plus haute. Cela corrige le défaut noté dans la 0.6, où Échap fermait aussi la fiche.

---

## 5. Mode démo

### 5.1 Principe
* **Une base séparée**, `escarcell-demo.db`, dans le dossier de données. La base réelle n'est **jamais ouverte en écriture** pendant le mode démo.
* **Entrée :**
  * depuis Paramètres, la recherche Ctrl + K ou l'écran de premier lancement ;
  * au premier lancement, quand la base est vide, deux boutons sont proposés : « Commencer » ou « Découvrir avec des données fictives ».
* **Sortie :** bouton « Quitter la démo » dans le bandeau. L'application revient à la base réelle, à la page Tableau de bord.
* **Remise à zéro :** la base de démo est **recréée à chaque entrée**. Les modifications faites en démo sont donc perdues, et un message le dit à l'entrée.

### 5.2 Contraintes de sécurité
* **Aucun accès réseau en démo :** les données sont fictives, avec des cours historiques générés. Les boutons « Actualiser » et « Télécharger la liste » sont désactivés, avec l'infobulle « Indisponible en mode démo ».
* **Aucune sauvegarde ni restauration en démo :** les menus correspondants sont désactivés, ce qui évite d'écraser une vraie sauvegarde par la démo.
* **Bandeau permanent**, de couleur distincte dans les deux thèmes : « Mode démo — données fictives ».

### 5.3 Données générées (`escarcell-core::demo`)
* **Génération déterministe :** pour une version donnée, la fonction pure `generer_demo(graine)` produit toujours la même base. C'est utile pour les tests et les captures d'écran.
* **Contenu :**
  * **livrets :** Livret A, LDDS et LEP, avec 3 ans d'opérations (versements, retraits, intérêts) qui respectent les plafonds et les règles de quinzaine ;
  * **PEA :** 8 lignes fictives (sociétés et ETF inventés), avec quantités, PRU et versements bruts sous le plafond ;
  * **PEA-PME :** 3 lignes fictives, le plafond cumulé étant respecté ;
  * **cours :** 5 ans de cours journaliers générés (marche aléatoire déterministe et bornée, sans valeur négative), plus des dividendes détachés ;
  * **évolution du patrimoine :** relevés de fin de mois cohérents avec les cours ;
  * **analyse des actions :** un mini-référentiel de 30 valeurs fictives, 2 fiches avec leurs fondamentaux, 3 critères personnels d'exemple et une liste de surveillance.
* **Identifiants fictifs :** noms et mnémoniques visiblement fictifs (par exemple « Démo Industrie SA », `DEMO1`). Les ISIN portent un préfixe réservé à la démo et une clé de contrôle valide. Ils sont refusés hors de la base de démo.
* **Contrôle :** les données générées passent **toutes les validations du cœur** (plafonds, quinzaines, cohérence des tracés), exactement comme une saisie réelle.

---

## 6. Tests et recette

**Tests automatiques (cœur) :**
* `recherche` : normalisation des accents, ordre des résultats (ISIN exact avant le début de mot, avant le contenu), limites par catégorie, temps de réponse sur 2 000 valeurs, aucun appel réseau.
* `demo` :
  * même graine, même base ;
  * toutes les validations passent : plafonds PEA, PEA-PME et livrets, quinzaines, cours positifs ;
  * les ISIN de démo sont refusés dans la base réelle.
* **Isolation :** pendant le mode démo, aucune écriture dans la base réelle. Le test compare l'empreinte de la base réelle avant et après une session de démo.

**Recette manuelle** (par l'utilisateur, avant la release) :
* largeurs de **360, 640, 1024 et 1440 px** sur chaque page : aucun débordement horizontal, sauf dans les tableaux prévus pour défiler, et tous les éléments restent accessibles ;
* sur PC, les outils de tracé ne s'affichent que dans le graphique agrandi, y compris dans une fenêtre de 360 px ; Échap annule d'abord la pose, puis ferme le graphique agrandi ;
* thèmes clair, sombre et système, avec changement à chaud ;
* lisibilité des graphiques et des tracés dans les deux thèmes ;
* Ctrl + K depuis chaque page, navigation entièrement au clavier, Échap ;
* parcours de démo complet : entrée, navigation, modification, sortie, puis contrôle que la base réelle est intacte ;
* `npm run check` sans erreur.

---

## 7. Découpage proposé
1. **Lot 1 :** variables CSS et thèmes, puis bandeau et menu latéral (ordinateur et mobile).
2. **Lot 2 :** mise en page adaptée aux petits écrans, page par page, avec l'utilitaire des tableaux à colonnes prioritaires.
3. **Lot 3 :** recherche Ctrl + K.
4. **Lot 4 :** mode démo.
