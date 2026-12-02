# Spécifications techniques — €scarcell (v0.5, v0.6 et V2)

> **Note (02/12/2026) :** les choix faits pendant le développement de la 0.6 sont consignés dans `decisions-0.6.md`, qui fait foi en cas de désaccord (notamment : prix en millionièmes entiers et non `Decimal`, historique Euronext abandonné, noms de tables en français). La feuille de route à jour est dans `feuille-de-route.md`.

Ce document décrit l'architecture métier, le modèle de données SQLite et les règles de calcul dans `escarcell-core` pour :

1. **v0.5 — PEA-PME et évolution du patrimoine** : réintroduction de l'enveloppe, avec un plafond partagé avec le PEA ; courbe de l'évolution du patrimoine.
2. **v0.6 — Recherche d'actions et graphiques**, livrée **dans l'ordre suivant** (le lot 2 passe en dernier : aucun autre lot n'en dépend, il peut donc être décalé sans rien bloquer) :
   * lot 1 : référentiel des valeurs Euronext ;
   * lot 3 : fiche action et données fondamentales ;
   * lot 4 : critères personnels, liste de surveillance, simulation et plan de versements (DCA) ;
   * lot 2 : graphiques en version légère (outils de tracé essentiels, aimantation OHLC, sauvegarde des tracés, PRU superposé).
3. **V2 (après la 1.0) — Assurance-vie, graphiques complets et paramètres en JSON** : présentés en annexe, à titre de cadrage.

---

## 1. Principes directeurs (invariants d'architecture)

* **Local-first et confidentialité :** toutes les données (enveloppes, opérations, tracés graphiques) restent dans la base SQLite locale. Pas de compte cloud, pas d'agrégation bancaire.
* **Précision arithmétique :**
  * **Montants monétaires** (versements, plafonds, frais, soldes) : centimes entiers `i64`. Jamais de `f64` pour l'argent.
  * **Prix unitaires et quantités** (cours, VL, prix d'ancrage des tracés, fractions de parts) : `Decimal` exact (crate `rust_decimal`), stocké en `TEXT` dans SQLite. Les VL ont souvent 4 décimales et les petites valeurs d'Euronext Growth cotent au 1/10 000 € : un prix en centimes perdrait de l'information.
  * Les arrondis sont toujours explicites (arrondi bancaire au centime), appliqués uniquement au moment de convertir un résultat en montant.
* **Séparation cœur / interface :** toute la logique fiscale, comptable et géométrique (plafonds, aimantation, Fibonacci, interpolation des droites) se trouve dans `escarcell-core` (Rust pur, couvert par des tests unitaires). L'interface Svelte se limite au rendu et aux interactions.
* **Compatibilité du schéma :** depuis la 0.4, toute évolution passe par une migration numérotée (version de schéma), sans casser les bases existantes.
* **Paramètres réglementaires centralisés :** jusqu'à la 1.0, toutes les valeurs qui changent souvent sont des constantes regroupées dans un seul module, `escarcell-core/src/params.rs`. Cela concerne les taux et plafonds des livrets, les plafonds PEA et PEA-PME, les taux d'imposition et de prélèvements sociaux, les abattements et le barème de l'impôt.
  * Chaque valeur est datée (`valid_from`), et on conserve tout l'historique.
  * Aucune de ces valeurs n'est codée en dur ailleurs dans le code.
  * Après la 1.0, ce module devient un fichier JSON (annexe A.3).
* **Sources de données externes :**
  * chaque donnée récupérée garde sa source et sa date, et l'interface les affiche ;
  * l'application s'identifie honnêtement auprès des serveurs et ne contourne jamais une protection ;
  * aucune donnée de marché n'est redistribuée dans le dépôt.
* **Sécurité des données :** chaque migration de schéma et chaque import de fichier sont précédés d'une sauvegarde automatique. En cas d'échec de la sauvegarde, l'opération est bloquée.

---

## 2. v0.5 : PEA-PME (lot 1, fait le 30/11/2026)

### 2.1 Réintroduction dans le code
Le PEA-PME a été entièrement supprimé du code en 0.3. Il revient sans réutiliser l'ancien code :
* type d'enveloppe `PEA_PME` (colonne `positions.enveloppe` et type de compte, déjà présents dans le schéma : aucune migration n'a été nécessaire) ;
* aucun changement de structure pour les tables du PEA (lignes, opérations, dividendes) : elles sont partagées, et chaque ligne est rattachée à son enveloppe.

### 2.2 Plafond de versements partagé
* **PEA :** plafond de 150 000 € (`15_000_000` centimes).
* **PEA-PME :** plafond de 225 000 € (`22_500_000` centimes), **en cumul avec le PEA** du même titulaire :

  $$\text{Versements}_{\text{PEA}} + \text{Versements}_{\text{PEA-PME}} \le 225\,000\text{ €}$$

* **Assiette du plafond : versements bruts cumulés.** On additionne tous les versements depuis l'ouverture, frais de versement compris. On ne déduit ni les retraits, ni les plus-values, ni les moins-values, ni les dividendes réinvestis.
  * **Un retrait ne libère aucune capacité de versement.** Exemple : 100 000 € versés puis 30 000 € retirés laissent l'assiette à 100 000 €, et non à 70 000 €.
  * La même règle s'applique au PEA et au PEA-PME.
  * Les versements saisis (`pea.versements_cents`, `pea_pme.versements_cents`) désignent donc la **somme des versements bruts**, jamais un solde.
* `escarcell-core::plafonds_pea` expose des fonctions pures :

```rust
pub struct EtatPlafonds {
    pub verse_pea: Money,
    pub verse_pme: Money,
    pub reste_pea: Money,    // min(150 000 € − PEA, 225 000 € − total)
    pub reste_pme: Money,    // 225 000 € − total
    pub reste_cumul: Money,
    pub depasse: bool,
}

pub fn etat_plafonds(verse_pea: Money, verse_pme: Money, plafond_pea: Money, plafond_cumul: Money) -> EtatPlafonds;
pub fn verifier_versement(plan: Plan, montant: Money, etat: &EtatPlafonds) -> Result<(), Money>;
```

* Les plafonds sont lus dans `params.rs` (valeurs datées), jamais codés en dur dans la logique, et sont testés contre les sources officielles.
* Une saisie de versements qui ferait dépasser un plafond est **refusée**, avec un message explicite.

### 2.3 Univers de titres et valorisation
* Le moteur PEA existant est réutilisé tel quel : PRU, dividendes, retenues à la source, retrait avec calcul de l'impôt, cours, graphique.
* Le périmètre se limite aux titres **cotés** (Euronext Growth / Access, small et mid caps européennes) via ISIN ou ticker.
* **Hors périmètre :** les titres non cotés et la règle d'exonération plafonnée à 10 %.

### 2.4 Interface
* Page **PEA-PME** dans le menu, identique à la page PEA.
* « Mon épargne » affiche le cumul PEA + PEA-PME par rapport à 225 000 €, ainsi que la capacité restante sur chaque enveloppe.
* L'import (Moning, Fortuneo, BoursoBank) se fait depuis la page de l'enveloppe cible ; un export marqué PEA-PME est refusé sur la page PEA.

### 2.5 Tests unitaires
* Plafonds atteints exactement, dépassés d'un centime, puis versement refusé.
* PEA plein (150 000 €) : il reste 75 000 € sur le PEA-PME.
* PEA-PME à 225 000 € : il ne reste plus rien sur le PEA.
* Retrait sans effet sur le plafond : 100 000 € versés puis 30 000 € retirés, la capacité restante est toujours calculée sur 100 000 €.
* Plus-values et moins-values sans effet : seule l'assiette des versements bruts compte.

---

## 3. v0.5 : Évolution du patrimoine (lot 3, fait le 01/12/2026)

Courbe sur le tableau de bord, une valeur par **fin de mois** (le dernier point est le jour même), sur 1, 3 ou 5 ans ou depuis le début (`escarcell-core::patrimoine`).

* **Livrets :** soldes reconstitués à partir des opérations, avec les règles de la page Livrets (intérêts relevés compris) ; au 31 décembre, les intérêts de l'année sont comptés.
* **PEA et PEA-PME :** il n'existe pas d'historique des achats. La valeur vient de **relevés de valeur** (table `valorisations`, migration 14) :
  * `auto` : enregistré à chaque actualisation des cours, seulement si chaque ligne a un cours ;
  * `saisie` : valeur passée saisie par l'utilisateur (par exemple la valeur au 31/12 d'un relevé annuel), jamais remplacée par `auto`.
