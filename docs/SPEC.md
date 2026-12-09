# €scarcell — Spécification

> Version du document : 16 — 30/11/2026 — **version 0.4.0**
> Auteur : ChatCarbo — Licence GPL-3.0-or-later
> Ce document décrit €scarcell tel qu'il est publié (0.4.0), puis ce qui est prévu ensuite (§9).

---

## 1. Présentation

€scarcell est un logiciel de bureau **libre, gratuit et local** pour suivre son épargne en France.

| Principe | Conséquence |
| :--- | :--- |
| Local | Toutes les données restent dans un fichier sur l'ordinateur de l'utilisateur. Aucun compte, aucun serveur. |
| Simple | On saisit ce qu'on détient. Pas d'établissement bancaire à renseigner, pas d'agrégation bancaire. |
| Exact | Les montants sont calculés en nombres entiers (centimes), jamais en nombres à virgule flottante. |
| Explicable | Chaque calcul et chaque conseil est accompagné de son explication en clair. |
| Honnête | €scarcell ne perçoit rien d'aucun établissement et ne donne pas de conseil en investissement. |

Mention affichée en permanence : *« Simulations à titre informatif. Ne remplace ni un conseiller (CIF) ni l'administration fiscale. »*

---

## 2. Périmètre (0.4.0)

| Écran | Contenu |
| :--- | :--- |
| **Tableau de bord** | Synthèse « Mon épargne » (§3.1), patrimoine suivi, total des livrets, intérêts estimés de l'année, plus-value latente du PEA, dividendes nets des 12 derniers mois, camembert par enveloppe, alertes, masquage des montants |
| **Livrets** | Livret A, LDDS, LEP : virements, solde, plafond, intérêts (cumulés, maximum de l'année, détail par année), conseils de dates, répartition entre livrets, import des relevés de la banque (§7.3) |
| **PEA-PME** (0.5) | Même écran que le PEA, sur ses propres lignes ; plafond commun de 225 000 € (§5.11) |
| **PEA** | Lignes (titre, quantité, PRU), import des exports de courtier et des historiques d'opérations (§7.3), recherche de titres, cours automatiques, plus ou moins-values, dividendes nets, calendrier des dividendes (§5.8), répartition et rééquilibrage (§5.9), simulation d'un retrait (§5.10), assemblées générales, courbe et analyse technique |
| **Paramètres** (bouton en haut à droite de la fenêtre) | Sauvegarde chiffrée, restauration (sauvegardes et copies de sécurité), tout effacer, seuils de diversification, retenues à la source par pays, vérification des nouvelles versions |

**Compte-titres et PEA-PME** : retirés en 0.3 pour stabiliser l'application. Leur code (titres en devises, flat tax, crédit d'impôt conventionnel, liste Euronext du PEA-PME) a été supprimé et reste consultable dans l'historique git (étiquette `v0.2.0`). À l'ouverture d'une base de la 0.2, les lignes de ces enveloppes sont supprimées (§8.3).

**Exports** : chaque écran de chiffres s'exporte en **CSV** (tableau de bord, historique des livrets, lignes du PEA) ; les graphiques s'exportent en **image PNG** (courbe d'un titre avec ses indicateurs, répartition du tableau de bord). Le numéro de version est affiché sous le menu.

**Hors périmètre actuel** (voir §9) : impôt et dons, PER, assurance-vie, comptes courants, livrets non réglementés. Aucun code n'est conservé pour ces fonctions : le code écrit pour l'impôt, les dons et le PER a été retiré en préparant la 0.3 et reste consultable dans l'historique git (étiquette `v0.2.0`).

---

## 3. Tableau de bord

Tableau de bord unifié (0.7.5). En haut, quatre chiffres :

| Chiffre | Calcul |
| :--- | :--- |
| Patrimoine | Soldes des livrets + valeur des titres du PEA et du PEA-PME (rappel : livrets, titres) |
| Investi dans les titres | Coût d'acquisition : somme des quantité × PRU (PEA et PEA-PME). Ce n'est pas le total des versements |
| Plus-value latente | Valeur des titres − investi, en euros et en % de l'investi |
| Variation du jour | Titres seulement, exacte ou indisponible (§3.3) |

Sous ces chiffres, une **carte par enveloppe** (Livrets réglementés, PEA, PEA-PME, seulement si elle contient quelque chose), qui ouvre sa page : valeur et part du patrimoine ; pour les livrets, intérêts estimés de l'année (calculés par quinzaines jusqu'au 31 décembre, sans autre virement) ; pour les plans, plus-value latente, dividendes nets sur 12 mois (§5.6) et variation du jour. Les cartes remplacent le camembert par enveloppe. Suivent « Mon épargne » (§3.1), le bloc **« À venir (45 jours) »** (détachements de dividendes estimés et assemblées générales, §6), la courbe d'évolution (§3.2) et le tableau des comptes (export CSV).


### 3.1 Synthèse « Mon épargne » (0.4)

Bloc en haut du tableau de bord, en faits vérifiables, sans note ni conseil : épargne de précaution (objectif : montant fixe ou revenu / dépenses mensuels × 1 à 12 mois), versements du PEA / plafond de 150 000 € (total saisi, sinon versements des opérations), répartition des livrets par taux (déplacements possibles, du moins rémunéré et, à taux égaux, du plus petit plafond), composition ETF / actions, diversification (Diversifié si ≥ 50 % en ETF larges, ou ≥ 10 actions sur ≥ 5 secteurs sans ligne > 20 % ; seuils modifiables ; ETF large d'après le nom, secteur d'après Yahoo, corrections manuelles jamais écrasées), masquage des montants mémorisé.. Versements du PEA : total saisi dans les réglages, sinon versements des opérations importées ; à défaut, la jauge indique que le total est inconnu (les exports de portefeuille ne le donnent pas).


### 3.2 Évolution du patrimoine (0.5)

Courbe sur le tableau de bord, une valeur par **fin de mois** (le dernier point est le jour même), sur 1, 3 ou 5 ans ou depuis le début (`escarcell-core::patrimoine`).