* **Règles :** un mois sans relevé reste vide (jamais inventé ni interpolé) ; une enveloppe est suivie à partir de son premier point ; le total n'est tracé qu'aux dates où toutes les enveloppes suivies sont connues ; la variation affichée compte les versements (ce n'est pas une performance).
* **Tests :** fins de mois (année bissextile, mois en cours), dernier relevé du mois, total incomplet, variation, priorité des saisies sur les relevés automatiques.

---

## 4. v0.6 lot 1 : Référentiel des valeurs (Euronext)

Ce lot pose la base de la recherche d'actions : une **liste locale des valeurs cotées**, consultable hors ligne, avec une éligibilité PEA / PEA-PME **indicative**. Il ajoute aussi l'historique des cours Euronext **en complément** de Yahoo.

### 4.1 Périmètre et principes
* **Inclus dans ce lot :**
  * référentiel des actions cotées sur Euronext ;
  * recherche locale par nom, ticker ou ISIN ;
  * statut d'éligibilité indicatif ;
  * historique journalier OHLCV au format CSV d'Euronext.
* **Exclus de ce lot :** le cours en direct analysé dans le HTML (`getDetailedQuote`), jugé trop fragile. Le cours du jour continue de venir de Yahoo.
* **Yahoo reste la source principale des cours.** L'historique Euronext ne sert que pour les valeurs cotées sur Euronext, dans deux cas :
  * Yahoo échoue ;
  * Yahoo ne fournit pas la valeur (petites capitalisations mal couvertes).
* **Transparence :** chaque cours et chaque bougie conserve sa source (`yahoo` ou `euronext`) et sa date. L'interface affiche toujours d'où vient la donnée. Il n'y a jamais de bascule silencieuse d'une source à l'autre.
* **Respect du site d'Euronext :**
  * l'application s'identifie honnêtement, avec l'en-tête `User-Agent: escarcell/<version> (+https://github.com/ChatCarbo/Escarcell)` ;
  * l'application ne se fait jamais passer pour un navigateur et ne cherche pas à contourner le pare-feu anti-robots d'Euronext ;
  * si Euronext refuse l'accès, on s'arrête et on l'indique à l'utilisateur.
* **Pas de redistribution :** le référentiel n'est jamais publié dans le dépôt GitHub ni inclus dans l'application. Chaque utilisateur le télécharge lui-même.
* **Confidentialité :**
  * le téléchargement du référentiel ne transmet aucune donnée utilisateur ;
  * une demande d'historique révèle l'ISIN demandé, comme c'est déjà le cas aujourd'hui avec Yahoo.

### 4.2 Identification des instruments
Un instrument est identifié par le couple **(ISIN, MIC)**, puisqu'un même ISIN peut être coté sur plusieurs places. L'identifiant Euronext `ISIN-MIC` en est dérivé.

| Place | MIC | Suffixe Yahoo |
| :--- | :--- | :--- |
| Euronext Paris | `XPAR` | `.PA` |
| Euronext Growth Paris | `ALXP` | `.PA` |
| Euronext Access Paris | `XMLI` | `.PA` |
| Euronext Amsterdam | `XAMS` | `.AS` |
| Euronext Bruxelles | `XBRU` | `.BR` |
| Euronext Lisbonne | `XLIS` | `.LS` |
| Euronext Milan | `XMIL` | `.MI` |
| Euronext Oslo | `XOSL` | `.OL` |
| Euronext Dublin | `XMSM` | `.IR` |

* La table de correspondance est placée dans `params.rs`. Elle sera complétée et vérifiée pendant le développement, notamment pour les marchés Growth hors Paris.
* Un MIC inconnu est accepté, mais sans symbole Yahoo.

### 4.3 Sources
**Référentiel :** export CSV public de la liste des actions, sur live.euronext.com (paramètre `mics=dm_all_stock`).
* **Champs utilisés :** `Name`, `ISIN`, `Symbol`, `Market`, `Currency`.
  * Le dernier cours présent dans ce fichier n'est **pas** utilisé.
* **Contrôle du fichier :**
  * l'en-tête doit être celui attendu, sinon **tout le fichier est rejeté** et le référentiel existant est conservé ;
  * les lignes sans ISIN valide (contrôle de la clé de Luhn) sont ignorées, et leur nombre est indiqué dans le compte rendu.
* **Hors couverture :** les ETF ne figurent pas dans cet export, et Francfort ou Madrid ne sont pas couverts. Pour ces valeurs, l'application continue de passer par Yahoo, comme aujourd'hui. Un export ETF d'Euronext pourra être ajouté plus tard si son existence et sa stabilité sont confirmées au moment du développement.

**Historique :** requête `POST` en `form-urlencoded` vers `live.euronext.com/en/ajax/AwHistoricalPrice/getFullDownloadAjax/{ISIN}-{MIC}`.
* **Paramètres :** `format=csv`, `decimal_separator=.`, `date_form=d/m/Y`, `startdate`, `enddate`.
* **Lecture :** colonnes `Date;Open;High;Low;Last;Close;Number of Shares;Turnover`.
  * Les prix sont lus **directement en `Decimal`** depuis le texte, sans passer par un flottant.
  * Si l'en-tête est inattendu, la réponse entière est rejetée.

### 4.4 Éligibilité (indicative, jamais garantie)
**PEA**, statut `probable`, `non` ou `inconnu` :
* `probable` si les deux conditions suivantes sont réunies :
  * le préfixe pays de l'ISIN appartient à l'Espace économique européen (UE à 27, Islande, Liechtenstein, Norvège ; liste dans `params.rs`) ;
  * l'ISIN ne figure pas dans la liste des SIIC.
* `non` si le pays est hors EEE ou si la valeur est une SIIC.
* **Liste des SIIC :** `catalogue/siic.toml`, maintenue à la main par l'auteur et datée. Le CSV d'Euronext ne permet pas de les identifier.
* **Limite affichée à l'utilisateur :** « Le pays de l'ISIN n'est pas forcément celui du siège social. Vérifiez auprès de votre courtier. »

**PEA-PME**, statut `declaree`, `non_declaree` ou `inconnu` :
* La source est la liste publique Euronext des sociétés qui **déclarent** leur éligibilité (déclarations des émetteurs, sans valeur officielle exhaustive).
  * Son URL et son format seront vérifiés au développement.
  * Si elle n'est pas disponible, le statut reste `inconnu`.
* Libellé affiché : « Déclarée éligible par la société ».

**Forçage par l'utilisateur :** sur chaque fiche, l'utilisateur peut forcer le statut PEA ou PEA-PME (`*_override`).
* Le forçage prime sur le calcul automatique et n'est jamais écrasé par une synchronisation.
* L'interface indique que le statut a été modifié à la main.

### 4.5 Modèle de données (migration v0.6)
```sql
CREATE TABLE instruments (
    isin TEXT NOT NULL,
    mic TEXT NOT NULL,
    ticker TEXT NOT NULL,
    yahoo_symbol TEXT,                       -- déduit du MIC (table 4.2)
    name TEXT NOT NULL,
    market TEXT NOT NULL,
    currency TEXT NOT NULL,
    pea_status TEXT NOT NULL DEFAULT 'inconnu'
        CHECK (pea_status IN ('probable','non','inconnu')),
    pea_pme_status TEXT NOT NULL DEFAULT 'inconnu'
        CHECK (pea_pme_status IN ('declaree','non_declaree','inconnu')),
    pea_override TEXT CHECK (pea_override IN ('oui','non')),
    pea_pme_override TEXT CHECK (pea_pme_override IN ('oui','non')),
    delisted_at TEXT,                        -- absent du dernier référentiel (jamais supprimé)
    updated_at TEXT NOT NULL,
    PRIMARY KEY (isin, mic)
);
CREATE INDEX idx_instruments_ticker ON instruments(ticker);
CREATE INDEX idx_instruments_name ON instruments(name);
```
* **Valeurs disparues :** une valeur absente du nouveau référentiel est marquée `delisted_at` et **n'est jamais supprimée**. Son historique et ses tracés graphiques sont conservés.
* **Historique des cours :** on réutilise la **table de cours existante**, sans en créer une seconde, avec trois changements :
  * ajout d'une colonne `source` (`yahoo` | `euronext`) ;
  * prix en `Decimal` `TEXT` ;
  * clé `(isin, date)`.
* **Conflits de source :** si Yahoo et Euronext fournissent la même date, la donnée Yahoo est conservée (source principale) et l'autre est ignorée.
* **Pas de cascade :** aucune suppression en cascade entre `instruments`, l'historique, les lignes de portefeuille et `chart_drawings`.
* **Sauvegarde :** une sauvegarde automatique est faite avant chaque mise à jour du référentiel (principe général).

### 4.6 Synchronisation
**Référentiel :**
* Mise à jour **manuelle**, avec un bouton dans Paramètres et sur la page Recherche.
* L'application la suggère (sans jamais la lancer) si le référentiel a plus de 30 jours.
* Elle n'est **jamais lancée automatiquement** au démarrage.
* Compte rendu affiché : nombre de valeurs ajoutées, modifiées, disparues et de lignes ignorées.

**Historique incrémental :**
1. `SELECT MAX(date) FROM <cours> WHERE isin = ?`.
2. Si cette date est **égale ou postérieure à la dernière séance d'Euronext**, aucun appel n'est fait.
   * La dernière séance se calcule à partir des week-ends et des jours fériés fixes d'Euronext (1er janvier, Vendredi saint, lundi de Pâques, 1er mai, 25 et 26 décembre), listés dans `params.rs`.
3. Sinon, `startdate = MAX(date) + 1 jour`.
   * Sans historique existant : 5 ans, ou depuis la date d'achat la plus ancienne si elle est antérieure.

**Politique réseau :**
* Une seule requête à la fois vers Euronext, avec **au moins 1 seconde** entre deux requêtes.
* En cas de **403 ou 429** :
  * arrêt immédiat de la file Euronext pour la session ;
  * message à l'utilisateur : « Euronext a refusé l'accès, réessayez plus tard » ;
  * aucun nouvel essai automatique.
* En cas de **5xx ou d'erreur réseau** : un seul nouvel essai après 5 secondes, puis abandon.
* Les avertissements sont inscrits dans le journal local.

### 4.7 Contrat d'interface (`escarcell-core::market_data`)
```rust
pub enum Source { Yahoo, Euronext }

pub struct Candle {
    pub date: NaiveDate,
    pub open: Option<Decimal>,
    pub high: Option<Decimal>,
    pub low: Option<Decimal>,
    pub close: Decimal,
    pub volume: Option<u64>,
    pub source: Source,
}

pub trait HistoryProvider: Send + Sync {
    fn fetch_history(&self, inst: &Instrument, start: NaiveDate, end: NaiveDate)
        -> Result<Vec<Candle>, ProviderError>;
}

pub trait ReferenceProvider: Send + Sync {
    fn fetch_reference(&self) -> Result<Vec<InstrumentRow>, ProviderError>;
}

pub enum ProviderError { AccessDenied, RateLimited, Network, BadFormat(String) }
```
* **Lecture des fichiers :** les fonctions qui lisent les CSV sont **pures**, sans réseau (`parse_reference_csv(&str)`, `parse_history_csv(&str)`). Elles sont testées sur des fichiers d'exemple stockés dans le dépôt, écrits à la main (aucune donnée Euronext réelle redistribuée).
* **Pas de flottant :** aucun `f64` n'apparaît dans ces types.

### 4.8 Interface
* **Page « Recherche » :**
  * champ unique de recherche par nom, ticker ou ISIN ;
  * recherche locale, insensible aux accents et à la casse ;
  * résultats avec la place de cotation et les pastilles PEA / PEA-PME (« probable », « déclarée », « modifié à la main »).
* **Pied de page :** date du référentiel et source (« Euronext, téléchargé le … »).
* **Liens :** chaque ligne du PEA et du PEA-PME pointe vers la valeur correspondante du référentiel, rapprochée par ISIN.

### 4.9 Tests
* **Référentiel :**
  * import d'un CSV d'exemple sans doublon `(isin, mic)` ;
  * un ISIN coté sur deux places donne deux lignes ;
  * un en-tête modifié fait rejeter tout le fichier ;
  * un ISIN invalide est ignoré et compté.
* **Valeur disparue :** elle est marquée `delisted_at`, et son historique et ses tracés sont conservés.
* **Éligibilité :**
  * une valeur française hors SIIC est `probable` ;
  * une SIIC de la liste est `non` ;
  * un ISIN américain est `non` ;
  * un forçage manuel prime et survit à une nouvelle synchronisation.
* **Historique :**
  * les prix à 4 décimales sont lus sans perte (aller-retour `Decimal` / `TEXT`) ;
  * un en-tête inattendu fait rejeter la réponse ;
  * en cas de doublon de date avec Yahoo, la donnée Yahoo est conservée.
* **Incrémental :** aucun appel HTTP si l'historique est à jour, y compris le week-end, un jour férié ou une deuxième synchronisation le même jour.
* **Réseau (simulé) :**
  * un 403 arrête la file et affiche le message ;
  * un 5xx déclenche un seul nouvel essai ;
  * aucun en-tête `User-Agent` de navigateur n'est envoyé.

---

## 5. v0.6 lot 2 : Graphiques, version légère

**Livré en dernier dans la 0.6**, après les lots 1, 3 et 4 : aucun autre lot n'en dépend.

L'analyse technique reste gelée : **aucun nouvel indicateur**. Ce lot ajoute uniquement des outils de tracé sur les titres cotés du PEA et du PEA-PME.

### 5.1 Barre d'outils (gauche du graphique)
Chaque outil a un raccourci clavier. Après la pose d'un objet, l'outil repasse automatiquement en mode curseur.

| Outil | `tool_type` | Points | Comportement |
| :--- | :--- | :---: | :--- |
| Curseur / réticule | — | — | Date et prix sur les axes, info-bulle OHLCV |
| Ligne horizontale | `hline` | 1 | Niveau de prix affiché sur l'axe droit |
| Droite oblique | `trendline` | 2 | Droite prolongée des deux côtés |
| Retracement de Fibonacci | `fib` | 2 | Niveaux 0 ; 23,6 ; 38,2 ; 50 ; 61,8 ; 78,6 ; 100 %, avec les prix correspondants |
| Rectangle | `rect` | 2 | Zone à remplissage semi-transparent |

Commandes générales :
* **Aimantation OHLC :** bouton on/off (voir 5.4).
* **Œil :** masquer ou afficher tous les tracés.
* **Supprimer :** touche `Suppr` sur l'objet sélectionné.
* **Style minimal :** couleur et épaisseur, réglées depuis un petit panneau à la sélection. Le menu contextuel complet est reporté en V2.
* **Superposition du PRU :** ligne horizontale en pointillés, avec bascule on/off.

### 5.2 Espace de calcul : l'index de bougie
L'axe du temps d'un graphique boursier saute les week-ends et les jours fériés. Une droite calculée en temps calendaire n'est donc pas droite à l'écran.

**Règle :** les tracés sont **stockés** en coordonnées métiers `(timestamp, prix)` pour rester stables d'une session à l'autre, mais **calculés et dessinés** dans l'espace de l'**index de bougie** de l'unité de temps affichée :
1. `escarcell-core` convertit chaque timestamp d'ancrage en index de bougie (recherche dichotomique dans la série).
2. Si le timestamp tombe entre deux bougies, on prend la bougie qui le contient. Pour une période qui n'existe pas encore (prolongement futur), on extrapole selon la cadence de l'unité de temps.
3. L'interpolation et le prolongement des droites se font sur cet index.

Le rendu et les calculs (y compris les futures alertes en V2) utilisent ainsi exactement la même droite.

**Points confondus dans une unité de temps plus large.** Un tracé posé en journalier peut avoir ses deux points dans la même semaine ou le même mois. Affichés en hebdomadaire ou en mensuel, ces deux points tombent alors sur la même bougie ($i_1 = i_2$) :
* `trendline` : le tracé **n'est pas dessiné** dans cette unité de temps, car une droite verticale n'a pas de sens. Une mention discrète l'indique sous le graphique (« 1 tracé trop court pour cette unité de temps ») ;
* `rect` et `fib` : ils sont dessinés sur la largeur d'une bougie, et leurs niveaux de prix restent exacts ;
* `hline` : non concerné (un seul point).

Le tracé reste **intact en base** et réapparaît normalement dans les unités de temps plus fines. Le refus de la section 5.3 ne s'applique qu'au moment de la pose : un tracé enregistré n'est jamais modifié ni supprimé à cause d'un changement d'unité de temps.

### 5.3 Prix d'une droite oblique
Pour une `trendline` définie par $(i_1, P_1)$ et $(i_2, P_2)$ avec $i_1 \neq i_2$ (index de bougie) :

$$P(i) = P_1 + \frac{(P_2 - P_1)\,(i - i_1)}{i_2 - i_1}$$

Le calcul est fait en `Decimal`, avec un arrondi uniquement à l'affichage (au pas de cotation). Si $i_1 = i_2$ au moment de la pose, celle-ci est refusée (droite verticale).

### 5.4 Aimantation OHLC (`snap_to_ohlc`)
```rust
pub enum OhlcField { Open, High, Low, Close }

pub fn snap_to_ohlc(candles: &[Candle], bar_index: usize, cursor_price: Decimal)
    -> (Decimal, OhlcField);
```
* La fonction retourne celle des valeurs O, H, L, C de la bougie visée qui est la plus proche du prix du curseur (distance verticale absolue).
* En cas d'égalité, l'ordre de priorité est H, L, C, O.
* Elle s'applique à chaque point posé ou déplacé tant que l'aimant est actif.
* Si la bougie n'a que la clôture (historique incomplet), l'aimant retourne la clôture.

### 5.5 Niveaux de Fibonacci (`fib_levels`)
```rust
pub fn fib_levels(p_start: Decimal, p_end: Decimal) -> Vec<(Decimal /*ratio*/, Decimal /*prix*/)>;
```
Prix du niveau : $P = P_{\text{end}} - r \times (P_{\text{end}} - P_{\text{start}})$, avec les ratios `0, 0.236, 0.382, 0.5, 0.618, 0.786, 1`. Le sens (haussier ou baissier) découle de l'ordre de pose.

### 5.6 Stockage (`chart_drawings`, migration v0.6)
```sql
CREATE TABLE chart_drawings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    isin TEXT NOT NULL,                    -- ISIN de préférence (un ticker peut changer)
    tool_type TEXT NOT NULL
        CHECK (tool_type IN ('hline','trendline','fib','rect')),
    timeframe_origin TEXT NOT NULL
        CHECK (timeframe_origin IN ('daily','weekly','monthly')),
    points_json TEXT NOT NULL,             -- [{"ts": 1735689600, "price": "64.52"}, ...]  prix en Decimal sérialisé
    style_json TEXT NOT NULL,              -- {"color": "#2563eb", "width": 2}
    is_visible INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_chart_drawings_isin ON chart_drawings(isin);
```
* **Validation à l'écriture :** le nombre de points correspond au type d'outil (1 pour `hline`, 2 pour les autres), les prix sont strictement positifs et le JSON est valide. Tout tracé invalide est rejeté par `escarcell-core`.
* **Visibilité :** en v0.6, un tracé s'affiche dans toutes les unités de temps (sauf le cas des points confondus, section 5.2). Le réglage par unité de temps viendra en V2.
* **Évolutions V2** : de nouvelles colonnes (alertes, visibilité par unité de temps) et de nouveaux types d'outils seront ajoutés par migration.

### 5.7 Tests unitaires
* `snap_to_ohlc` : chaque cas O, H, L, C, les égalités, une bougie de type doji (O = H = L = C), une bougie sans OHLC (clôture seule).
* Conversion timestamp ↔ index de bougie : week-end, jour férié, extrapolation dans le futur, passage du journalier à l'hebdomadaire.
* `trendline` : pente nulle, pente négative, refus de la droite verticale à la pose, `Decimal` à 4 décimales.
* **Points confondus :** une `trendline` journalière dont les deux points sont dans la même semaine n'est pas dessinée en hebdomadaire, reste intacte en base et est de nouveau dessinée en journalier ; un `rect` et un `fib` dans le même cas sont dessinés sur une bougie.
* `fib_levels` : sens haussier et sens baissier.
* Aller-retour sauvegarde / relecture de `points_json` sans perte de précision.

---

## 6. v0.6 lot 3 : Fiche action et données fondamentales

### 6.1 Principes
* **Des faits, jamais des recommandations.** L'application n'emploie aucun verdict : pas de « acheter », « surévalué » ou « bonne affaire », ni de code couleur rouge ou vert sur un ratio.
* **Pédagogie :** chaque ratio a une info-bulle qui donne sa définition, sa formule et ses limites. Exemple : « Un PER bas peut refléter une entreprise en difficulté ».
* **Mention permanente,** en bas de la fiche : « €scarcell présente des données et des calculs. Ce n'est pas un conseil en investissement. »
* **Données mixtes :** récupération automatique depuis Yahoo quand c'est possible, et saisie manuelle toujours possible. **La saisie manuelle prime toujours.**
* `escarcell-core` stocke les **chiffres bruts** et **calcule lui-même** tous les ratios. Les ratios déjà calculés par une source externe ne sont jamais repris.

### 6.2 Données brutes par exercice
| Champ | Description |
| :--- | :--- |
| `revenue` | Chiffre d'affaires |
| `ebitda` | EBITDA |
| `ebit` | Résultat opérationnel |
| `net_income` | Résultat net part du groupe |
| `total_debt` | Dette financière brute |
| `cash` | Trésorerie et équivalents |
| `equity` | Capitaux propres part du groupe |
| `shares` | Nombre moyen d'actions (dilué si disponible) |
| `dps` | Dividende par action versé au titre de l'exercice |

* **Format :** tous les montants sont en `Decimal` `TEXT`, en unités de la **devise de publication** (`report_currency`).
  * Ce sont les comptes d'une entreprise et non l'argent de l'utilisateur : la règle des centimes `i64` ne s'applique pas.
* **Profondeur :** jusqu'à 10 exercices, selon ce que fournit la source.
* **Fiche descriptive** (facultative) : secteur, industrie, pays du siège social et site web, si Yahoo les fournit. Ces champs sont modifiables à la main.

### 6.3 Récupération depuis Yahoo
* **Mécanisme :** le même que pour la récupération des cours, déjà en place.
  * Si Yahoo exige un jeton de session, on l'obtient par le parcours public normal (cookie puis jeton), en respectant le principe d'identification honnête de la section 1.
* **Déclenchement :**
  * à l'ouverture d'une fiche, si les données ont plus de 30 jours ;
  * ou sur un clic sur « Actualiser ».

  Aucune récupération en arrière-plan.
* **Échec** (refus, format inattendu, valeur inconnue) :
  * l'application affiche « Données automatiques indisponibles — vous pouvez les saisir » ;
  * elle conserve les données déjà en cache ;
  * elle ne fait aucun nouvel essai automatique.
* **Validation :** une réponse dont la structure est inattendue est rejetée en entier. Aucune donnée partielle n'est enregistrée sans être signalée comme telle.

### 6.4 Modèle de données (migration v0.6)
```sql
CREATE TABLE fundamentals (
    isin TEXT NOT NULL,
    fiscal_year INTEGER NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('yahoo','manuel')),
    period_end TEXT,                    -- date de clôture de l'exercice
    report_currency TEXT NOT NULL,
    revenue TEXT, ebitda TEXT, ebit TEXT, net_income TEXT,
    total_debt TEXT, cash TEXT, equity TEXT, shares TEXT, dps TEXT,
    fetched_at TEXT NOT NULL,
    PRIMARY KEY (isin, fiscal_year, source)
);

CREATE TABLE company_profile (
    isin TEXT PRIMARY KEY,
    sector TEXT, industry TEXT, hq_country TEXT, website TEXT,
    source TEXT NOT NULL CHECK (source IN ('yahoo','manuel')),
    updated_at TEXT NOT NULL
);

CREATE TABLE research_notes (
    isin TEXT PRIMARY KEY,
    thesis TEXT,                        -- texte libre : thèse, risques, avantage concurrentiel
    moat_json TEXT,                     -- grille facultative cochée par l'utilisateur
    updated_at TEXT NOT NULL
);
```
* **Fusion des sources, champ par champ :** pour chaque exercice, on prend la valeur `manuel` si elle est renseignée, sinon la valeur `yahoo`. Une actualisation Yahoo ne modifie jamais une ligne `manuel`.
* **Grille de l'avantage concurrentiel :** cases facultatives (marque, coûts de changement pour le client, effets de réseau, avantage de coûts, brevets et licences, autre). Elles sont **remplies uniquement par l'utilisateur** : l'application n'en déduit jamais rien.

### 6.5 Ratios calculés (`escarcell-core::ratios`)
| Ratio | Formule |
| :--- | :--- |
| BPA | résultat net / nombre d'actions |
| PER | cours / BPA du dernier exercice |
| Rendement | DPA / cours |
| Taux de distribution | DPA × actions / résultat net |
| Marge opérationnelle | EBIT / chiffre d'affaires |
| Marge nette | résultat net / chiffre d'affaires |
| Dette nette | dette brute − trésorerie |
| Dette nette / EBITDA | dette nette / EBITDA |
| Gearing | dette nette / capitaux propres |
| ROE | résultat net / capitaux propres |
| Croissance annualisée (CA, BPA, DPA) | TCAC sur 3 et 5 ans |
| Historique du dividende | nombre d'exercices consécutifs avec un DPA stable ou en hausse |

* **Résultat :** chaque fonction renvoie un résultat explicite, jamais une valeur trompeuse :

```rust
pub enum Ratio { Valeur(Decimal), NonSignificatif(Raison), Indisponible(Raison) }
```

* **Cas `NonSignificatif`** : dénominateur nul ou négatif. Exemples : PER avec un BPA négatif, gearing avec des capitaux propres négatifs, TCAC avec un point de départ négatif ou nul.
* **Cas `Indisponible`** : donnée manquante, ou cours et comptes dans des devises différentes. Il n'y a pas de conversion de devises dans ce lot.
* Les ratios sont calculés en `Decimal` et arrondis seulement à l'affichage.

### 6.6 Interface : la fiche action
Elle s'ouvre depuis la page Recherche, la liste de surveillance ou une ligne du PEA ou du PEA-PME.

* **Aperçu :**
  * cours (avec sa source et sa date) ;
  * graphique des cours (les outils de tracé s'y ajoutent avec le lot 2, livré après) ;
  * éligibilité PEA / PEA-PME ;
  * profil de la société ;
  * position détenue, s'il y en a une (quantité, PRU, plus ou moins-value).
* **Fondamentaux :**
  * tableau sur 5 à 10 exercices (données brutes et ratios), avec un badge de source par exercice (`Yahoo, le …` ou `Saisi`) ;
  * bouton « Saisir ou corriger » ;
  * petites courbes pour le chiffre d'affaires, le BPA et le DPA.
* **Dividendes :** historique du DPA, rendement, taux de distribution, croissance. Les données du calendrier des dividendes de la 0.4 sont réutilisées.
* **Mes notes :** thèse en texte libre et grille de l'avantage concurrentiel.

### 6.7 Tests
* **Ratios :** valeurs de référence calculées à la main sur un jeu d'exemple ; BPA négatif (PER non significatif) ; capitaux propres négatifs ; donnée manquante ; devises différentes (indisponible) ; TCAC avec un point de départ nul.
* **Fusion :** le champ saisi à la main l'emporte, et une actualisation Yahoo ne l'écrase pas.
* **Analyse de la réponse Yahoo :** sur un fichier d'exemple écrit à la main, et rejet d'une structure inattendue.
* **Cache :** pas d'appel réseau si les données ont moins de 30 jours.

---

## 7. v0.6 lot 4 : Critères personnels, surveillance, simulation et plan de versements

### 7.1 Principe : aucune règle imposée
* €scarcell ne fournit **aucune règle et aucun critère par défaut**. C'est l'utilisateur qui crée ses critères, s'il le souhaite.
* **Évaluation :** l'application se contente d'évaluer chaque critère, avec trois résultats possibles :
  * **respecté** ;
  * **non respecté** ;
  * **non évaluable** (donnée manquante).

  Une donnée manquante ne compte **jamais** comme un critère respecté.
* **Vocabulaire neutre :** « Critère respecté » ou « non respecté ». Aucun jugement sur la valeur ou sur le portefeuille.

### 7.2 Critères
Un critère est défini par : un nom libre, une **mesure** choisie dans un catalogue, un opérateur (`<`, `≤`, `>`, `≥`) et un seuil.

* **Mesures sur une valeur :** tous les ratios du lot 3, le cours, l'éligibilité PEA ou PEA-PME, le secteur et le pays du siège social. Pour le secteur et le pays, l'opérateur est « est » ou « n'est pas ».
* **Mesures sur le portefeuille** (par enveloppe ou sur PEA + PEA-PME) :
  * poids d'une ligne ;
  * nombre de lignes ;
  * poids d'un secteur ;
  * poids d'un pays.

  Elles s'évaluent pour chaque ligne et pour l'ensemble du portefeuille.

```sql
CREATE TABLE user_criteria (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    scope TEXT NOT NULL CHECK (scope IN ('valeur','portefeuille')),
    metric TEXT NOT NULL,              -- clé du catalogue (ex. 'per', 'ligne.poids')
    operator TEXT NOT NULL CHECK (operator IN ('lt','le','gt','ge','eq','ne')),
    threshold TEXT NOT NULL,           -- Decimal sérialisé ou code (secteur, pays)
    is_active INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);
```
* **Catalogue des mesures :** il est défini dans `escarcell-core`. Une clé inconnue, après une évolution du catalogue, rend le critère « non évaluable », sans erreur bloquante.
* **Saisie :** les seuils en pourcentage sont saisis en pourcentage dans l'interface et stockés en `Decimal` (5 % devient `0.05`).

### 7.3 Liste de surveillance
```sql
CREATE TABLE watchlist (
    isin TEXT NOT NULL,
    mic TEXT NOT NULL,
    note TEXT,
    added_at TEXT NOT NULL,
    PRIMARY KEY (isin, mic)
);
```
* **Tableau de suivi :** les valeurs de la liste de surveillance et les lignes détenues, avec une colonne par critère actif (✓ / ✗ / —).
  * On peut trier, filtrer (par exemple « tous critères respectés ») et ouvrir la fiche d'un clic.
* **Pas d'alerte de prix** dans ce lot.

### 7.4 Simulation « Si j'achète X € »
Depuis une fiche, l'utilisateur choisit une enveloppe (PEA ou PEA-PME) et un montant, puis indique si l'achat est financé par un **nouveau versement** ou par les **liquidités** déjà présentes dans l'enveloppe.

* **Résultats affichés, uniquement des faits :**
  * nombre d'actions au cours actuel ;
  * nouveau poids de la ligne et des autres lignes ;
  * nombre de lignes ;
  * indicateur de diversification de la 0.4 ;
  * en cas de nouveau versement, capacité restante sous le plafond (règle des versements bruts).
* **Critères :** les critères « portefeuille » sont recalculés après l'achat simulé, avec un état **avant et après**.
* **Aucune écriture :** la simulation n'enregistre rien dans le portefeuille.
* **Montant :** il est en centimes `i64`. Le nombre d'actions est arrondi à l'entier inférieur, et le reste est affiché.

### 7.5 Plan de versements (DCA)
**Objectif :** une fois que l'utilisateur a choisi sa répartition cible, €scarcell lui dit **comment répartir chaque versement** pour s'en rapprocher, **sans jamais vendre**. C'est le principe du rééquilibrage par les apports.

**Répartition cible :**
* on réutilise les cibles de répartition de la 0.4 (répartition / rééquilibrage) ;
* si elles ne couvrent pas une enveloppe, on les complète avec la table `target_allocation` ;
* la somme des cibles d'une enveloppe doit faire exactement 100 %, sinon le plan n'est pas calculé et l'application dit pourquoi ;
* une valeur cible qui n'est pas encore détenue est acceptée : sa valeur actuelle est simplement de 0.

**Paramètres du plan :**
```sql
CREATE TABLE target_allocation (
    enveloppe TEXT NOT NULL,           -- 'PEA' | 'PEA_PME'
    isin TEXT NOT NULL,
    weight TEXT NOT NULL,              -- Decimal, ex. '0.25'
    PRIMARY KEY (enveloppe, isin)
);

CREATE TABLE dca_plan (
    enveloppe TEXT PRIMARY KEY,
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    frequency TEXT NOT NULL CHECK (frequency IN ('mensuel','trimestriel')),
    min_order_cents INTEGER NOT NULL DEFAULT 0,   -- montant minimum par ordre (frais de courtage)
    is_active INTEGER NOT NULL DEFAULT 1,
    updated_at TEXT NOT NULL
);
```

**Calcul d'un versement (`escarcell-core::dca`), fonction pure :**
1. Valeurs actuelles $V_i$, cibles $w_i$, montant du versement $M$, et total après versement $T = \sum V_i + M$.
2. Manque de chaque ligne : $d_i = \max(0,\ w_i\,T - V_i)$. On a toujours $\sum d_i \ge M$.
3. Montant théorique de chaque ligne : $a_i = M \times d_i / \sum d_i$.
   * Sans ligne en surpoids, $a_i = d_i$ exactement, et la cible est atteinte en un seul versement.
   * Une ligne en surpoids ne reçoit rien.
4. **Conversion en actions entières** (pas de fraction de part en PEA) : $n_i = \lfloor a_i / \text{cours}_i \rfloor$.
5. **Ordres trop petits, en boucle jusqu'à stabilité :**
   * s'il existe une ligne dont l'ordre (étape 4) est inférieur à `min_order_cents`, on retire **la plus petite** d'entre elles du versement en cours ; elle est reportée au versement suivant ;
   * on recalcule les étapes 3 et 4 sur les **lignes restantes** seulement, avec le même montant $M$ ;
   * si toutes les lignes restantes sont déjà à leur cible ou au-dessus ($\sum d_i = 0$ sur ces lignes), $M$ leur est réparti au prorata de leurs cibles $w_i$ ;
   * on recommence tant qu'une ligne reste sous le minimum. La boucle s'arrête forcément, car chaque tour retire une ligne ;
   * **si toutes les lignes sont retirées**, aucun ordre n'est proposé : tout le versement est affiché comme non investi, avec le message « Aucun ordre n'atteint le minimum par ordre fixé ».
6. **Reliquat :** on achète une action de plus sur la ligne au plus grand manque restant, tant que son cours tient dans le reliquat. Ce qui reste est affiché comme « non investi ».

**Résultat affiché :**
* pour chaque ligne : nombre d'actions, montant estimé au cours actuel, poids avant et après ;
* les lignes reportées au versement suivant, le cas échéant ;
* le reliquat ;
* l'écart restant à la cible ;
* la mention « Calcul au cours du jour : les montants réels dépendront du cours d'exécution ».

**Projection :**
* à cours constants, nombre de versements nécessaires pour que chaque ligne soit à moins de 1 point de sa cible (tolérance réglable) ;
* date à laquelle le **plafond de l'enveloppe** sera atteint au rythme du plan, d'après la règle des versements bruts ;
* un versement qui dépasserait le plafond est plafonné, et l'application le signale.

**Ce que le plan ne fait pas :**
* il n'enregistre aucune opération : l'utilisateur saisit ses achats réels comme d'habitude ;
* il n'envoie ni notification ni rappel ;
* il ne donne aucun conseil sur le moment d'acheter ;
* il ne propose aucune vente.

### 7.6 Tests
* **Évaluation :** chaque opérateur, aux bornes (égalité au seuil), avec une donnée manquante (non évaluable) et une mesure inconnue.
* **Mesures portefeuille :** poids d'une ligne, d'un secteur et d'un pays, nombre de lignes, sur le PEA, le PEA-PME et le cumul.
* **Simulation :**
  * l'achat par versement fait baisser la capacité restante, l'achat sur liquidités ne la change pas ;
  * arrondi du nombre d'actions ;
  * état avant et après des critères ;
  * aucune écriture en base.
* **Plan de versements :**
  * sans surpoids, la cible est atteinte exactement ;
  * avec une ligne en surpoids, elle ne reçoit rien ;
  * une cible non détenue part de zéro ;
  * des cibles qui ne font pas 100 % sont refusées ;
  * arrondi en actions entières et reliquat ;
  * report d'une ligne sous le minimum et redistribution de son montant ;
  * report en cascade : plusieurs lignes passent successivement sous le minimum, la boucle s'arrête et le résultat est stable ;
  * toutes les lignes sous le minimum : aucun ordre, versement entier non investi ;
  * lignes restantes toutes à leur cible ou au-dessus : répartition au prorata des cibles ;
  * projection du nombre de versements ;
  * date d'atteinte du plafond et versement plafonné ;
  * aucune écriture en base.
* **Base vierge :** aucun critère n'est créé à l'installation ni par une migration.

---

## 8. Plan de livraison

Remplacé le 02/12/2026 par `feuille-de-route.md`, qui fait foi pour les versions 0.6.5 à 2.0.

---

## Annexe A — Cadrage V2 (non planifié)

### A.1 Assurance-vie

**Catalogue.** Le catalogue `catalogue/assurances-vie.toml` est limité aux établissements retenus (Fortuneo, BoursoBank, Linxea), avec en plus un mode « Contrat personnalisé ». Les frais et les fonds euros sont fournis par l'auteur, **datés**, et mis à jour par le fichier uniquement, jamais dans le code.

**Typologie des supports (`asset_class`) :** `euro_fund`, `etf`, `equity`, `fund_opcvm`, `scpi`, `sci_opci`, `structured`, `money_market`, `other`.

**Modes de valorisation (`pricing_mode`) :**
* `auto_market` : cours via ISIN ou ticker ;
* `manual_nav` : VL saisie et datée ;
* `reconciled_balance` : montant total relevé.

Le fonds euros est géré en **solde**, sans parts, et revalorisé une fois par an.

**Règles à couvrir :**
* Antériorité fiscale propre à chaque contrat (`opened_at`) et franchissement des 8 ans.
* Calcul de la **part de gains contenue dans un rachat partiel** :
  $$\text{gains} = R \times \frac{V - \text{versements nets}}{V}$$
  où $R$ est le montant racheté et $V$ la valeur du contrat.
* Distinction entre les versements faits avant et après le 27/09/2017, et seuil de 150 000 € d'encours.
* Abattement annuel après 8 ans (personne seule ou couple).
* Prélèvements sociaux : prélevés au fil de l'eau sur le fonds euros, au rachat sur les UC.
* Frais de gestion sur les UC prélevés en **diminution du nombre de parts**.
* Recalage sur le relevé annuel (`valuation_snapshot`).
* Consolidation par assureur et indicateur par rapport au plafond de garantie du FGAP.

Tous les taux et seuils sont placés dans le fichier de paramètres réglementaires (A.3) et testés contre les sources officielles.

**Schéma : corrections par rapport à la première version**
* `nav` et `units` sont stockés en `Decimal` `TEXT` (et non `nav_cents`).
* `support_id` est en `ON DELETE RESTRICT`. Un support n'est jamais supprimé, il est désactivé (`is_active = 0`) afin de préserver l'historique fiscal.
* `transfer_id` relie les deux jambes d'un arbitrage (`arbitrage_out` / `arbitrage_in`).
* `op_type` est complété par : `interest_credit` (revalorisation du fonds euros), `social_charges`, `arbitrage_fee`, `bonus`.
* Contrainte `CHECK (net_amount_cents = gross_amount_cents - fee_cents)`.
* Contrainte `UNIQUE (support_id, val_date)` sur `av_valuations`.

**Imports des assureurs** (Spirica, Suravenir, Generali, SwissLife) : à partir des exports CSV ou Excel des assureurs, avec le moteur d'import de la 0.4.

### A.2 Graphiques complets
* **Outils supplémentaires :** `ray`, `segment`, `channel` (3 points), `measure` (temporaire, non stocké), `text`.
* **Menu contextuel complet :** dupliquer, style avancé (tirets, opacité, libellé), visibilité par unité de temps (colonne `visible_tfs`, masque de bits), transformer en alerte, supprimer.
* **Alertes sur tracés** (colonnes `alert_direction`, `alert_triggered_at`) :
  * franchissement à la hausse si $C_{n-1} \le P(i_{n-1})$ et $C_n > P(i_n)$ ;
  * franchissement à la baisse dans le sens inverse ;
  * évaluation sur les clôtures uniquement, au moment de l'actualisation des cours ;
  * pas de nouveau déclenchement sur la même bougie.
* **Marqueurs** d'ordres d'achat et de vente, et des détachements de dividendes.

### A.3 Fichier JSON des paramètres réglementaires (premier chantier de la V2)

**Objectif :** pouvoir modifier un taux ou un plafond **sans recompiler l'application**. Cela couvre par exemple la révision du taux du Livret A au 1er février ou au 1er août, ou un changement de fiscalité voté en loi de finances.

**Périmètre du fichier :**

| Domaine | Exemples de paramètres |
| :--- | :--- |
| Livrets | Taux du Livret A, du LDDS et du LEP ; plafonds de versement ; plafond de ressources du LEP |
| Enveloppes | Plafonds du PEA et du PEA-PME ; durée de détention ouvrant l'exonération |
| Fiscalité des revenus du capital | Taux d'impôt du PFU ; taux des prélèvements sociaux |
| Impôt sur le revenu (PER) | Barème par tranches ; plafonds de déduction |
| Dividendes étrangers | Taux de retenue à la source par pays et crédit d'impôt imputable |
| Assurance-vie | Abattements après 8 ans ; seuil de 150 000 € ; taux selon l'ancienneté |
| Marchés | Jours fériés d'Euronext ; correspondance MIC / suffixe Yahoo ; pays de l'EEE |

Les frais des contrats d'assurance-vie restent dans `catalogue/assurances-vie.toml`, et la liste des SIIC dans `catalogue/siic.toml`. Ce sont des fichiers distincts, pour des données qui ne sont pas des paramètres réglementaires.

**Format (exemple de structure, valeurs à remplacer par les valeurs officielles) :**
```json
{
  "schema_version": 1,
  "data_version": "2027-02-01",
  "published_at": "2027-01-20",
  "sources": {
    "livret_a_rate": "https://www.banque-france.fr/..."
  },
  "params": {
    "livret_a.rate": [
      { "valid_from": "2025-08-01", "value": "<taux décimal, ex. 0.0170>" },
      { "valid_from": "2026-02-01", "value": "<…>" }
    ],
    "livret_a.ceiling_cents": [
      { "valid_from": "2013-01-01", "value": 2295000 }
    ],
    "pea.ceiling_cents":       [ { "valid_from": "…", "value": 15000000 } ],
    "pea_pme.ceiling_cents":   [ { "valid_from": "…", "value": 22500000 } ],
    "tax.pfu_ir_rate":         [ { "valid_from": "…", "value": "<…>" } ],
    "tax.social_charges_rate": [ { "valid_from": "…", "value": "<…>" } ],
    "ir.brackets": [
      { "valid_from": "…", "value": [ { "up_to_cents": "<…>", "rate": "<…>" } ] }
    ]
  }
}
```

**Règles de format :**
* **Historique complet :** chaque paramètre est une liste de valeurs datées, triée par `valid_from`. On n'écrase jamais une valeur passée. C'est indispensable pour les intérêts cumulés des livrets, qui utilisent le bon taux de chaque année.
* **Types :** les taux sont des chaînes `Decimal` (pas de flottant JSON), les montants des entiers en centimes, et les clés sont stables et préfixées par domaine.
* **`schema_version`** décrit la structure du fichier ; **`data_version`** décrit les valeurs. Un fichier dont la `schema_version` est inconnue de l'application est refusé.

**Chargement (dans `escarcell-core`) :**
1. **Fichier embarqué :** une version de référence est compilée dans l'application (`include_str!`). Elle est toujours disponible, même hors ligne.
2. **Fichier local facultatif :** `params.json` dans le dossier de données de l'utilisateur. Il est retenu seulement s'il est valide **et** si sa `data_version` est plus récente que celle du fichier embarqué.
3. **Validation stricte avant usage :**
   * schéma conforme ;
   * dates triées sans doublon ;
   * taux compris entre 0 et 1 ;
   * plafonds positifs ;
   * présence de toutes les clés obligatoires.

   Si une seule règle échoue, tout le fichier est rejeté et l'application garde le fichier embarqué. Un message explique la raison du rejet.
4. **Interface de lecture :** `params.get("livret_a.rate", date)` renvoie la valeur en vigueur à cette date.

**Mise à jour :**
* **Par défaut : import manuel** d'un fichier `params.json` depuis l'écran Paramètres. L'application affiche alors un aperçu des différences (ancienne valeur, nouvelle valeur, date d'effet) et une sauvegarde automatique est faite avant l'application.
* **En option : vérification en ligne**, **désactivée par défaut**, comme la vérification des nouvelles versions. L'application télécharge alors le fichier publié sur le dépôt GitHub du projet, sans transmettre aucune donnée utilisateur.
  * Le fichier publié est **signé** (minisign, clé publique embarquée dans l'application), afin qu'un fichier modifié ou corrompu soit rejeté.

**Transparence :** l'écran « À propos » affiche la `data_version` utilisée, son origine (embarquée ou locale) et les liens vers les sources officielles.

**Tests :**
* Sélection de la valeur en vigueur à une date donnée : la veille, le jour même et le lendemain d'un changement.
* Rejet des fichiers invalides : clé manquante, taux négatif, dates non triées, `schema_version` inconnue, signature fausse.
* Retour au fichier embarqué après un rejet.
* Non-régression : avec le fichier embarqué, les calculs donnent exactement les mêmes résultats qu'avec `params.rs` en 1.0 (mêmes jeux de tests).

**Migration depuis la 1.0 :** `params.rs` est converti en fichier `params.json` embarqué. Les appels gardent la même interface, et les tests de non-régression font foi.