| Enveloppe | Source de la valeur |
| :--- | :--- |
| Livrets | Soldes reconstitués à partir des opérations, avec les mêmes règles que la page Livrets (intérêts relevés compris) ; au 31 décembre, les intérêts de l'année sont comptés. Un livret entre dans la courbe à sa première opération |
| PEA, PEA-PME | **Relevés de valeur** (table `valorisations`) : enregistré automatiquement à chaque actualisation des cours, seulement si chaque ligne a un cours (`auto`, remplacé par l'actualisation suivante du même jour) ; ou saisi par l'utilisateur pour une date passée, par exemple la valeur au 31/12 d'un relevé annuel (`saisie`, jamais remplacé par `auto`). Valeur d'une fin de mois : dernier relevé du mois, au plus tard ce jour-là |

Règles : un point sans relevé dans le mois reste **vide** (jamais inventé ni interpolé) ; une enveloppe est suivie à partir de son premier point connu ; le **total** n'est tracé qu'aux dates où toutes les enveloppes suivies sont connues. Variation affichée entre le premier et le dernier total connus de la période, versements compris (ce n'est pas une performance). Export CSV des points ; liste des relevés de valeur, avec suppression.

**Euros constants (0.7.5)**, page Évolution : case « Montrer le total en euros constants ». Chaque total est ramené aux prix du dernier mois publié par l'Insee (référence) : valeur × IPC(référence) / IPC(mois du point), au centime (`escarcell-core::reperes::euros_constants`). Un mois sans indice publié (l'indice paraît vers le milieu du mois suivant) reste vide. Phrase : « Les prix à la consommation ont augmenté de x % entre <premier mois publié de la période> et <référence> ». Aucun versement n'est nécessaire : le calcul est exact.

### 3.3 Variation du jour (0.7.5)

Module `escarcell-core::variation_jour`, exact ou rien.

| Règle | Fonctionnement |
| :--- | :--- |
| Par ligne | Valeur au dernier cours − valeur à la clôture de la séance précédente (même arrondi que la valorisation). Les deux cours viennent de la **même réponse** de Yahoo Finance (`regularMarketPreviousClose`, sinon `chartPreviousClose`), enregistrés ensemble (colonne `cours.cloture_precedente_micro`, migration 20) ; un nouveau cours du même jour remplace les deux |
| Lignes écartées | Sans cours ; cours saisi à la main ; clôture précédente inconnue (cours enregistré avant la 0.7.5, en attendant la prochaine actualisation) ; cours d'une séance antérieure à la plus récente des autres lignes (titre suspendu, non trouvé). Elles sont listées avec leur raison (« sur 12 lignes sur 14 ») |
| Total | Somme des lignes retenues ; en % de leur valeur à la clôture précédente. Sans ligne retenue : « indisponible », jamais 0 % |
| Séance | La plus récente parmi les lignes retenues, calculée sur toutes les lignes du PEA et du PEA-PME à la fois (même séance partout) ; affichée avec l'heure du cours. Le week-end, c'est celle du vendredi |
| Mode démo | Clôture de la séance précédente des cours fictifs |

### 3.4 Repères de marché et inflation (0.7.5)

Page Évolution, sous la courbe, même période. Module `escarcell-core::reperes`, commandes `reperes`, `choisir_reperes`, `actualiser_reperes`.

| Point | Règle |
| :--- | :--- |
| Indice des prix | Insee, série 001759970 (indice des prix à la consommation, ensemble des ménages, France, mensuel), service SDMX en accès direct sans compte (`https://bdm.insee.fr/series/sdmx/data/SERIES_BDM/001759970?startPeriod=1996-01`). Seul l'identifiant de la série est envoyé. Réponse lue sans nombre à virgule ; une réponse inattendue est refusée en entier. Table `ipc` (migration 21) |
| Repères | CAC 40 GR (`^PX1GR`, sinon CAC 40 `^FCHI` : indice de prix, hors dividendes, mentionné), Euro Stoxx 50 (`^STOXX50E`), STOXX Europe 600 (`^STOXX`), MSCI World par l'ETF Amundi CW8 (`CW8.PA`), S&P 500 par l'ETF BNP Paribas Easy ESE (`ESE.PA`), tous cotés en euros. Historique journalier de Yahoo Finance sur 10 ans (seul le symbole est envoyé). Table `reperes` (migration 21), symbole utilisé dans `parametres` |
| Téléchargement | À la demande (bouton), au plus une fois par jour et par source ; une source en échec garde ses données précédentes. Rien en mode démo |
| Affichage | Graphique **séparé**, base 100 au premier point de la période ; repères cochés (CAC 40 par défaut, choix mémorisé dans `affichage.reperes`), indice des prix en option (tirets, aux fins de mois publiées). Une phrase par repère : « +x % du JJ/MM/AAAA au JJ/MM/AAAA ». Mention de chaque cotation (hors dividendes, ou ETF frais déduits), sources et date des données |
| Jamais | Superposé à la courbe du patrimoine : elle contient les versements, la comparaison serait fausse (charte, règle 2). Une phrase sous le graphique le rappelle |
| Effacement | « Tout effacer » vide aussi `ipc` et `reperes` |

---

## 4. Livrets réglementés

### 4.1 Règles appliquées

| Règle | Détail |
| :--- | :--- |
| Livrets gérés | Un Livret A, un LDDS et un LEP au plus (un par personne) |
| Plafonds de versement | Livret A 22 950 € · LDDS 12 000 € · LEP 10 000 € |
| Plafond | Un versement est refusé si `solde à sa date de valeur + versement > plafond`. Pour des virements du même jour, l'ordre de saisie ne compte pas : un versement tient compte des retraits du jour, un retrait des versements du jour. Le solde d'un jour comprend les virements jusqu'à ce jour et les intérêts capitalisés aux 31 décembre précédents : un versement daté de 2021 se juge sur le solde de 2021, pas sur celui d'aujourd'hui. Seuls les intérêts capitalisés peuvent faire dépasser le plafond. |
| Taux | Fixés par l'État, révisables au 1er février et au 1er août. Au 01/08/2026 : Livret A et LDDS 1,70 %, LEP 2,50 %. Historique embarqué depuis le 01/02/2020 (§8.2). |
| Fiscalité | Intérêts exonérés d'impôt et de prélèvements sociaux |
| Quinzaines | L'année compte 24 quinzaines : du 1er au 15 et du 16 à la fin du mois. |
| Versement | Rapporte à partir du **1er jour de la quinzaine suivante** |
| Retrait | Cesse de rapporter dès le **1er jour de la quinzaine en cours** |
| Changement de taux | Chaque quinzaine est payée au taux en vigueur à son premier jour |
| Intérêts | Calculés par quinzaine, arrondis au centime une fois par an, ajoutés au solde le 31 décembre |
| Solde de départ | Solde lu sur un relevé, intérêts compris (type d'opération `VALORISATION`). Un seul par livret, daté au plus tôt du 01/02/2020 ; aucune opération ne peut être datée avant lui. Daté d'un 1er ou d'un 16, il rapporte dès cette quinzaine ; sinon à partir de la suivante, comme un versement (un solde au 31 décembre comprend déjà les intérêts de l'année et ne doit pas rapporter une seconde fois la quinzaine du 16 au 31 décembre). Il n'est pas soumis au plafond (un livret ancien peut le dépasser grâce aux intérêts capitalisés), mais il est refusé au-delà d'une fois et demie le plafond (34 425 € pour le Livret A), presque sûrement une erreur de saisie. Il remplace l'historique antérieur : pas besoin des taux ni des virements d'avant. **Historique normalisé** : le solde de départ qui fait foi est le plus ancien (à date égale, le plus petit montant, jamais l'ordre de saisie) ; les opérations datées avant lui et les autres soldes de départ (par exemple dans une base restaurée) sont écartés du solde comme des intérêts, et signalés comme anomalies. |

Calcul : `intérêts(quinzaine) = max(0, solde rémunéré) × taux annuel / 24`.

Chaque carte de livret affiche les **intérêts maximaux de l'année** (livret resté au plafond du 1er janvier au 31 décembre : en 2026, Livret A 367,20 €, LDDS 192,00 €, LEP 251,67 €), les **intérêts cumulés** depuis la première opération (intérêts capitalisés + estimation de l'année en cours) et, dépliable, le **détail par année** : taux moyen de l'année (moyenne des taux des 24 quinzaines), intérêts, solde au 31 décembre.

### 4.2 Saisie

L'utilisateur indique qu'il possède un livret (« J'ai un Livret A »), puis saisit ses virements : sens (versement ou retrait), livret, date de valeur, montant. Contrôles (côté application, à la date de valeur) : montant positif, plafond pour un versement, solde pour un retrait, aucune opération déjà saisie rendue impossible par un virement antidaté ou par une suppression, date entre le 01/02/2020 (début de l'historique des taux) et un an après aujourd'hui. Pour un livret plus ancien, on commence par un **solde de départ** : en pratique, le solde au 31 décembre du dernier relevé annuel, daté du 1er janvier suivant. Historique par livret avec suppression en deux clics.

### 4.3 Conseils de dates

Dès que l'utilisateur choisit une date et un montant, €scarcell affiche un message et une frise colorée.

| Cas | Message | Calcul |
| :--- | :--- | :--- |
| Versement | « Versé le 10 mars, l'argent rapporte à partir du 16 mars. Vous pouvez attendre jusqu'au 15 mars sans rien perdre. » | Date limite = dernier jour de la quinzaine en cours (le 15 ou le dernier jour du mois) |
| Retrait en cours de quinzaine | « Retiré le 14 mars, ce montant ne rapporte plus depuis le 1er mars. Si vous pouvez attendre le 16 mars, vous gagnez 1,70 €. » | Gain = montant × taux / 24 |
| Retrait le 1er ou le 16 | « Bonne date : la quinzaine précédente est entièrement payée. » | — |

**Frise** : environ six semaines autour de la date choisie, un rectangle par jour.

| Couleur | Signification |
| :--- | :--- |
| Vert | L'argent rapporte |
| Orange | Versement en attente, ne rapporte pas encore |
| Rouge | Quinzaine perdue pour le montant retiré |
| Gris | Argent hors du livret |
| ▼ | Date choisie |
| ★ | Date limite (versement) ou date conseillée (retrait) |

Rappel affiché : les dates sont des **dates de valeur** ; un virement fait un vendredi 15 peut être daté du lundi 17, donc prévoir un ou deux jours ouvrés de marge.

### 4.4 Répartition entre livrets

- **Versement** : remplir d'abord le livret le mieux rémunéré (LEP), puis les autres, dans la limite des plafonds ; à taux égal, le livret au plus grand plafond d'abord (Livret A avant LDDS) ; le montant qui dépasse tous les plafonds est signalé.
- **Retrait** : puiser d'abord dans le livret le moins rémunéré ; à taux égal, le livret au plus petit plafond d'abord (LDDS avant Livret A), pour garder plein celui qui peut contenir le plus.


### 4.5 Intérêts cumulés, maximum de l'année et intérêts relevés (0.4)

- **intérêt maximal de l'année en cours** sur chaque carte = maximum théorique d'un livret resté au plafond du 1er janvier au 31 décembre, soit la somme, sur les 24 quinzaines, de plafond × taux de la quinzaine / 24, arrondie au centime une fois. En 2026 : Livret A 367,20 € (22 950 € à 1,60 % en moyenne), LDDS 192,00 €, LEP 251,67 €.
- **Intérêts cumulés** depuis la première opération et **détail par année** (taux moyen, intérêts, solde au 31/12).
- **Intérêts relevés** : pour une année terminée, le montant crédité par la banque, lu sur un relevé importé (§7.3), remplace le calcul pour cette année (solde, années suivantes, contrôles de plafond et de solde). Le calcul reste affiché pour comparaison ; « calcul » y revient, sauf si une opération enregistrée devient impossible. Raison : les intérêts calculés selon les règles des quinzaines peuvent différer de quelques centimes à un ou deux euros de ceux réellement crédités ; l'argent réellement versé fait foi.

---

## 5. PEA

### 5.1 Principe

L'utilisateur saisit ce qu'il détient : **titre, quantité, PRU** (le prix de revient affiché par sa banque, frais de courtage inclus). €scarcell récupère les cours et les dividendes, puis calcule les gains. Il n'y a ni établissement ni journal d'opérations.

| Règle | Détail |
| :--- | :--- |
| Titres | Sociétés de l'Union européenne et de l'EEE, cotées en euros ; un titre coté dans une autre devise est refusé |
| Plus-value | Pas d'impôt tant que l'argent reste dans le plan |
| Dividendes français | Encaissés sans impôt |
| Dividendes étrangers | Retenue à la source du pays, **perdue** (aucun impôt français sur lequel l'imputer) |
| Plafond | 150 000 € de versements (non contrôlé : €scarcell suit des lignes, pas les versements) |
| Saisie | Quantité positive (dix millions de titres au plus), PRU entre 0 et 1 000 000 € |

### 5.2 Recherche de titres

Recherche par nom, mnémonique ou ISIN, résultats au fil de la frappe (après 300 ms sans frappe).

| Critère | Règle |
| :--- | :--- |
| Types | Actions et ETF |
| Places | Cotations en euros : Paris, Amsterdam, Bruxelles, Lisbonne, Milan, Madrid, Xetra, Francfort, Helsinki, Vienne, Dublin, Athènes. Paris est affiché en premier. |
| Éligibilité PEA « probable » | Action dont l'ISIN désigne un pays de l'Espace économique européen, ou action cotée sur une place de la zone euro hors Allemagne |
| « à vérifier » | ETF (l'éligibilité dépend de sa composition) et cotations allemandes (beaucoup de sociétés étrangères y sont cotées) |
| « non » | ISIN d'un émetteur hors EEE |

L'éligibilité est **indicative** (affichée seulement sur l'écran PEA) ; l'utilisateur la vérifie auprès de sa banque.

Symbole de cotation : lettres, chiffres, point, tiret, `^`, `=` ou `_`, 20 caractères au plus ; tout autre symbole est refusé avant d'interroger Yahoo Finance.

### 5.3 Valorisation

| Valeur | Calcul |
| :--- | :--- |
| Investi | quantité × PRU |
| Valeur | quantité × dernier cours (ou × PRU si aucun cours n'est connu) |
| Plus ou moins-value | valeur − investi, en euros et en % |
| Variation sur 1 an | dernier cours / clôture de la séance du même jour un an plus tôt (ou de la séance précédente) − 1, d'après l'historique journalier |

Totaux en haut de page, camembert de répartition des lignes. Modification de la quantité, du PRU et du pays de la société, suppression en deux clics.

### 5.4 Cours

- **Source V1 : Yahoo Finance**, sans clé, depuis la machine de l'utilisateur, pour son seul affichage (aucune rediffusion).
- Yahoo Finance fournit aussi l'historique et les dividendes. Il n'y a pas de source de secours.
- Un cours absent, nul, négatif ou non numérique est ignoré. Un cours sans heure de cotation est daté du moment de la récupération.
- Mise à jour à l'ouverture de la page PEA, puis toutes les 5 minutes tant qu'elle est ouverte, ou à la demande (« Actualiser les cours »).
- Les dividendes et le cours d'il y a un an sont récupérés au plus une fois par jour et par titre : une requête mensuelle sur 10 ans pour les dividendes, une requête journalière sur 2 ans pour le cours d'il y a un an.
- Cours en général **différés d'environ 15 minutes**. L'heure du cours est toujours affichée.
- Seules les cotations en euros sont acceptées : c'est un choix de périmètre d'€scarcell (cours, PRU et plafonds en euros), pas une règle du PEA, dont l'éligibilité dépend du siège de la société.
- Si un titre n'est pas trouvé : saisie manuelle du cours.
- Si Yahoo ne répond pas, le dernier cours enregistré reste affiché, et la saisie manuelle reste possible.

### 5.5 Dividendes

**Source** : historique des détachements fourni par Yahoo Finance (date de détachement, montant par action).

| Donnée | Calcul |
| :--- | :--- |
| Dividende annuel par action | Somme des dividendes détachés sur les 12 derniers mois |
| Fréquence | Nombre de détachements sur 12 mois (annuel, semestriel, trimestriel…) |
| Rendement | Dividende annuel / dernier cours |
| Croissance | Taux annuel moyen entre la première et la dernière année civile complète disponibles (6 ans au plus) |
| Prochain détachement | Chaque détachement des 12 derniers mois décalé d'un an ; le plus proche dans le futur. **Estimation** à confirmer auprès de la société |
| Dividende brut de la ligne | Dividende annuel par action × quantité |

### 5.6 Retenues à la source et dividende net

Le **pays de la société** est déduit, dans cet ordre : du choix de l'utilisateur (« Modifier »), des deux premières lettres de l'ISIN, de la place de cotation (approximation : une société néerlandaise peut être cotée à Paris).

Retenues proposées par défaut (taux appliqués à un résident français, au 1er janvier 2025), **modifiables dans Paramètres** :

| Pays | Retenue | Pays | Retenue |
| :--- | :--- | :--- | :--- |
| France | 0 % | Italie | 26 % |
| Allemagne | 26,375 % | Luxembourg | 15 % |
| Autriche | 27,5 % | Pays-Bas | 15 % |
| Belgique | 30 % | Norvège | 25 % |
| Danemark | 27 % | Pologne | 19 % |
| Espagne | 19 % | Portugal | 25 % |
| Finlande | 20 % | Tchéquie | 15 % |
| Irlande | 25 % | Suède | 30 % |
| Grèce | 5 % | | |

Pays inconnu : retenue comptée à 0 et signalée sur la fiche de la ligne.

**Dividende net** : net = brut − retenue. Aucun impôt français tant que l'argent reste dans le plan ; la retenue n'est pas restituée (BOFiP BOI-RPPM-RCM-40-50-30 : les crédits d'impôt conventionnels ne sont restitués que si les revenus sont imposables, ce qui n'est pas le cas dans un PEA). Vérifié par `tests/fiscalite.rs`.

| Société | Retenue | Net pour 100 € bruts |
| :--- | ---: | ---: |
| Française | 0 % | 100,00 € |
| Néerlandaise | 15 % | 85,00 € |
| Allemande | 26,375 % | 73,62 € |
| Belge | 30 % | 70,00 € |

**Fiche de la ligne** (en cliquant sur son nom) : dividende annuel par action, fréquence, rendement, croissance, prochain détachement estimé, décomposition brut → retenue → net, assemblées générales, puis la courbe.

### 5.7 Courbe et analyse technique

Ouverte en cliquant sur une ligne ou sur un résultat de recherche.

**Courbe** : sur 3 mois, 6 mois, 1 an, 2 ans ou 5 ans, en bougies **journalières ou hebdomadaires**. Quatre représentations : **ligne** (clôtures), **chandeliers japonais**, **barres OHLC**, **Heikin Ashi** (bougies lissées : clôture = moyenne de l'ouverture, du plus haut, du plus bas et de la clôture ; ouverture = milieu de la bougie précédente). Ligne du PRU de l'utilisateur ; marqueur « D » à chaque détachement de dividende ; au survol, date, cours, RSI et, en bougies, ouverture, plus haut et plus bas. Volumes en histogramme sous la courbe (vert en séance de hausse, rouge en séance de baisse), à l'échelle du 98e centile pour qu'une séance exceptionnelle n'écrase pas les autres (les barres plus hautes sont écrêtées). Les indicateurs sont calculés sur un historique plus long que la période affichée (2, 5 ou 10 ans), pour que la moyenne 200 soit disponible. En hebdomadaire, les moyennes s'entendent en semaines.

**Indicateurs** (affichables ou masquables) :

| Indicateur | Paramètres | Lecture |
| :--- | :--- | :--- |
| Moyennes mobiles | 20, 50 et 200 séances | Tendance courte, moyenne et de fond |
| Bandes de Bollinger | 20 séances, ± 2 écarts-types | Excès de hausse ou de baisse, compression |
| Supports et résistances | Sommets et creux locaux (± 5 séances), regroupés à 2 %, au moins 2 contacts ; 3 plus proches de chaque côté | Niveaux où le cours a déjà rebondi ou buté |
| RSI | 14 séances (méthode de Wilder) | Au-dessus de 70 : surachat ; en dessous de 30 : survente |
| MACD | 12, 26, 9 | Croisement de la ligne de signal : changement d'élan |

**Signaux détectés** :

| Signal | Condition | Sens |
| :--- | :--- | :--- |
| Tendance de fond | Cours et moyenne 50 j au-dessus (ou au-dessous) de la moyenne 200 j | Haussier / baissier |
| Croisement doré / de la mort | La moyenne 50 j croise la 200 j dans les 10 dernières séances | Haussier / baissier |
| RSI en surachat / survente | RSI ≥ 70 / ≤ 30 | Baissier / haussier |
| Hors des bandes de Bollinger | Clôture au-dessus de la bande haute / sous la bande basse | Baissier / haussier |
| Compression des bandes | Bandes les plus resserrées depuis 6 mois | Neutre (mouvement fort probable, sens inconnu) |
| Croisement du MACD | Dans les 5 dernières séances | Haussier / baissier |
| Cassure de résistance / de support | Clôture à plus de 1 % au-delà d'un niveau qu'elle n'avait pas franchi 5 séances plus tôt ; **confirmée** si le volume moyen des 5 dernières séances dépasse 1,5 fois celui des 20 précédentes | Haussier / baissier |
| Rebond possible sur support | Cours à moins de 3 % au-dessus d'un support, RSI < 45, dernière séance en hausse | Haussier |
| Structure de tendance | Deux derniers sommets et deux derniers creux (± 5 séances) : tous deux plus hauts = hausse ; plus bas = baisse ; sinon marché sans direction (range) | Haussier / baissier / neutre |
| Confirmation hebdomadaire | La structure hebdomadaire (± 3 semaines), confirmée par la position du cours par rapport à la moyenne 40 semaines, va dans le même sens que la structure journalière ; signal « en désaccord » dans le cas contraire | Haussier / baissier / neutre |
| Double sommet / double fond | Sur 120 séances : deux sommets (creux) à moins de 3 % l'un de l'autre, séparés d'au moins 10 séances, avec un creux (sommet) intermédiaire d'au moins 5 % ; « confirmé » quand le cours franchit ce niveau intermédiaire, « possible » sinon | Baissier / haussier |
| Doji | Corps ≤ 10 % de l'amplitude de la séance | Neutre (hésitation) |
| Marteau | Après 5 séances de baisse : mèche basse ≥ 2 × corps, mèche haute ≤ corps | Haussier |
| Étoile filante | Après 5 séances de hausse : mèche haute ≥ 2 × corps, mèche basse ≤ corps | Baissier |
| Avalement haussier / baissier | Le corps du jour englobe le corps de la veille, de couleur opposée, après une baisse / une hausse | Haussier / baissier |

Ne sont pas détectés, car trop sujets aux fausses détections : tête-épaules, triangles, drapeaux et biseaux. Les graphiques Renko et Point et Figure ne sont pas proposés.

**Synthèse** : « plutôt à la hausse » si les signaux haussiers dépassent les baissiers d'au moins 2, « plutôt à la baisse » dans le cas inverse, sinon « pas de tendance technique nette ».

**Avertissement affiché sous chaque analyse** : l'analyse technique décrit le comportement passé du cours, ne prédit pas l'avenir de façon fiable, beaucoup de signaux se révèlent faux ; ce n'est pas un conseil d'achat ou de vente.


### 5.7 bis Outils de tracé (0.6)

Version légère, sans nouvel indicateur (l'analyse technique reste gelée), **seulement sur la courbe de la fiche ouverte depuis la page Analyse des actions** (pas sur les pages PEA et PEA-PME). Barre d'outils au-dessus de la courbe : **Curseur** (Échap), **Ligne horizontale** (H), **Droite** prolongée des deux côtés (T), **Fibonacci** (F ; niveaux 0 ; 23,6 ; 38,2 ; 50 ; 61,8 ; 78,6 ; 100 % avec leur prix), **Rectangle** (R) ; après la pose, retour au curseur. **Aimant OHLC** (M, actif par défaut) : chaque point posé prend la valeur O, H, L ou C de la bougie la plus proche du curseur (priorité H, L, C, O à égalité ; clôture seule si l'historique n'a pas d'OHLC). **Afficher les tracés** (œil) ; **Mon PRU** en pointillés, affichable ou non. Un clic sur un tracé le sélectionne : couleur, épaisseur, suppression (touche Suppr). Au clavier : Entrée pose un point sur la séance survolée, à son cours de clôture.

| Règle | Fonctionnement |
| :--- | :--- |
| Stockage | Table `traces` (migration 19) : clé (ISIN, sinon symbole), outil, unité d'origine, points en coordonnées métier `[{"ts":…,"price":"64.52"}]` (prix en texte exact), style `{"color":"#2563eb","width":2}`. Validation : nombre de points selon l'outil, prix strictement positifs, couleur et épaisseur |
| Calcul (`escarcell-core::traces`) | Dans l'espace de l'**index de bougie** de l'unité affichée (l'axe saute week-ends et fériés) : bougie qui contient l'horodatage (recherche dichotomique), extrapolation à la cadence moyenne au-delà de la dernière bougie. Prix d'une droite P(i) = P1 + (P2 − P1)(i − i1)/(i2 − i1), calcul entier exact |
| Points confondus | Une droite posée avec ses deux points sur la même bougie est refusée. Affichée dans une unité plus large où ses deux points tombent sur la même bougie, elle n'est pas dessinée (« tracé trop court pour cette unité de temps ») et reste intacte en base ; rectangle et Fibonacci sont dessinés sur une bougie, niveaux exacts |
| Visibilité | Un tracé s'affiche dans toutes les unités de temps (jour, semaine), sauf le cas des points confondus |

### 5.8 Calendrier des dividendes (0.4)

En bas de la page PEA : détachements des 12 prochains mois annoncés ou estimés (même date que l'an dernier ; montant du même coupon, ajusté du changement du dernier dividende par rapport à son équivalent un an plus tôt, sauf au-delà de ±50 %), dividendes détachés à enregistrer (de 15 à 90 jours après le détachement, sans opération de dividende de la ligne datée de 7 jours avant à 60 jours après ; montant net prérempli, modifiable ; « Ignorer » mémorisé), dividendes perçus (opérations, montant net crédité), histogramme mensuel perçu / annoncé / estimé, synthèse (12 derniers et 12 prochains mois, rendement sur valeur et sur PRU, 5 premières lignes). Les dividendes détachés ces 12 derniers mois et pas encore enregistrés comptent comme perçus dans l'histogramme (quantité détenue aujourd'hui), affichés en vert avec les perçus.

### 5.9 Répartition et rééquilibrage (0.4)

**Tous les plans (0.7.5)**, choix par défaut de la page Répartition (sinon PEA ou PEA-PME) : lignes du PEA et du PEA-PME ensemble, en **lecture seule** (ni cible ni rééquilibrage : un versement se fait dans un plan précis). Axes classe, secteur, pays (mêmes règles que ci-dessous : ventilation des ETF, « Inconnu » toujours montré) et **entreprise** (clé : ISIN, sinon symbole ; une société détenue dans les deux plans est additionnée ; un ETF est une seule entreprise, sans transparence). Option « inclure les livrets », décochée par défaut : catégorie « Livrets réglementés » sur chaque axe. **Concentration** des titres par entreprise (`escarcell-core::repartition::concentration`, livrets jamais compris) : part de la première, part des 5 premières, nombre minimal d'entreprises qui font la moitié des titres ; parts tronquées au millionième. Commande `repartition_globale`.

Par plan : module `escarcell-core::repartition`. axes enveloppe, classe (Actions / ETF), secteur (profil Yahoo, correction manuelle), pays (ISIN ou place, sinon saisie de la ligne), ligne ; ETF ventilés à la main sur le secteur et le pays (reste « Non ventilé ») ; part « Inconnu » toujours montrée ; valeurs par catégorie au centime, plus fort reste par titre. Cible sur un axe du PEA (total 100 %, catégories modifiables et supprimables sur les axes secteur et pays ; « Inconnu » et « Non ventilé » exclus de la cible et neutres : parts et écarts calculés sur la partie classée, part non classée d'un titre hors objectif, valeur finale = partie classée + versement ; masquables à l'affichage par axe), tolérance de 5 points par défaut, catégories hors tolérance signalées. Proposition pas à pas, en entiers exacts : achat d'un titre de la ligne qui réduit le plus la somme des carrés des écarts sur la valeur finale (valeur + versement), tant que le versement couvre le titre et le supplément de frais (frais d'un ordre : formule du courtier, §5.9.1) ; option « avec ventes » : ventes d'abord, des seules lignes des catégories en excès au-delà de la tolérance, jusqu'à les y ramener, jamais au-delà de la quantité détenue. Signalés : catégories visées sans ligne, dépassement du plafond de versements. Aucun ordre transmis. Hors 0.4 : composition automatique des ETF, cibles sur plusieurs axes à la fois, liquidités du PEA.

**Saisie guidée de l'exposition d'un ETF (0.8, lot 3).** Un ETF du PEA qui suit un indice hors d'Europe est synthétique : il détient un panier de substitution (souvent des actions européennes) et reçoit la performance de l'indice par un swap. Sa ventilation est donc celle de **l'indice**, publiée par le fournisseur de l'indice, jamais l'inventaire du fonds (vérifié le 06/12/2026 : fichiers « Actifs du fonds » d'Amundi pour CW8, EWLD, DCAM, à 33 % d'Allemagne et 20 % d'États-Unis ; fiches iShares WPEA et WPEH sans répartition).

| Règle | Fonctionnement |
| :--- | :--- |
| ETF reconnus | Par l'ISIN, dans la liste `escarcell-core::expositions` (ETF conseillés par Avenue des Investisseurs, page trackers du 13/07/2026) dont l'indice a ses cases : MSCI World (CW8, EWLD, DCAM, WPEA, WPEH couvert, LWLD levier ×2 : mêmes parts que l'indice). Autres indices : à ajouter avec leurs cases |
| Cases | MSCI World : les 23 pays développés de MSCI et une case « autres, non détaillés » (comptée « Non ventilé ») ; les 11 secteurs GICS, nommés comme les secteurs d'€scarcell (nom anglais du fournisseur affiché à côté) |
| Aucun pourcentage livré | Données de l'indice sous licence (charte, règle 6). L'écran ouvre la page officielle de l'indice dans le navigateur (`https://www.msci.com/indexes/index/990100/msci-world-index`) ; l'utilisateur recopie les pourcentages et la date des données. L'application ne télécharge rien |
| Contrôles | Cases connues, parts positives, total à 100 % à 0,1 point près (arrondis de la source). Au-dessus de 100 %, l'excédent est retiré de la plus grande part ; en dessous, le manque est « Non ventilé » ; les deux sont dits après l'enregistrement. Date valide, pas dans le futur |
| Un indice, une saisie | La saisie est gardée par indice (`exposition.<indice>.pays`, `.secteur`, `.date`) et proposée aux autres ETF détenus du même indice, cochés par défaut |
| Provenance | `ventilation.source.<symbole>` (« MSCI World Index (MSCI), saisie », ou « saisie libre ») et `ventilation.date.<symbole>`, affichées sur la liste des ETF ; au-delà de 6 mois, « pensez à la mettre à jour » (sans notification) |
| Saisie libre | Toujours possible (« Saisie libre à la place ») ; elle remplace la provenance |
| Écarté | Secteurs proposés par Yahoo (piste 1 de la spécification 0.8) : la donnée n'est servie que par une adresse protégée par cookie et jeton (charte, règle 6). Import d'un fichier : MSCI n'en publie pas ; un inventaire de fonds serait de toute façon refusé |

#### 5.9.1 Formule de frais du courtier (0.8)

Section **« Mon courtier »** de la répartition d'un plan (PEA, PEA-PME) : une formule par plan, commune au rééquilibrage et au plan de versements (§5.15). Module `escarcell-core::courtage`, commandes `courtage` et `definir_courtage`.

| Règle | Fonctionnement |
| :--- | :--- |
| Barème | Tranches successives, chacune jusqu'à un montant d'ordre **inclus**, la dernière sans limite ; dans une tranche, frais = fixe + pourcentage × montant (arrondi au centime le plus proche), au moins le minimum, au plus le plafond. Une vente se compte en valeur absolue |
| Plafond légal | Sur le PEA et le PEA-PME, frais ramenés à 0,50 % du montant d'un ordre passé en ligne (arrondi vers le bas), pour toutes les formules |
| Formules prêtes | Fortuneo Starter (premier ordre du mois gratuit jusqu'à 500 €, sinon 0,35 %), Fortuneo Progress (4,90 € jusqu'à 3 000 €, puis 0,15 %), Fortuneo Trader Pro (9,50 € jusqu'à 10 000 €, puis 0,10 %), Bourse Direct (0,99 € / 1,90 € / 2,90 € / 3,80 € jusqu'à 500 / 1 000 / 2 000 / 4 400 €, puis 0,09 %), BoursoBank Découverte (1,99 € jusqu'à 500 €, puis 0,60 %), Saxo Classic (0,08 %, 2 € au minimum), Trade Republic (1 € ; gratuit en plan programmé), banque traditionnelle (repère d'Avenue des Investisseurs : 0,50 %, puis 0,45 % au-delà de 7 500 €). Chacune avec sa source et sa date de consultation (06/12/2026), affichées. Offres promotionnelles non simulées. Montant minimal d'un ordre non repris quand les sources se contredisent (Bourse Direct, BoursoBank) |
| Personnalisée | Grille saisie (10 tranches au plus ; fixe, minimum et plafond de 0 à 1 000 € ; pourcentage de 0 à 10 % ; bornes croissantes) et montant minimal d'un ordre (0 à 100 000 €) |
| Ordre gratuit du mois | €scarcell ne connaît pas les ordres déjà passés dans le mois : la gratuité n'entre jamais dans les totaux. La proposition signale l'ordre (le plus cher en frais parmi ceux sous le seuil) dont les frais seraient offerts s'il est passé en premier dans le mois |
| Montant minimal d'un ordre | Un ordre plus petit n'est pas proposé : sa ligne est écartée (la plus petite d'abord), le calcul est refait sans elle, et la ligne est signalée |
| Reprise | Sans formule choisie, les réglages de la 0.4 à la 0.7.5 (`repartition*.frais_fixes_cents`, `frais_micro` : le plus grand d'un minimum et d'un pourcentage) deviennent une grille personnalisée à une tranche, plafond légal en plus. Les anciennes clés ne sont ni modifiées ni supprimées |
| Stockage | `parametres` : `courtage.<pea|pea_pme>.formule`, `.tranches` (une tranche par ligne, montants en centimes, taux en millionièmes), `.ordre_minimum_cents`. Pas de migration du schéma |
| Affichage | Formule, remarques, source et date ; grille personnalisée modifiable ; frais estimés pour des ordres de 100 € à 10 000 € |

### 5.10 Simulation d'un retrait (0.4)

Depuis la 0.8 : onglet « Retrait du PEA » de la page **Fiscalité** (menu Outils), à côté de l'onglet PER (§5.17).

Module `escarcell-core::retrait_pea`. valeur (titres, liquidités à ajouter), versements nets (réglages de « Mon épargne », sinon opérations, sinon montant investi = quantité × PRU, signalé comme approximation : les plus-values réalisées et les dividendes réinvestis ne sont pas des versements) et date d'ouverture préremplis et modifiables. Part de gain = retrait × (valeur − versements) / valeur, arrondie au centime, nulle si le plan est en perte ; impôt et prélèvements arrondis chacun au centime. Moins de 5 ans (date ≥ ouverture + 5 ans) : clôture (exceptions signalées : création/reprise d'entreprise, licenciement, invalidité, retraite anticipée), 12,8 % d'impôt sur le revenu + prélèvements sociaux, option pour le barème signalée ; 5 ans et plus : prélèvements sociaux seuls, plan ouvert sauf retrait de toute la valeur. Prélèvements sociaux 17,2 % jusqu'au 31/12/2025, 18,6 % depuis le 01/01/2026 (LFSS 2026). Ouverture avant 2018 : taux historiques non gérés, calcul marqué approximatif. Sources : impots.gouv.fr, service-public.gouv.fr F2385, BOFiP BOI-RPPM-RCM-40-50. Rien n'est enregistré.


### 5.11 PEA-PME (0.5)

Page **PEA-PME** dans le menu : le même moteur que le PEA (lignes, cours, dividendes nets, calendrier des dividendes, répartition et rééquilibrage, simulation d'un retrait, courbes), sur des lignes séparées (`positions.enveloppe = 'PEA_PME'`, compte de type `PEA_PME`). Les réglages de répartition sont propres à chaque enveloppe (`repartition.*` pour le PEA, `repartition_pea_pme.*` pour le PEA-PME) ; la ventilation des ETF est commune.

| Règle | Fonctionnement |
| :--- | :--- |
| Plafonds (`escarcell-core::plafonds_pea`, valeurs datées dans `params.rs`) | PEA : 150 000 € ; PEA + PEA-PME : 225 000 € au total (loi PACTE, depuis le 24/05/2019) ; donc PEA-PME seul jusqu'à 225 000 € |
| Assiette | **Versements bruts cumulés** depuis l'ouverture ; les retraits ne libèrent aucune capacité ; plus ou moins-values et dividendes réinvestis ne comptent pas |
| Capacités | Reste PEA = min(150 000 − PEA, 225 000 − total) ; reste PEA-PME = 225 000 − total ; jamais négatifs |
| Saisie | Versements et date d'ouverture de chaque plan dans « Mon épargne » ; refus au-delà de 150 000 € (PEA), 225 000 € (PEA-PME) ou 225 000 € au total ; ouverture du PEA-PME à partir de mars 2014 |
| Tableau de bord | PEA-PME dans le patrimoine, la plus-value, les dividendes, le camembert par enveloppe et les alertes ; « Mon épargne » : jauge du plafond commun et capacités restantes |
| Import | Photo du portefeuille sur la page PEA-PME (un export marqué PEA-PME y est accepté ; sur la page PEA, il est refusé avec un renvoi vers la page PEA-PME). L'historique d'opérations reste réservé au PEA et aux livrets |
| Rééquilibrage | Un versement proposé au-delà de la capacité restante de l'enveloppe est signalé |
| Retrait | Mêmes règles fiscales que le PEA (prélèvements sociaux, impôt sur le revenu avant 5 ans, clôture) |
| Hors périmètre | Titres non cotés ; vérification de l'éligibilité PME/ETI d'un titre |

### 5.12 Référentiel des valeurs Euronext (0.6, en cours)

Page **Analyse des actions** : liste locale des actions cotées sur Euronext, consultable hors ligne (`escarcell-core::referentiel`, table `instruments`, migration 15).

| Règle | Fonctionnement |
| :--- | :--- |
| Source | Liste des actions de live.euronext.com (CSV `;`, en-tête `Name;ISIN;Symbol;Market;Currency;…` puis trois lignes de titre dont la date). **Téléchargée à la demande** (POST vers `pd_es/data/stocks/download?mics=dm_all_stock`, adresse vérifiée le 01/12/2026), ou **importée** depuis un fichier téléchargé sur le site. Seuls le nom, l'ISIN, le mnémonique, le marché et la devise sont lus ; les cours du fichier ne le sont pas |
| Réseau | Une requête, avec un agent `escarcell/<version>` (jamais celui d'un navigateur). 403 ou 429 : arrêt et message « Euronext a refusé l'accès, réessayez plus tard », sans nouvel essai ; erreur 5xx ou réseau : un seul nouvel essai 5 secondes plus tard |
| Contrôle | En-tête inattendu : tout le fichier est rejeté et le référentiel actuel conservé. Lignes ignorées et comptées : ISIN invalide (clé de Luhn), cotation hors euro (choix de périmètre : €scarcell ne gère pas les devises ; ces titres peuvent pourtant être éligibles au PEA, ce que la page Analyse des actions indique), marché secondaire (Euronext Global Equity Market, EuroTLX, Trading After Hours) |
| Identification | (ISIN, MIC). Le MIC est déduit du nom du marché (table de `params.rs`) ; « Euronext Paris, Brussels » donne une valeur par place. Symbole Yahoo = mnémonique + suffixe de la place |
| Mise à jour | Manuelle ; suggérée au-delà de 30 jours, jamais lancée seule. Copie de sécurité avant ; compte rendu (ajoutées, modifiées, disparues, de retour, lignes ignorées). Une valeur absente est marquée disparue, jamais supprimée |
| Recherche | Nom, mnémonique ou ISIN, sans tenir compte des accents ni des majuscules ; ISIN exact, puis mnémonique, puis nom ; places de Paris d'abord ; 50 résultats au plus |
| PEA (indicatif) | « probable » : ISIN valide d'un pays de l'EEE (liste dans `params.rs`) hors liste des SIIC (`catalogue/siic.toml`, maintenue à la main et datée) ; « non » : SIIC ou pays hors EEE ; « inconnue » : ISIN invalide. Mention : le pays de l'ISIN n'est pas forcément celui du siège social |
| PEA-PME (indicatif) | « déclarée » d'après la liste publique d'Euronext des sociétés qui se déclarent éligibles (classeur Excel de euronext.com/pea-pme, dont le nom change à chaque mise à jour : **importé par l'utilisateur**) ; toute cellule qui est un ISIN valide est retenue (moins de 10 : fichier rejeté) ; « non déclarée » pour les autres valeurs ; « inconnue » tant que la liste n'est pas importée. La liste est gardée et réappliquée à chaque mise à jour du référentiel |
| Statut forcé | « oui » ou « non » pour toutes les cotations d'un ISIN, affiché « modifié à la main » ; jamais écrasé par une mise à jour ; retour au calcul possible |
| Lignes détenues | Rapprochées par ISIN : la recherche indique les enveloppes où la valeur est détenue |
| Historique | **Pas d'historique Euronext** : l'export complet prévu n'existe plus (01/12/2026) et la seule source repérée est chiffrée, ce qu'€scarcell ne contourne pas. Yahoo reste la source des cours et de l'historique. La lecture d'un historique CSV et le calendrier des séances (week-ends, 1er janvier, Vendredi saint, lundi de Pâques, 1er mai, 25 et 26 décembre) restent dans le cœur, non branchés |


### 5.13 Fiche d'une valeur (0.6, en cours)

Ouverte depuis la page Analyse des actions (nom de la valeur) ou depuis une ligne du PEA ou du PEA-PME (lien « fiche »). Des faits et des calculs, jamais de verdict : ni « acheter » ni « surévalué », pas de couleur rouge ou verte sur un ratio. Mention permanente : « €scarcell présente des données et des calculs. Ce n'est pas un conseil en investissement. »

| Partie | Contenu |
| :--- | :--- |
| Aperçu | Cours (Yahoo Finance à l'ouverture, sinon dernier cours enregistré ; source et heure affichées), éligibilité indicative PEA et PEA-PME, position détenue (quantité, PRU, plus ou moins-value), courbe des cours |
| Profil | Secteur (traduit) et industrie d'après la recherche Yahoo, récupérés avec les fondamentaux (même cache de 30 jours) ; pays du siège social et site web à saisir. La saisie manuelle remplace tout le profil et n'est jamais écrasée (`profils_societes`) |
| Fondamentaux | Par exercice : chiffre d'affaires, EBITDA, résultat opérationnel, résultat net part du groupe, dette brute, trésorerie, capitaux propres, nombre moyen d'actions, dividende par action. Saisie en millions de la devise de publication. Badge de source par exercice (« Saisi », « Yahoo, le … », « Saisi + Yahoo ») |
| Petites courbes | Chiffre d'affaires, bénéfice par action et dividende par action, du plus ancien au plus récent exercice connu (deux exercices au moins) |
| Ratios (`escarcell-core::ratios`) | BPA, PER et rendement (au cours actuel, dernier exercice), taux de distribution, marges opérationnelle et nette, dette nette, dette nette / EBITDA, gearing, ROE, croissance annualisée sur 3 et 5 ans (chiffre d'affaires, BPA, dividende), nombre d'exercices de dividende stable ou en hausse. Info-bulle : définition, formule, limite |
| Résultats | Valeur, « non significatif » (dénominateur nul ou négatif : perte, capitaux propres négatifs, point de départ nul) ou « indisponible » (donnée manquante, cours et comptes dans des devises différentes : pas de conversion) |
| Sources | Les ratios ne sont jamais repris d'une source externe : seuls les chiffres bruts sont stockés (`fondamentaux`, clé isin + exercice + source). Saisie manuelle prioritaire champ par champ ; une récupération automatique ne la modifie jamais |
| Récupération automatique | Yahoo Finance, séries annuelles sur 10 ans (`ws/fundamentals-timeseries`, sans jeton ; accès vérifié le 01/12/2026) : chiffre d'affaires, EBITDA, résultat opérationnel, résultat net part du groupe, dette totale, trésorerie, capitaux propres, nombre moyen d'actions (dilué, sinon de base). Le dividende par action n'y figure pas : il se saisit. Valeurs converties exactement en entiers (lecteur JSON du cœur, sans nombre à virgule). Déclenchée à l'ouverture de la fiche si la dernière tentative a plus de 30 jours, ou par « Actualiser » ; jamais en arrière-plan. Réponse inattendue : rejetée en entier, rien n'est enregistré. Échec : « Données automatiques indisponibles — vous pouvez les saisir », données en cache conservées, aucun nouvel essai automatique avant 30 jours |
| Mes notes | Thèse en texte libre et grille facultative des avantages concurrentiels (marque, coûts de changement, effets de réseau, coûts, brevets et licences, autre), cochée par l'utilisateur seul (`notes_recherche`) |
| Unités | Montants des comptes en unités entières de la devise de publication (comptes publiés arrondis au million ou au millier) ; actions en unités ; BPA, DPA et cours en millionièmes ; ratios en millionièmes. Calculs intermédiaires en `i128`, arrondis explicites ; un dépassement rend « indisponible », jamais une valeur fausse. La croissance annualisée (racine n-ième) passe par un nombre à virgule |


### 5.14 Critères personnels et suivi (0.6, en cours)

Section **Mes critères et ma liste de surveillance** de la page **Analyse des actions** (sous la recherche) : une aide au choix de nouvelles valeurs, pas un jugement sur les lignes détenues. €scarcell ne fournit **aucun critère** : aucune règle par défaut, aucun critère créé à l'installation ni par une migration. L'utilisateur crée les siens ; l'application les évalue (`escarcell-core::criteres`, tables `criteres` et `surveillance`, migration 17).

| Règle | Fonctionnement |
| :--- | :--- |
| Critère | Nom libre, mesure du catalogue, opérateur (<, ≤, >, ≥, =, ≠ ; « est » ou « n'est pas » pour un texte ou un oui/non), seuil. Activable, supprimable |
| Mesures « valeur » | PER, rendement, taux de distribution, marges opérationnelle et nette, dette nette / EBITDA, gearing, ROE, croissance sur 5 ans (chiffre d'affaires, BPA, dividende), exercices de dividende stable ou en hausse, cours, éligibilité PEA et PEA-PME, secteur, pays du siège (profil de la fiche) |
| Mesures « portefeuille » | Partie repliée en bas de la section ; servent aussi à la simulation « Si j'achète… » (état avant et après). Poids de chaque ligne, nombre de lignes, poids de chaque secteur, poids de chaque pays ; sur le PEA, le PEA-PME ou les deux (`criteres.enveloppe`, ajout à la spécification). Secteur : celui de la fiche, sinon celui du profil du titre ; pays : celui de la ligne |
| Résultat | Respecté, non respecté ou **non évaluable** : donnée manquante, ratio non significatif, seuil illisible ou mesure inconnue du catalogue. Une donnée manquante n'est jamais comptée comme respectée. Pour le portefeuille : respecté seulement si chaque ligne, secteur ou pays l'est ; un secteur ou un pays inconnu est non évaluable |
| Unités | Seuils numériques en millionièmes : un pourcentage est saisi en % (5 % → 50 000), un nombre tel quel (PER 15 → 15 000 000) |
| Tableau de suivi | Valeurs de la liste de surveillance seulement (bouton « Suivre » des résultats de recherche ; une ligne détenue y figure si elle est suivie, avec son badge), une colonne par critère « valeur » actif (✓, ✗, —) ; filtre « tous les critères respectés », tri par nom ou par nombre de critères respectés ; la fiche s'ouvre d'un clic. Sans appel réseau : derniers cours enregistrés (la fiche enregistre le cours qu'elle récupère) et données fondamentales déjà récupérées. Pas d'alerte de prix |
| Vocabulaire | « Critère respecté » ou « non respecté » : aucun jugement sur la valeur ni sur le portefeuille |


### 5.15 Simulation d'un achat et plan de versements (0.6)

**Plan de versements repris en 0.8 (lot 2)** sous le nom **« Mon versement »**, après une pause (01/12/2026) : il était jugé incompréhensible (deux cibles sans lien, jargon, trois boutons « Enregistrer », frais réduits à un minimum par ordre). Le calcul est gardé, avec les frais du courtier en plus.

Des calculs au dernier cours connu, **sans aucune écriture** dans le portefeuille, sans vente proposée et sans conseil sur le moment d'acheter (`escarcell-core::versements`).

| Partie | Fonctionnement |
| :--- | :--- |
| « Si j'achète… » (fiche d'une valeur) | Enveloppe (PEA ou PEA-PME), montant, financement par un **nouveau versement** ou par les **liquidités** de l'enveloppe. Résultat : nombre d'actions entières (arrondi à l'inférieur) et reste, poids de chaque ligne avant et après, nombre de lignes, poids de la plus grosse ligne, capacité de versement restante avant et après (nouveau versement seulement ; dépassement du plafond signalé), état avant et après des critères personnels portant sur le portefeuille |
| « Mon versement » (page PEA ou PEA-PME, encadré) | Trois questions visibles : 1. **combien, et à quel rythme** (montant ; chaque mois, chaque trimestre ou une seule fois) ; 2. **quoi acheter, et dans quelles proportions** (proportions par valeur, total affiché en permanence : « 100 % ✓ », « il manque 5 % » ; par défaut, les proportions actuelles des lignes détenues, total exactement 100 % par plus fort reste ; une valeur non détenue peut être ajoutée) ; 3. **chez quel courtier** (formule de « Mon courtier », §5.9.1, modifiable sur place ; case « plan d'investissement programmé » si la formule y offre les frais). Un seul bouton **« Enregistrer mon plan »** (proportions ≠ 100 % refusées, rien n'est écrit). La réponse se recalcule à chaque changement, sans rien enregistrer (commande `apercu_plan_versements`). Réglages avancés repliés : écart accepté pour « proportions atteintes » (1 point par défaut) et montant minimal d'un ordre propre au plan. Proportions par valeur (`cibles_versement`, migration 18), distinctes de la cible par catégorie de la Répartition, ce que l'écran rappelle. Une ligne détenue hors du plan ne reçoit rien et est signalée. Réglages : `plans_versement` (fréquence « unique » ajoutée sans migration), `parametres` `versements.<plan>.plan_programme` |
| Frais (0.8) | Formule du courtier du plan, plafond légal compris. Le montant d'un ordre plus ses frais ne dépasse jamais sa part du versement ; le total des ordres, des frais et du reste fait exactement le versement. Montant minimal d'un ordre : le plus grand de celui du plan et de celui du courtier. Ordre gratuit du mois : signalé, compté dans les frais. Plan programmé avec une formule qui l'offre : aucun frais |
| Calcul d'un versement | Total après versement T = ΣV + M ; manque d_i = max(0, w_i·T − V_i) ; montant a_i = M·d_i / Σd (prorata des cibles si toutes les lignes restantes sont à leur cible) ; actions entières, frais compris (le plus grand nombre de titres dont le coût et les frais tiennent dans a_i) ; tant qu'un ordre est sous le minimum, la plus petite ligne concernée est reportée au versement suivant et le calcul refait sur les autres ; reliquat : une action de plus sur la ligne au plus grand manque restant tant que son cours et le supplément de frais tiennent. Cibles ≠ 100 % ou cours inconnu : plan non calculé, avec la raison |
| Résultat | En phrases : « achetez N titres de X, environ … (frais …) » par ordre, frais estimés et formule, ordre dont les frais seraient offerts s'il est le premier du mois, reste sur le compte espèces (« un titre ne se coupe pas »), lignes reportées (sous le montant minimal), lignes hors du plan ; poids avant, après et voulus dans un détail replié ; pour un rythme régulier seulement : projection du nombre de versements pour être à moins de l'écart accepté de chaque proportion (à cours constants, frais compris, 600 au plus) et date d'atteinte du plafond au rythme du plan (versements bruts), dernier versement plafonné ; un versement au-delà de la capacité restante est plafonné et signalé |

---

### 5.17 PER (0.8, lot 4)

Onglet **PER** de la page **Fiscalité** : simulation d'un versement volontaire. Modules `escarcell-core::impot` (impôt au barème) et `escarcell-core::per`, commande `simuler_per` (calcul pur, rien n'est enregistré).

| Règle | Fonctionnement |
| :--- | :--- |
| Saisie | Situation (personne seule ou couple soumis à imposition commune), nombre de parts tel que sur l'avis d'impôt (par demi-part, 20 au plus), case parent isolé, revenu net imposable du foyer, plafond épargne retraite disponible (avis d'impôt ; à défaut, revenus professionnels de 2025 pour un plafond indicatif, signalé), montant envisagé, moins de 70 ans |
| Impôt | Barème des revenus 2025 (0 % jusqu'à 11 600 €, 11 % jusqu'à 29 579 €, 30 % jusqu'à 84 577 €, 41 % jusqu'à 181 917 €, 45 % au-delà), appliqué par tranche aux bornes multipliées par le nombre de parts, tronqué au centime comme les exemples de service-public ; plafonnement du quotient familial (1 807 € par demi-part au-delà de la base ; 4 262 € pour la part du premier enfant d'un parent isolé) ; décote (897 € ou 1 483 € moins 45,25 % de l'impôt brut, jamais plus que l'impôt) ; impôt sous 61 € non recouvré |
| PER | Part déductible = le plus petit du versement et du plafond, nulle après 70 ans (versements depuis le 01/01/2026), jamais plus que le revenu ; impôt en moins = impôt à payer sans versement − avec (calcul complet, jamais « versement × tranche ») ; coût net ; tranche avant et après ; montant déductible jusqu'auquel la tranche ne change pas. Plafond indicatif : 10 % des revenus professionnels de 2025, entre 4 710 € et 37 680 € |
| Toujours affiché | La déduction est un report d'impôt : à la sortie en capital, versements déduits imposés au barème, gains à 31,4 % ; dernier barème publié (revenus 2025) utilisé, celui de l'année du versement étant fixé par la loi de finances suivante ; sources ; « pas un conseil » |
| Hors périmètre, signalé | Réductions et crédits d'impôt, contribution sur les hauts revenus, demi-parts spéciales, résidence alternée, mise en commun des plafonds d'un couple, versements de travailleurs non salariés, PER d'entreprise ; calcul de la sortie |

### 5.16 Positions (0.7.5)

Page **Positions** (menu Patrimoine, après PEA-PME ; commande `positions_tous_plans`) : toutes les lignes du PEA et du PEA-PME, calculées comme sur les pages des plans, en **lecture seule** (lien vers la page du plan pour modifier, vers la fiche par le nom).

| Colonne | Contenu |
| :--- | :--- |
| Titre | Nom (fiche si l'ISIN est connu), symbole et plan |
| Plan | PEA ou PEA-PME ; une même société détenue dans les deux occupe deux lignes |
| Quantité, PRU, cours | Cours marqué « saisi » s'il est manuel |
| Valeur | Avec le poids dans les titres ; poids dans le patrimoine (livrets compris) dans l'export |
| Plus-value | En euros et en % de l'investi |
| Jour | Variation du jour de la ligne (§3.3), sinon « — » avec la raison au survol |
| Secteur, pays | Ceux de la répartition (correction manuelle comprise) ; « ETF » pour un ETF |

Tri par colonne (valeur décroissante par défaut), filtre par plan avec total de la sélection, export CSV. En haut : valeur des titres et part du patrimoine, investi, plus-value latente, variation du jour. Fenêtre étroite : Titre (avec symbole et plan), Valeur et Plus-value restent visibles, les autres colonnes se déplient.

## 6. Alertes et nouvelles versions

### 6.1 Alertes

Affichées sur le tableau de bord, pour les 45 prochains jours, triées par date :

| Alerte | Origine |
| :--- | :--- |
| Détachement de dividende | Date estimée (§5.5), pour chaque ligne du PEA |
| Assemblée générale | Date saisie par l'utilisateur sur la fiche de la ligne (avec une note facultative) |

Source conseillée pour les dates d'AG des sociétés françaises : l'avis de réunion publié au **BALO** (Bulletin des annonces légales obligatoires, journal-officiel.gouv.fr) et l'espace « Actionnaires » du site de la société. La récupération automatique depuis les données ouvertes du BALO est prévue (§9).

### 6.2 Nouvelles versions

Si l'utilisateur l'active dans Paramètres (**désactivé par défaut**, pour qu'€scarcell ne contacte aucun serveur sans son accord), €scarcell demande au démarrage à GitHub la liste des versions publiées du dépôt (`repository` de `app/src-tauri/Cargo.toml`) et compare la plus récente, préversions comprises, à la version installée. Si elle est plus récente, un bandeau propose d'ouvrir la page de la version. Aucune donnée d'€scarcell n'est envoyée (GitHub voit seulement l'adresse IP, comme pour toute page web) ; rien n'est téléchargé ni installé automatiquement. Bouton « Vérifier maintenant » dans Paramètres.

### 6.3 Connexions réseau

| Service | Déclencheur | Contenu de la requête |
| :--- | :--- | :--- |
| Yahoo Finance | Page PEA : recherche, cours, dividendes, courbes ; fiche d'une valeur : cours et données fondamentales | Texte recherché, ISIN ou symbole du titre ; jamais de quantité, de PRU ni de montant |
| GitHub (api.github.com) | Vérification des versions, si activée, ou bouton « Vérifier maintenant » | Liste des versions publiées |
| Euronext (live.euronext.com) | Bouton « Télécharger la liste » ou « Mettre à jour » de la page Analyse des actions, jamais automatiquement | Demande de la liste des actions (format CSV) ; aucune donnée de l'utilisateur. L'application s'identifie (`escarcell/<version> (+https://github.com/ChatCarbo/Escarcell)`) |

Toutes les requêtes portent l'agent `escarcell/<version> (+https://github.com/ChatCarbo/Escarcell)` : €scarcell ne se fait jamais passer pour un navigateur (accepté par Yahoo Finance et Euronext, vérifié le 01/12/2026). Aucune autre connexion. €scarcell communique donc avec l'extérieur pour lire des données publiques, mais **ne transmet aucune donnée de l'utilisateur**. Les pages Livrets et Tableau de bord fonctionnent hors ligne (le tableau de bord utilise les derniers cours enregistrés).

---

## 7. Paramètres

| Action | Fonctionnement |
| :--- | :--- |
| Sauvegarde chiffrée (0.4) | Fichier `escarcell-AAAA-MM-JJ-HHMM.escarcell` chiffré par mot de passe (§7.2) ; mot de passe de 12 caractères minimum, saisi deux fois, avec indicateur de robustesse et case « j'ai compris qu'un oubli rend la sauvegarde illisible » |
| Sauvegarde non chiffrée | Copie cohérente de toute la base (`escarcell-AAAA-MM-JJ.db`), toujours proposée en lien secondaire |
| Restaurer | Fichier `.escarcell` ou `.escarcelle` (nom d'avant le changement ; mot de passe demandé) ou `.db`. Affiche la date, l'appareil et la version de la sauvegarde, demande confirmation, fait une **copie de sécurité** de la base actuelle (`escarcell-avant-restauration-AAAAMMJJ-HHMMSS.db` dans le dossier de données, 5 dernières conservées), remplace les données, met le schéma à jour si la sauvegarde est ancienne et **refuse** une sauvegarde venant d'une version plus récente |
| Écritures | Toute sauvegarde est écrite dans un fichier temporaire puis renommée : un échec ne détruit pas une ancienne sauvegarde du même nom |
| Tout effacer | Supprime toutes les données après saisie du mot EFFACER ; le schéma est conservé |
| Retenues à la source | Tableau des pays : taux en vigueur, taux par défaut, modification et retour à la valeur par défaut |
| Nouvelles versions | Vérification au démarrage (case à cocher) et « Vérifier maintenant » |

Depuis la 0.6.5, la sauvegarde, la restauration et l'effacement sont sur la page **Sauvegarde** ; la vérification des nouvelles versions est dans **Aide et à propos** (§7.5).

### 7.2 Format de la sauvegarde chiffrée (`.escarcell`)

| Partie | Contenu | Chiffré |
| :--- | :--- | :--- |
| En-tête (57 octets) | « ESCA », version du format (1), paramètres Argon2id m (Kio), t, p en u32 petit-boutiste, sel (16 octets), nonce (24 octets) | Non, mais authentifié (données associées) |
| Métadonnées | `cree_le` (UTC), `version_escarcelle`, `version_schema`, `appareil`, une par ligne `clé=valeur` | Oui |
| Données | Copie cohérente de la base SQLite (`VACUUM INTO`) | Oui |

- Clé de 32 octets dérivée par **Argon2id** (64 Mio, 3 itérations, 1 fil pour les nouvelles sauvegardes ; paramètres lus dans l'en-tête, bornés à 1 Gio, 10 itérations, 8 fils pour qu'un en-tête modifié ne bloque pas la machine).
- Chiffrement authentifié **XChaCha20-Poly1305** : un octet modifié, n'importe où, est détecté.
- Bibliothèques RustCrypto (`argon2`, `chacha20poly1305`), aléa du système (`getrandom`), clé et données en clair effacées de la mémoire après usage (`zeroize`).
- Mot de passe faux et fichier altéré donnent le même message, sans dire lequel.
- Le format est vérifié par un **vecteur de référence produit par une implémentation indépendante** (Python, bibliothèque `cryptography`), en plus des tests d'aller-retour.
- Écart à la spécification 0.4 : les données ne sont pas compressées (une base €scarcell pèse quelques centaines de Kio). La sauvegarde automatique (0.7) utilise ce même format : voir §7.6.

### 7.3 Import

Bouton **Importer…** sur la page PEA, à côté d'« Exporter en CSV », et **Importer un relevé…** sur la page Livrets. Le fichier est lu sans réglage : classeur (.xlsx, .xls, .ods, reconnu à son contenu, bibliothèque `calamine`), tableau HTML (exports « Excel » de certaines banques) ou texte CSV. La ligne d'en-tête est cherchée dans les 30 premières lignes. Le fichier est classé :

- **photo du portefeuille** si l'en-tête contient une quantité, un prix de revient et un ISIN, un symbole ou un nom (intitulés français et anglais : Moning `Total Shares`/`Price average`, BoursoBank `quantity`/`buyingPrice`, `Quantité`, `PRU`, `Prix de revient`…) ;
- **historique d'opérations** s'il contient date, compte et type (tableau ci-dessous).

| Photo du portefeuille | Fonctionnement |
| :--- | :--- |
| Correspondance | Titre retrouvé par ISIN, puis par symbole : celui du fichier (Moning), celui trouvé sur Yahoo Finance d'après l'ISIN, le mnémonique du libellé (Fortuneo « (TTE) » → TTE.PA, s'il est coté), ou en dernier recours d'après le nom nettoyé (« PF28 » retiré ; signalé « à vérifier »). Export dont le titre mentionne un PEA-PME refusé |
| Statuts | Nouvelle, mise à jour (avant → après), inchangée, ignorée (total, liquidités, quantité nulle, doublon regroupé, ligne « Solde position … » de l'export détaillé Fortuneo, qui répète la ligne du titre), erreur (ISIN invalide, quantité ou PRU illisible, titre coté hors euro, ligne calculée par le journal) |
| Écriture | Une transaction après copie de sécurité ; le pays d'une ligne mise à jour est gardé ; plusieurs lignes saisies pour un même titre sont remplacées par une seule ; lignes absentes du fichier supprimées seulement sur demande |

#### Historique d'opérations

| Étape | Fonctionnement |
| :--- | :--- |
| Fichier | 20 Mo et 100 000 lignes au plus. Encodage détecté : UTF-16 (marque d'ordre), UTF-8 (avec ou sans marque), sinon Windows-1252. Séparateur : celui de `;`, tabulation, `,` qui donne le plus de lignes ayant autant de champs que l'en-tête (à égalité, dans cet ordre). Séparateur décimal : vote des valeurs non ambiguës (`1,234` ne vote pas), la virgule à égalité ; toujours le point si le séparateur de champs est la virgule |
| Format de référence | `date;compte;type;isin;libelle;quantite;prix_unitaire;montant;frais;devise;note`, modèle téléchargeable. Synonymes d'en-tête reconnus (Date d'opération, Qté, Cours, Courtage…) |
| Types | PEA : achat, vente, dividende, versement, retrait, frais. Livrets : versement, retrait, **solde** (solde de départ, ajouté à la spec), interets |
| Nombres | Espaces, espaces insécables, apostrophes et l'autre séparateur admis comme séparateurs de milliers (groupes de 3 chiffres) ; 2 décimales pour les montants, 6 pour les quantités et les prix (zéros finaux admis) ; montant négatif admis pour un retrait ou des frais (relevé signé) |
| Achat, vente | ISIN valide obligatoire ; montant = quantité × prix arrondi au centime (un montant du fichier, frais compris ou non, est comparé au centime près : avertissement sinon) ; frais ajoutés au PRU |
| Erreurs (ligne non importée) | Champ illisible, ISIN invalide, type impossible pour le compte, devise autre que l'euro, date future, livret avant le 01/02/2020, PEA avant juillet 1992, vente supérieure à la quantité détenue à sa date, retrait supérieur au solde, solde de départ en double ou postérieur à une opération, solde de départ au-delà d'une fois et demie le plafond |
| Avertissements (ligne importée) | Versement au-delà du plafond, montant d'achat ou de vente différent du calcul, opération antérieure à l'ouverture du PEA, ligne du PEA saisie à la main remplacée par le calcul du journal |
| Livrets | Contrôle à la date de valeur avec l'historique complet (opérations enregistrées + lignes retenues). Une ligne refusée pouvant en rendre une autre impossible, le refus se fait jour après jour, en recalculant. Une opération déjà enregistrée qui deviendrait impossible bloque tout l'import |
| Intérêts des livrets | Année d'attribution : crédités au 31/12 ou avant le 16/01 → année précédente. Année terminée : montant crédité par la banque **retenu** (table `interets_releves`, une valeur par livret et par année, remplacée par un nouvel import) ; il remplace le calcul pour cette année dans le solde, les années suivantes et les contrôles de plafond et de solde ; comparé au calcul d'€scarcell (« conformes » ou écart affiché, sauf historique commençant par un solde de départ en cours d'année). Année en cours, ou année antérieure au solde de départ : non importés. Retour au calcul possible année par année (page Livrets, détail par année) |
| Doublons | Même compte, date, type, ISIN, quantité et montant qu'une opération enregistrée, comptés un pour un (deux lignes identiques face à une seule opération : un doublon et une ligne valide). Ignorés par défaut, importables sur demande |
| PEA | Quantité et PRU de chaque titre recalculés à partir de tout le journal (`escarcell-core::journal`) : PRU = coût frais compris / quantité, inchangé par une vente, remis à zéro quand la ligne est soldée ; le même jour, achats avant ventes. La ligne obtenue est marquée « importée » : quantité et PRU non modifiables à la main |
| Écriture | Seules les lignes retenues, en une transaction. Copie de sécurité juste avant (`escarcell-avant-import-AAAAMMJJ-HHMMSS.db`, 5 dernières), restaurable dans Paramètres ; pas d'annulation d'un import (retirée : la copie de sécurité suffit). Comptes manquants ouverts à la date de leur première opération. Symbole de cotation des nouveaux titres cherché par ISIN (sinon l'ISIN sert de symbole) |
| Relevé de livret | Export de banque (CSV ou classeur), choisi sur la page Livrets ou reconnu depuis la page PEA (`escarcell-core::releve_livret`) : en-tête cherché dans les 30 premières lignes (une colonne de date et une de montant, ou de débit / crédit ; libellé et solde facultatifs). Date de valeur si présente, sinon date d'opération ; crédit = versement, débit = retrait ; intérêts reconnus au libellé (intérêt, inter. bruts, rémunération, capitalisation) ou à la catégorie (revenus d'épargne), retenus pour les années terminées (voir « Intérêts des livrets ») ; lignes sans date ou sans montant ignorées. Livret reconnu au nom du compte (colonne accountLabel, libellé du compte…), sinon choisi par l'utilisateur ; solde de départ saisi, sinon déduit de la colonne de solde (solde de la ligne la plus récente − somme de toutes les opérations, intérêts compris ; ordre du fichier croissant ou décroissant). Export BoursoBank en classeur : en-tête à deux colonnes « Solde » (la première est le montant de l'opération, la dernière le solde du compte) ; sans en-tête, reconnu à la position des colonnes (12 colonnes : dates d'opération et de valeur ISO, montant en 7e, solde en 11e). Le relevé est converti au format d'import puis suit exactement les mêmes contrôles et la même écriture |
| Correspondances | Associations colonne → champ enregistrées sous un nom, appliquées par intitulé de colonne |
| Rapport | Export CSV de toutes les lignes avec statut, « importée » et messages |

### 7.4 Exports

| Export | Contenu |
| :--- | :--- |
| Tableau de bord, CSV | Comptes, type, valeur, intérêts estimés ou plus-value latente, total |
| Tableau de bord, image | Camembert de répartition, avec titre, date et montants |
| Livrets, CSV | Historique de tous les virements (livret, date de valeur, opération, montant signé) |
| PEA, CSV | Une ligne par titre : identifiants, pays, quantité, PRU, cours, valeur, investi, plus-value, variation sur 1 an, dividende par action, rendement, dividende brut, retenue, dividende net, prochain détachement ; ligne de total |
| Courbe d'un titre, image | Cours, volumes, RSI et MACD tels qu'affichés, avec titre et mention de la source |

Format CSV : séparateur « ; », virgule décimale, UTF-8 avec BOM, pour une ouverture directe dans Excel ou LibreOffice en français. Images PNG en double résolution, aux couleurs du thème. L'emplacement est choisi par l'utilisateur ; seules les extensions `.csv` et `.png` sont acceptées par la commande d'enregistrement.

L'emplacement du fichier de données est affiché (sous Windows : `%APPDATA%\fr.chatcarbo.escarcell\escarcell.db` ; sous Linux : `~/.local/share/fr.chatcarbo.escarcell/escarcell.db`). Avant d'appliquer des migrations à une base existante, copie complète `escarcell-avant-migration-v<version>-AAAAMMJJ-HHMMSS.db` (VACUUM INTO, 5 dernières gardées) ; si la copie échoue, aucune migration n'est appliquée. Changement de nom (0.4) : si cette base n'existe pas, celle d'Escarcelle (`fr.chatcarbo.escarcelle\escarcelle.db`, avec son journal) est copiée au démarrage, sans modifier l'original.

### 7.5 Interface : menu, thèmes, petits écrans, recherche, mode démo (0.6.5)

| Élément | Fonctionnement |
| :--- | :--- |
| Menu latéral | Structure fixe, sans masquage ni réordonnancement. Tableau de bord ; **Patrimoine** : Livrets, PEA, PEA-PME ; **Analyses** : Analyse des actions, Répartition, Dividendes, Évolution du patrimoine ; **Outils** : Fiscalité (onglets Retrait du PEA et PER, 0.8) ; en bas : Paramètres, Sauvegarde, Aide et à propos. Chaque entrée a une icône et un libellé ; l'entrée de la page affichée est mise en évidence. Aucune entrée pour une fonction non livrée |
| Adresses | Chaque page a une adresse stable `#/identifiant` (`tableau`, `livrets`, `pea`, `pea-pme`, `analyse-actions`, `repartition`, `dividendes`, `evolution`, `fiscalite` (`retrait-pea` jusqu'à la 0.7.5, encore reconnue), `parametres`, `sauvegarde`, `aide`). La dernière page ouverte est mémorisée (préférence `interface.page`) et rouverte au démarrage. Précédent et Suivant suivent l'historique |
| Largeur | ≥ 1 024 px : menu toujours visible (240 px). En dessous : menu masqué, ouvert par le bouton ☰ du bandeau, par-dessus le contenu avec un fond assombri ; fermé par un choix, un clic sur le fond, Échap ou un glissement vers la gauche |
| Bandeau | Sur toutes les pages : bouton ☰ (menu masqué), titre de la page |
| Pages par enveloppe | Répartition, Dividendes et l'onglet Retrait du PEA de Fiscalité : choix PEA ou PEA-PME dans l'en-tête, partagé entre ces pages ; les boutons de la page PEA ou PEA-PME y mènent sur la bonne enveloppe. Le tableau de bord garde la courbe d'évolution seule, avec un lien vers sa page |
| Thèmes | **Système** (par défaut, suit `prefers-color-scheme`), **Clair** ou **Sombre**, dans Paramètres ; changement à chaud ; préférence `interface.theme` dans la table `parametres` (aucune migration), recopiée dans le stockage local de la fenêtre pour appliquer le thème avant la lecture de la base. Un seul jeu de variables CSS défini deux fois ; aucune couleur écrite en dur dans les composants ; couleurs des enveloppes transmises par le cœur sous forme de variables (`var(--env-pea)`…) |
| Contraste | Texte d'au moins 4,5:1 sur le fond et les surfaces dans les deux thèmes (WCAG AA). Six couleurs de tracé d'au moins 3:1 sur les deux fonds ; une couleur déjà enregistrée n'est pas modifiée. Logo : liseré clair en thème sombre |
| Petits écrans (lot 2) | Utilisable dès 360 px. Deux points de rupture : < 640 px et ≥ 1 024 px. Grilles de cartes sur 3, 2 puis 1 colonne ; bande des chiffres clés sur une ligne si la place le permet, puis 2 et 1 colonne. Formulaires : un champ par ligne sous 640 px. Zones cliquables d'au moins 44 × 44 px sous 640 px et sur écran tactile. Fiche d'une valeur en plein écran sous 640 px. Ce qui reste trop large défile dans sa carte, jamais la page |
| Tableaux à colonnes prioritaires | Utilitaire commun (`lib/tableauPrioritaire.js`) : chaque colonne a une priorité de 1 à 3 (`data-priorite` sur l'en-tête). Sous 640 px, seules les colonnes de priorité 1 restent visibles ; un appui sur la ligne (ou Entrée) déplie les autres en dessous, avec leur libellé. Au-delà, la première colonne reste visible quand le tableau défile. Appliqué aux lignes du PEA et du PEA-PME, aux comptes du tableau de bord, à l'historique des livrets, à la recherche de valeurs et à la liste de surveillance |
| Graphique agrandi | Bouton « ⤢ Agrandir et tracer » sur la courbe d'une fiche ouverte depuis Analyse des actions ; « ⤢ Agrandir » ailleurs. Le graphique occupe toute la fenêtre, menu masqué ; la barre d'outils de tracé (curseur, ligne horizontale, droite, Fibonacci, rectangle, aimant, affichage des tracés, style du tracé choisi) est à gauche et **n'existe que là**. Période, unité de temps, PRU et tracés conservés. Fermeture : « Réduire » ou Échap ; Échap annule d'abord une pose ou une sélection. Dans la fiche, les tracés restent affichés en lecture seule. Outils activés selon la plateforme (`plateforme.outilsTrace`, lu au démarrage : absents d'Android), jamais selon la largeur |
| Recherche globale (lot 3) | Ctrl + K (⌘ + K sur macOS) ou la loupe du bandeau. Fenêtre centrée, plein écran sous 640 px, curseur dans le champ. **Locale uniquement**, jamais d'appel réseau. Catégories : Mes lignes (nom, mnémonique, symbole, ISIN → fiche), Pages (libellé et synonymes : « impôt » → Fiscalité, « réglages » → Paramètres), Mes livrets (livrets ouverts → page Livrets, livret mis en évidence), Valeurs (référentiel déjà téléchargé, une par ISIN, hors valeurs détenues → fiche dans Analyse des actions), Actions rapides (Actualiser les cours, Faire une sauvegarde, Basculer le thème ; le mode démo s'y ajoutera avec le lot 4). Règles dans `escarcell_core::recherche` (fonction pure) : normalisation de la page Analyse des actions ; ordre code exact (ISIN, mnémonique), début de mot, contenu ; à égalité Mes lignes, Pages, Mes livrets, Valeurs, Actions ; 5 résultats par catégorie, 20 au total ; « Voir tout dans Analyse des actions » quand d'autres valeurs correspondent. Index construit au premier appel et reconstruit quand la base change (compteur `total_changes()` de SQLite) ou après une restauration. Clavier : ↑ ↓, Entrée, Échap |
| Échap | Ferme seulement la fenêtre la plus haute (pile des fenêtres : menu sur petit écran, fiche, graphique agrandi, recherche). Corrige la 0.6, où Échap fermait aussi la fiche sous un autre élément |
| Mode démo (lot 4) | Base séparée `escarcell-demo.db` dans le dossier de données, **recréée à chaque entrée** ; la base réelle est **fermée** pendant la démo (jamais ouverte, donc jamais écrite) et rouverte à la sortie (« Quitter la démo », retour au tableau de bord ; la base de démo est alors supprimée). Entrée : Paramètres, recherche Ctrl + K (« Ouvrir le mode démo »), ou écran de premier lancement quand la base réelle est vide (« Commencer » ou « Découvrir avec des données fictives »). Bandeau permanent « Mode démo — données fictives », de couleur propre dans les deux thèmes. **Aucun accès réseau** (le client HTTP n'est accessible que par `Etat::reseau()`, qui refuse en démo) : actualisation des cours, liste Euronext, fondamentaux automatiques, nouvelles versions désactivés (« Indisponible en mode démo ») ; courbes régénérées à partir de la graine. **Ni sauvegarde ni restauration** (refusées aussi par les commandes), ni copie de sécurité. Données : `escarcell_core::demo::generer_demo(graine)` (fonction pure, date de fin fixe ; l'application passe la date du jour à `generer_demo_au`) : Livret A, LDDS et LEP sur 3 ans (versements le 14, retraits le 16, contrôlés comme une saisie), 8 lignes au PEA et 3 au PEA-PME sous les plafonds, 5 ans de cours journaliers (marche aléatoire déterministe, bornée, jamais négative), dividendes annuels, relevés de fin de mois cohérents avec les cours, 30 valeurs fictives au référentiel, fondamentaux de 2 sociétés, 3 critères d'exemple, 3 valeurs surveillées. Noms « Démo … », mnémoniques `DEMO1`…, ISIN au préfixe réservé `ZZDEMO` avec clé de contrôle valide, **refusés hors de la base de démo** (déclencheurs temporaires de la connexion, sans migration) |
| Préférences | Commandes `preferences_interface` et `definir_preference_interface` ; seules les clés `theme` (systeme, clair, sombre) et `page` (minuscules et tirets, 32 caractères au plus) sont acceptées |

---

### 7.6 Sauvegarde chiffrée automatique (0.7)

| Point | Règle |
| :--- | :--- |
| Moment | **Une seule sauvegarde, à la fermeture** de la fenêtre : elle est masquée tout de suite, la sauvegarde est faite, puis l'application se termine. Attente bornée à **10 s** : un échec ou une lenteur ne bloque jamais la fermeture |
| Dossier | Choisi par l'utilisateur (page Sauvegarde) ; désactivée tant qu'aucun dossier n'est choisi. Le dossier des données d'€scarcell est **déconseillé** (avertissement, choix possible) : il ne protège ni d'une panne du disque ni d'un vol |
| Chiffrement | Celui de la sauvegarde manuelle (§7.2) : même format `.escarcell`, mêmes paramètres ; un point de restauration se restaure aussi comme une sauvegarde manuelle |
| Mot de passe | Saisi deux fois à l'activation (12 caractères au moins), confié au **coffre du système** (crate `keyring` : Gestionnaire d'identification de Windows, Secret Service sous Linux), service `fr.chatcarbo.escarcell`, nom `sauvegarde-automatique`. **Jamais écrit par €scarcell** ; sans coffre, la fonction ne peut pas être activée (aucun repli en clair). Effacé du coffre à la désactivation. Changer de mot de passe ne réchiffre pas les anciennes sauvegardes |
| Fichiers | `escarcell-auto-AAAA-MM-JJ-HHMMSS.escarcell` (heure locale, suffixe `-2`… dans la même seconde). Les **10** plus récents sont gardés (non réglable). **Aucun autre fichier du dossier n'est touché** |
| Pas de sauvegarde | Fonction désactivée ; **mode démo** ; **données inchangées** depuis la dernière sauvegarde automatique (empreinte FNV-1a de toutes les tables, hors préférences d'affichage `interface.*`, `affichage.*` et état de la sauvegarde) |
| Écriture | Copie cohérente de la base dans le dossier de données (jamais en clair dans le dossier de sauvegarde), chiffrement, écriture d'un fichier temporaire, **relecture et déchiffrement de contrôle**, puis renommage. Un fichier temporaire laissé par une écriture interrompue est supprimé à la sauvegarde suivante |
| Échec | Dossier absent (clé USB retirée), coffre vide, disque plein… : enregistré (`sauvegarde.auto.erreur`), affiché **une fois au lancement suivant** dans un bandeau, et sur la page Sauvegarde jusqu'à la réussite suivante. Aucune notification système |
| Activation | Une sauvegarde est faite immédiatement ; si elle échoue, rien n'est activé (mot de passe retiré du coffre) |
| Restauration | Liste des points de restauration du dossier (date, taille) ; mot de passe pris dans le coffre, demandé s'il ne convient pas (sauvegarde antérieure à un changement). Même procédure que §7.2 : copie de sécurité, vérification complète avant remplacement |
| Réglages | Clés `sauvegarde.auto.*` de la table `parametres` (aucune migration). Ils sont **conservés** lors d'une restauration et de « Tout effacer » : ils décrivent la sauvegarde, pas les données |

---

### 7.7 Compatibilité des bases et des sauvegardes (0.7)

Règle 7 de la charte : une base laissée par n'importe quelle version publiée s'ouvre dans la version courante, sans perte. Vérifié par des tests (`app/src-tauri/src/compatibilite.rs`), lancés par la CI à chaque envoi :

| Test | Contrôle |
| :--- | :--- |
| Ouverture | Pour chaque version publiée (0.3 : schéma 7 ; 0.4 : 13 ; 0.5 : 14 ; 0.6, 0.6.5 et 0.7 : 19) et la version en cours (0.7.5 : 21), une base est construite jusqu'à ce schéma avec les colonnes de l'époque, remplie (livrets, opérations, intérêts relevés, lignes du PEA, cours, dividendes, réglages, valorisations, référentiel, surveillance, critère selon la version), puis ouverte. Les résultats (soldes et intérêts des livrets, valeur, investi et dividendes du PEA, évolution du patrimoine, réglages, contenus) doivent être **identiques** à ceux d'une base neuve contenant les mêmes données, et égaux aux valeurs attendues |
| Restauration | Une sauvegarde de chaque version publiée se restaure dans une base existante : schéma mis à jour, données remplacées, mêmes résultats. Le déchiffrement des anciennes sauvegardes chiffrées (`.escarcelle`, `.escarcell`, même format) est couvert par le vecteur de référence de `chiffrement` |
| Version future | Une sauvegarde d'une version plus récente est refusée avec un message ; un fichier qui n'est pas une base est refusé |
| Table des versions | La dernière version listée doit laisser le schéma courant : ajouter une migration impose d'ajouter sa version au test |

**Commandes (0.7.5)** : les pages qui assemblent plusieurs calculs (tableau de bord, Positions, Répartition, pages des plans, repères) sont testées par leurs commandes elles-mêmes, avec l'état complet de l'application, sur une base vide et en mode démo (`verrous.rs`). En test, un second verrou de la base dans la même commande échoue au lieu de bloquer l'application.

L'interface est vérifiée par `npm run check` (svelte-check, échec au moindre avertissement) dans la CI.

### 7.8 Version Linux (0.7)

| Paquet | Pour | Remarque |
| :--- | :--- | :--- |
| `Escarcell_x.y.z_amd64.deb` | PC sous Debian, Ubuntu, Linux Mint | Dépendances déclarées : WebKitGTK 4.1, GTK 3 (ajoutées par Tauri), `libdbus-1-3` (coffre) |
| `Escarcell_x.y.z_amd64.AppImage` | PC sous toute distribution | Un seul fichier, sans installation |
| `Escarcell_x.y.z_arm64.deb` | Raspberry Pi 3 B+, 4 et 5 (Raspberry Pi OS 64 bits), Ubuntu ARM ; vérifié sur un Pi 3 B+ (démarrage lent, utilisation fluide) | Mêmes dépendances |
| `Escarcell_x.y.z_aarch64.AppImage` | Machines ARM 64 bits | — |

| Point | Règle |
| :--- | :--- |
| Construction | Par GitHub Actions, sur des machines natives `ubuntu-22.04` (x86_64) et `ubuntu-22.04-arm` (arm64), sans émulation. Ubuntu 22.04 est la base la plus ancienne supportée (glibc 2.35) |
| Publication | `release-linux.yml`, déclenché par l'étiquette `v*` : vérifie que l'étiquette égale la version de `tauri.conf.json`, construit, attend le brouillon de release (30 min au plus), y ajoute les 4 fichiers, puis recalcule `SHA256SUMS.txt` sur **tous** les fichiers de la release (Windows et Linux). Ne publie jamais. Relançable à la main pour une étiquette donnée |
| Essai avant release | Sur chaque envoi sur `main`, la CI construit les mêmes paquets, téléchargeables 7 jours (artefacts) |
| Données | `~/.local/share/fr.chatcarbo.escarcell/` (dossier de données de Tauri), même structure que sous Windows. Reprise d'Escarcelle sans objet (jamais publiée sous Linux) |
| Coffre | Secret Service (GNOME Keyring, KWallet) par D-Bus. Absent ou verrouillé : la sauvegarde automatique ne peut pas être activée, le message d'erreur l'explique ; rien d'autre n'est touché |
| Liens | Module opener (`xdg-open`) |
| Interface | Identique : thèmes (le thème « Système » suit le réglage clair ou sombre du bureau), menu, Ctrl + K, mode démo, outils de tracé |
| Hors périmètre | Flatpak, Snap, Raspberry Pi OS 32 bits, signature des paquets, dépôt APT |

### 7.9 Règles vérifiées et sources officielles

Chaque règle fiscale ou réglementaire appliquée par €scarcell est reliée à sa source officielle et aux tests qui la vérifient (cœur `escarcell-core`, sauf mention). Une règle sans test n'est pas considérée comme vérifiée.

| Règle | Source officielle | Tests |
| :--- | :--- | :--- |
| Livrets : dates de valeur par quinzaine (versement compté à partir du 1er ou du 16 qui suit, retrait compté depuis le 1er ou le 16 qui précède) | service-public.gouv.fr, fiche F2365 | `tests/reference.rs` : `f2365_*` ; `livret::tests` : `quinzaines`, `effets` ; `tests/proprietes.rs` (oracle indépendant, scénarios aléatoires) |
| Livrets : intérêts ajoutés au capital au 31 décembre, rémunérés à partir de l'année suivante | F2365 | `f2365_interets_ajoutes_au_capital_au_31_decembre`, `interets_capitalises_comptes_a_partir_de_l_annee_suivante`, `capitalisation_sur_trois_ans` |
| Livrets : taux du Livret A, du LDDS et du LEP depuis le 01/02/2020, et leurs changements | service-public.gouv.fr (F2365, A15818, A18000, A18045, A18261), Banque de France (rapports sur l'épargne réglementée 2022 à 2025), barèmes IPP | `params::tests` : `taux_connus_depuis_le_debut_pour_les_trois_livrets`, `resolution_par_date` ; `chaque_changement_officiel_de_taux` ; `livrets_simulables_pour_toute_date_depuis_le_debut_des_taux` |
| Livrets : plafond jugé à la date du versement, intérêts capitalisés au-delà du plafond | F2365 | `livret::tests` : `plafond`, `plafond_juge_a_la_date_du_versement` ; `capitalisation_et_interets_au_dela_du_plafond` |
| PEA et PEA-PME : plafonds de versements (PEA 150 000 € ; PEA + PEA-PME 225 000 €, loi PACTE), sur les versements bruts | service-public.gouv.fr F2385, Code monétaire et financier | `plafonds_pea::tests` : `plafonds_officiels`, `plafond_atteint_exactement_puis_depasse_d_un_centime`, `pea_pme_plein_ne_laisse_rien_au_pea`, `assiette_versements_bruts` |
| PEA : dividendes étrangers, retenue à la source perdue, crédits d'impôt non restitués ; aucun impôt français sur les dividendes dans le plan | BOFiP BOI-RPPM-RCM-40-50-30 | `tests/fiscalite.rs` : `pea_aucun_impot_francais_et_retenue_non_restituable`, `dividende_francais_entierement_encaisse` ; `dividendes::tests` : `pea_retenue_perdue` |
| Retrait du PEA : part de gain, clôture avant 5 ans (prélèvement forfaitaire unique de 12,8 % + prélèvements sociaux), exonération d'impôt après 5 ans ; prélèvements sociaux de 17,2 % jusqu'au 31/12/2025, 18,6 % depuis le 01/01/2026 | impots.gouv.fr, service-public.gouv.fr F2385 et F34913, BOFiP BOI-RPPM-RCM-40-50, loi de financement de la Sécurité sociale pour 2026 | `retrait_pea::tests` : `apres_cinq_ans_retrait_partiel`, `avant_cinq_ans_cloture`, `plan_en_perte_et_retrait_total`, `taux_selon_la_date`, `arrondis_au_centime`, `proprietes` |
| Identifiants : clé de contrôle des ISIN | Norme ISO 6166 | `identifiants::tests` ; `tests/robustesse.rs` : `identifiants_mal_formes` |
| Inflation : indice des prix à la consommation, ensemble des ménages, France (série 001759970) | Insee, service des séries chronologiques (SDMX) | `reperes::tests` : `lecture_de_la_reponse_de_l_insee`, `euros_constants_et_inflation` |
| Impôt sur le revenu 2026 (revenus 2025) : barème, plafonnement du quotient familial, décote, seuil de recouvrement de 61 € | service-public.gouv.fr F1419 (vérifiée le 12/11/2026) et A14660 (neuf exemples chiffrés), economie.gouv.fr et BOFiP BOI-IR-LIQ-20-20-30 (décote), loi n° 2026-103 de finances pour 2026, art. 4 | `impot::tests` : `exemples_de_service_public` (les neuf exemples au centime), `decote_et_recouvrement`, `bornes_et_controles` |
| PER : plafond de déduction des versements de 2026 (10 % des revenus professionnels 2025, de 4 710 € à 37 680 €), fin de la déduction à 70 ans, sortie en capital (barème ; gains à 31,4 %) | service-public.gouv.fr F34982 (vérifiée le 12/10/2026) | `per::tests` : `versement_dans_la_tranche_a_30`, `plafond_age_et_changement_de_tranche` (effet de la décote), `proprietes`, `plafond_indicatif` ; app : `fiscalite::tests` |
| Frais de courtage sur PEA et PEA-PME plafonnés à 0,50 % du montant d'un ordre passé en ligne | Loi PACTE (plafond légal rappelé par les grilles des courtiers, par exemple Fortuneo) | `courtage::tests` : `bourse_direct_aux_bornes`, `boursobank_saxo_trade_republic`, `fortuneo_progress_et_trader_pro` ; app : `courtage::tests::reprise_des_anciens_reglages`, `compatibilite` (frais repris) |
| Grilles des courtiers (Euronext, ordres en ligne), aux bornes des tranches | Sites des courtiers (Fortuneo, Bourse Direct, Saxo), Avenue des Investisseurs (BoursoBank, Trade Republic, repère banque), consultés le 06/12/2026 | `courtage::tests` : `fortuneo_starter`, `bourse_direct_aux_bornes`, `ordre_gratuit_le_plus_cher_eligible` ; `repartition::tests::formule_de_courtier` |

**Limites connues, signalées dans l'application :** les plans de PEA ouverts avant 2018 (taux historiques des prélèvements sociaux par période) ne sont pas calculés exactement ; l'option pour le barème progressif de l'impôt est signalée, pas calculée.

**Règles propres à €scarcell (« exact ou rien »), testées :** variation du jour sur une même réponse de la source (§3.3) ; compatibilité de chaque base et de chaque sauvegarde publiée (§7.7) ; parts de la répartition au centime, concentration tronquée au millionième (§5.9) ; commandes testées avec l'état complet, un double verrou de la base échouant en test (§7.7).

**Vérifications faites à la main** (recette avant chaque publication, journal des anomalies) : [RECETTE.md](RECETTE.md).

---

## 8. Données et architecture

### 8.1 Unités

| Grandeur | Unité interne |
| :--- | :--- |
| Montants | centimes (`i64`) |
| Taux | millionièmes (1,70 % = 17 000) |
| Cours, PRU, quantités, dividendes par action | millionièmes |
| Indicateurs techniques | nombres à virgule (`f64`) : ce sont des statistiques, pas des montants |

Les conversions depuis la saisie (« 1 234,56 ») se font une seule fois, à l'entrée.

**Décision du 01/12/2026 (0.6)** : les cours, y compris ceux de l'historique Euronext et les prix des tracés, restent en millionièmes entiers (`i64`), exacts jusqu'à 6 décimales (les petites valeurs cotent au 1/10 000 €). La bibliothèque `rust_decimal` prévue par la spécification de la 0.6 n'est pas utilisée : le cœur reste sans dépendance.

### 8.2 Paramètres réglementaires embarqués

| Paramètre | Valeurs (date d'effet) |
| :--- | :--- |
| Livret A et LDDS | 0,50 % (01/02/2020) · 1,00 % (01/02/2022) · 2,00 % (01/08/2022) · 3,00 % (01/02/2023) · 2,40 % (01/02/2025) · 1,70 % (01/08/2025) · 1,50 % (01/02/2026) · 1,70 % (01/08/2026) |
| LEP | 1,00 % (01/02/2020) · 2,20 % (01/02/2022) · 4,60 % (01/08/2022) · 6,10 % (01/02/2023) · 6,00 % (01/08/2023) · 5,00 % (01/02/2024) · 4,00 % (01/08/2024) · 3,50 % (01/02/2025) · 2,70 % (01/08/2025) · 2,50 % (01/02/2026) |
| Plafonds | 22 950 € · 12 000 € · 10 000 € |
| Retenues à la source | Tableau du §5.6 |

À mettre à jour à chaque révision des taux (1er février, 1er août) dans `crates/escarcell-core/src/params.rs` ; les retenues à la source sont dans `dividendes.rs`. La mise à jour par fichier signé est prévue (§9).

### 8.3 Stockage

Un seul fichier SQLite, schéma versionné et migré automatiquement à l'ouverture (et après une restauration). Migrations de la 0.4 : 8 (imports, journal des lignes), 9 (genre d'import), 10 (fin de l'annulation des imports), 11 (dividendes ignorés, symbole des opérations), 12 (profils des titres), 13 (intérêts relevés). Migration de la 0.5 : 14 (relevés de valeur). Migrations de la 0.6 : 15 (référentiel des valeurs Euronext), 16 (données fondamentales, profils des sociétés, notes), 17 (critères personnels, liste de surveillance), 18 (plan de versements, en pause), 19 (tracés sur les graphiques). Migrations de la 0.7.5 : 20 (clôture de la séance précédente, variation du jour), 21 (indice des prix et repères). Chaque migration d'une base existante est précédée d'une copie complète (§7.4). La migration 7 (version 0.3) efface les cours d'il y a un an déjà enregistrés, pour qu'ils soient recalculés sur l'historique journalier. La migration 6 (version 0.3) supprime les lignes du compte-titres et du PEA-PME, la table `pea_pme`, les taux de change, les retenues des pays hors PEA, ainsi que les dividendes, informations et événements des titres qui ne sont plus détenus.

| Table | Contenu |
| :--- | :--- |
| `comptes` | Livrets détenus (type, date d'ouverture) |
| `operations` | Virements des livrets et opérations du PEA (date, type, montant en centimes, ISIN, quantité, cours, frais, symbole, import d'origine) |
| `positions` | Lignes du PEA (ISIN, symbole de cotation, nom, quantité, PRU, pays, `journal` : ligne calculée à partir des opérations importées) ; les colonnes `enveloppe` (« PEA ») et `devise` (« EUR ») restent pour la compatibilité des sauvegardes |
| `cours` | Dernier cours par titre et par jour (cours, heure, source) |
| `dividendes` | Détachements par titre (date, montant par action) |
| `infos_titres` | Cours d'il y a un an et date de la dernière récupération des dividendes |
| `evenements` | Assemblées générales et autres événements saisis (titre, date, note) |
| `parametres` | Réglages : retenues par pays (`retenue.XX`), vérification des versions (`maj.auto`), synthèse (`precaution.*`, `pea.*`, `diversification.*`), masquage des montants, répartition (`repartition.*`), ventilation des ETF (`ventilation.<axe>.<symbole>`), correspondances d'import |
| `imports` | Imports d'opérations (fichier, date, nombre de lignes, genre) ; `operations.import_id` y renvoie |
| `dividendes_ignores` | Détachements que l'utilisateur ne veut pas enregistrer (symbole, date) |
| `profils_titres` | Type (ETF ou Action) et secteur d'après la source de cours ; corrections de l'utilisateur, jamais écrasées |
| `interets_releves` | Intérêts d'un livret crédités par la banque, par année (§4.5) |
| `valorisations` | Relevés de valeur du PEA et du PEA-PME (date, enveloppe, valeur, origine `auto` ou `saisie`) pour l'évolution du patrimoine (§3.2) |

### 8.4 Organisation du code

```
crates/escarcell-core   Calculs, sans dépendance ni accès réseau :
                        date, money, price, rate, params, livret, conseil_livret, analyse, chandeliers,
                        dividendes, identifiants, import_csv, import_positions, releve_livret, journal,
                        calendrier, synthese, repartition, retrait_pea
app/src-tauri           Application Tauri v2 : stockage SQLite (store), cours et dividendes Yahoo (cours),
                        PEA (portefeuille), livrets, imports (import, import_pea), calendrier, synthese,
                        repartition, retrait_pea, alertes et versions, réglages et sauvegardes (reglages,
                        chiffrement)
app/src                 Interface Svelte 5 : pages Tableau, Livrets, Portefeuille (PEA), Parametres ;
                        composants MonEpargne, ImportPortefeuille, ImportOperations, CalendrierDividendes,
                        Repartition, RetraitPea, Graphique, Donut, QuinzaineSchema
docs/                   Spécification, guide d'utilisation, compilation, vérification, notes de version
.github/                Intégration continue, modèle d'issue
```

Commandes de l'interface (0.4.0) : `tableau_de_bord`, `livrets`, `ouvrir_livret`, `supprimer_interets_releve`, `conseil_livret`, `repartir_livrets`, `ajouter_operation`, `supprimer_operation`, `positions`, `chercher_titres`, `ajouter_position`, `modifier_position`, `supprimer_position`, `actualiser_cours`, `saisir_cours`, `analyse_titre`, `retenues`, `definir_retenue`, `evenements`, `ajouter_evenement`, `supprimer_evenement`, `verifier_mise_a_jour`, `verification_auto`, `emplacement_donnees`, `sauvegarder`, `sauvegarder_chiffre`, `lire_sauvegarde`, `restaurer`, `tout_effacer`, `enregistrer_export`, `analyser_fichier`, `importer_positions`, `champs_import`, `analyser_import`, `importer`, `correspondances`, `enregistrer_correspondance`, `supprimer_correspondance`, `enregistrer_modele`, `calendrier_dividendes`, `enregistrer_dividende`, `ignorer_dividende`, `supprimer_dividende`, `synthese_epargne`, `reglages_synthese`, `definir_reglages_synthese`, `masquer_montants`, `definir_masquage`, `corriger_titre`, `repartition_pea`, `definir_reglages_repartition`, `definir_ventilation`, `proposer_reequilibrage`, `donnees_retrait_pea`, `simuler_retrait_pea`.

### 8.5 Qualité et stabilité

- `cargo test` à la racine : **169 tests** du cœur de calcul, sans réseau (livrets, quinzaines, intérêts relevés, conseils, analyse technique, chandeliers et figures, dividendes, ISIN, lecture des imports et des relevés de livret, journal des PRU, calendrier, synthèse, répartition, retrait du PEA). `tests/import.rs` : aller-retour sur 500 fichiers générés et oracle du journal en fractions exactes. Deux fichiers reprennent des sources officielles citées en tête : `tests/reference.rs` (fiche F2365 de service-public.fr) et `tests/fiscalite.rs` (BOFiP sur le PEA).
- `tests/proprietes.rs` : **600 scénarios de livret générés automatiquement** (graine fixe, donc reproductibles : dates sur les jours charnières 1, 2, 14, 15, 16, 17, fin de mois, 31 décembre ; montants de 1 centime à 30 000 € ; versements, retraits, soldes de départ multiples ; taux officiels ou inventés, changeant même en milieu de quinzaine). Pour chacun :
  - le moteur doit donner exactement le même résultat qu'un **oracle indépendant** (soldes recalculés de zéro à chaque quinzaine au lieu d'être cumulés) ;
  - propriétés : ordre de saisie sans effet, déplacement dans la même quinzaine sans effet, découpage d'un versement sans effet, intérêts jamais négatifs, verser plus ou à un meilleur taux ne rapporte jamais moins, passage d'année (solde au 31/12 = solde précédent + intérêts + mouvements de l'année), contrôle du plafond stable ;
  - chaque **changement officiel de taux** depuis 2020 (Livret A, LDDS, LEP) : la quinzaine qui commence le jour du changement est payée au nouveau taux, la précédente à l'ancien ; capitalisation sur trois ans.
  - La suite a été vérifiée par **mutation** : six erreurs volontaires dans le moteur (versement compté dès sa quinzaine, taux pris en fin de quinzaine, solde de départ décalé, mauvais solde de départ retenu, arrondi par troncature, solde négatif rémunéré) sont toutes détectées.
- `tests/robustesse.rs` : entrées vides, courtes, constantes ou mal formées (analyse technique, chandeliers, dividendes, ISIN, dates) et simulation des livrets pour toute date depuis le début de l'historique des taux ; aucune fonction ne doit planter, et les indicateurs gardent la longueur de l'historique.
- `cargo test` dans `app/src-tauri` : **55 tests** — évolution du patrimoine, PEA-PME (lignes et dividendes séparés, plafonds), import (complet, doublons, relevé de livret, modèle identique à la saisie manuelle, performance), répartition et rééquilibrage, retrait du PEA, synthèse, calendrier des dividendes, reprise de l'ancienne base, historique normalisé des livrets, sauvegarde chiffrée (aller-retour, altération d'un octet, mauvais mot de passe, en-tête démesuré, vecteur de référence indépendant), intérêts année par année, solde de départ, contrôle du plafond et du solde à la date de valeur, base SQLite (lignes, dividendes, événements), migration d'une base 0.2 avec CTO et PEA-PME, sauvegarde et restauration, ISIN, symboles, places et pays, dates, numéros de version.
- Intégration continue (GitHub Actions) à chaque envoi : `cargo fmt --check`, `cargo clippy -D warnings`, tests du cœur sous Linux et avec Rust 1.75 (version minimale), build de l'interface, svelte-check et tests de l'application sous Windows et sous Linux (Ubuntu 22.04) ; sur `main`, construction des paquets Linux pour x86_64 et arm64 (§7.8).
- Règles de robustesse de l'application :
  - aucune commande ne garde le verrou de la base pendant une requête réseau (vérifié par le compilateur : les commandes asynchrones doivent être `Send`) ;
  - si une commande plante en tenant le verrou, il est récupéré au lieu de bloquer toutes les commandes suivantes ;
  - toute saisie est revérifiée côté Rust (montants, quantités, dates, pays, symboles), même quand l'interface l'a déjà contrôlée ;
  - limites métier contre les débordements d'entiers : 10 000 000 € par opération de livret, 10 millions de titres et 1 000 000 € par titre dans le PEA ; l'arrondi est borné au lieu de déborder ;
  - arrondi des intérêts au centime le plus proche, une fois par an (testé : demi-centime, arrondi annuel contre arrondi par quinzaine, changement de taux au début d'une quinzaine) ;
  - chaque appel de l'interface affiche son erreur au lieu de l'ignorer ; les réponses d'une recherche, d'un conseil ou d'une courbe dépassées par une demande plus récente sont ignorées ;
  - les listes affichées ont des clés uniques (une clé en double fait planter un composant Svelte).
- Règle : pas de code mort. Une fonction qui n'est pas dans le menu n'a pas de code dans le dépôt.
- Règles vérifiées et sources officielles : §7.9. Recette avant publication et journal des anomalies : `docs/RECETTE.md`.

---

## 9. Feuille de route

| Version | Contenu | État du code |
| :--- | :--- | :--- |
| **V1** (0.2.0) | Tableau de bord, Livrets, PEA et CTO (lignes, cours y compris en devises, dividendes, AG, analyse technique), exports CSV et PNG, Paramètres | Publiée |
| **0.3 — stabilisation** | CTO et PEA-PME supprimés ; historique des taux des livrets depuis 2020 ; contrôles de saisie côté Rust ; code mort supprimé ; vérification des versions désactivée par défaut ; intégration continue ; fiscalité testée contre des sources officielles | Terminée |
| **0.4.0** | Nouveau nom **€scarcell** (anciennement Escarcelle) et nouvelle icône ; sauvegarde chiffrée (§7.2) ; copie de sécurité avant chaque import, restauration et migration ; import des exports de portefeuille (Moning, BoursoBank, Fortuneo), des historiques d'opérations et des relevés de livret (§7.3) ; intérêts des livrets cumulés, maximum de l'année et intérêts relevés (§4.5) ; synthèse « Mon épargne » (§3.1) ; calendrier des dividendes (§5.8) ; répartition et rééquilibrage (§5.9) ; simulation d'un retrait du PEA (§5.10) | Publiée |
| ~~0.4 : calcul de performance (TRI, TWR)~~ | **Supprimé** (26/11/2026) : il demande l'historique daté des versements et des achats, que les exports de portefeuille ne donnent pas. À reprendre avec l'import d'historique des courtiers | Supprimé |
| ~~0.4 : évolution du patrimoine et frais~~ | **Reporté** (27/11/2026) : sans historique d'achats, seule la courbe des livrets aurait été possible. Fait en 0.5 avec les relevés de valeur du PEA (§3.2). **Analyse technique gelée** : aucun nouvel indicateur | Reporté |
| **0.5.0** | PEA-PME (plafond partagé de 225 000 €, jauge, page dédiée, import ; §5.11) ; évolution du patrimoine (§3.2) | Publiée |
| **0.6.0** | Référentiel Euronext, fiche d'une valeur et fondamentaux, critères personnels et liste de surveillance, simulation d'achat, outils de tracé (§5.12 à §5.15, §5.7 bis) ; plan de versements en pause | Publiée |
| **0.6.5** | Fondations de l'interface : menu latéral regroupé, thèmes jour et nuit, mise en page adaptée aux petits écrans, graphique agrandi pour tracer, recherche Ctrl + K, mode démo (§7.5) | Publiée |
| 0.7 | Version Linux (AppImage et .deb, PC et Raspberry Pi, §7.8), sauvegarde chiffrée automatique avec 10 points de restauration (§7.6), tests de compatibilité des bases (§7.7) | Publiée |
| 0.7.5 | Tableau de bord unifié et variation du jour (§3, §3.3) ; page Positions (§5.16) ; répartition de tous les plans par pays, secteur et entreprise, concentration (§5.9) ; euros constants et repères de marché (§3.2, §3.4) | Publiée |
| 0.8 | Lot 1 : formules de frais des courtiers, utilisées par le rééquilibrage (§5.9.1). Lot 2 : plan de versements refait, « Mon versement » (§5.15). Lot 3 : saisie guidée de l'exposition des ETF MSCI World (§5.9). Lot 4 : page Fiscalité, simulation d'un versement sur un PER (§5.17). Google Finance retiré (pas d'accès officiel) | Publiée le 07/12/2026 |
| 0.8.5 | Android en alpha : application autonome (consultation et saisie). Pas de synchronisation entre appareils ni de sauvegarde automatique : sauvegarde chiffrée à la demande, vers le stockage de l'appareil ou Google Drive (sélecteur de fichiers d'Android), restaurée sur l'autre appareil (décisions du 06/12/2026). Lot 1 : bibliothèque commune (`escarcell_lib::run`, point d'entrée mobile), coffre absent sur Android, APK de test construite par la CI (`ci.yml`, tâche « Android ») | Lot 1 fait |
| 0.9 | Historique des transactions, bilan annuel, frais, projection des dividendes | — |
| **1.0** | Android stable | — |
| V2 | Fichier JSON signé des paramètres réglementaires, assurance-vie, graphiques complets | — |

---

## 10. Sources

- Taux de l'épargne réglementée au 01/08/2026 : https://www.service-public.gouv.fr/particuliers/actualites/A15818
- Plafonds de versement, règles des quinzaines : https://www.service-public.gouv.fr/particuliers/vosdroits/F2365
- Éligibilité au PEA (titres de sociétés de l'UE et de l'EEE) : https://www.service-public.gouv.fr/particuliers/vosdroits/F2385
- Retenues à la source des pays éligibles au PEA au 01/01/2025 (valeurs par défaut, indicatives) : https://www.professioncgp.com/article/juridique-et-fiscal/impot-sur-le-revenu/declaration-de-revenus-quelle-est-la-fiscalite-du-pea.html
- PEA et crédits d'impôt conventionnels : BOI-RPPM-RCM-40-50-30, https://bofip.impots.gouv.fr/bofip/1560-PGP.html
- Historique des taux du Livret A : barèmes IPP, https://www.ipp.eu/baremes-ipp/taxation-du-capital/taxation_capital.epargne.livret_a/table
- Historique des taux du LEP : Banque de France, rapports annuels sur l'épargne réglementée (https://www.banque-france.fr) ; vie-publique.fr, rapport 2022 sur l'épargne réglementée
- Retenue à la source en Grèce (5 % depuis le 01/01/2020) : Clearstream, fiche marché Grèce
- Avis de réunion des assemblées générales (BALO) : https://www.journal-officiel.gouv.fr
- Fiscalité des retraits du PEA : https://www.impots.gouv.fr (« J'ai un PEA, les retraits sont-ils imposables ? ») ; https://www.service-public.gouv.fr/particuliers/vosdroits/F2385 ; BOFiP BOI-RPPM-RCM-40-50
- Prélèvements sociaux à 18,6 % sur les revenus du capital depuis le 01/01/2026 : loi de financement de la sécurité sociale pour 2026
