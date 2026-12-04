# Compiler et lancer €scarcell

## 1. Le cœur de calcul (aucune connexion nécessaire)

```sh
cargo fmt --check                                        # mise en forme
cargo clippy --all-targets -- -D warnings                # analyse statique
cargo test                                               # 215 tests
```

## 2. L'application de bureau

Prérequis : Rust 1.77 ou plus, Node.js 20 ou plus, et les dépendances système de Tauri v2
(sous Windows : WebView2, présent par défaut sur Windows 10 et 11, et les « Build Tools » de Visual Studio).

Sous Linux (Debian, Ubuntu, Raspberry Pi OS 64 bits) :

```sh
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev patchelf libfuse2 file pkg-config build-essential
```

`libdbus-1-dev` sert au coffre du système (sauvegarde automatique) ; `patchelf`, `libfuse2` et `file` servent à l'AppImage.

```sh
cd app
npm install
npm run tauri icon src-tauri/icons/logo.svg   # génère les icônes à partir du logo (une seule fois)
npm run tauri dev                             # lance l'application en mode développement
npm run tauri build                           # produit l'installateur
```

Sous Linux, pour ne produire que les paquets publiés : `npm run tauri -- build --bundles deb,appimage`
(fichiers dans `app/target/release/bundle/deb/` et `app/target/release/bundle/appimage/`).

Tests propres à l'application (base SQLite, cours, versions) :

```sh
cd app && cargo test
```

## Intégration continue

À chaque envoi sur `main` et à chaque pull request, GitHub Actions (`.github/workflows/ci.yml`) vérifie :
- le cœur sous Linux : mise en forme, clippy sans avertissement, tests ;
- le cœur avec Rust 1.75, la version minimale annoncée ;
- l'application sous Windows : build de l'interface Svelte, svelte-check, mise en forme, clippy, tests ;
- l'application sous Linux (Ubuntu 22.04) : build de l'interface, svelte-check, clippy, tests ;
- à chaque envoi sur `main` : construction des paquets Linux (.deb et AppImage) pour PC (x86_64) et Raspberry Pi (arm64),
  sans publication. Ils sont téléchargeables 7 jours dans l'onglet **Actions** (artefacts `escarcell-linux-…`), pour essayer
  une version avant de la publier.

À l'envoi d'une étiquette `v*`, `.github/workflows/release-linux.yml` construit les mêmes paquets et les ajoute au brouillon
de release (voir [Publier une version](PUBLIER.md)).

Pensez à envoyer `app/package-lock.json` sur GitHub : la CI installe alors exactement les mêmes versions de paquets que vous.

## Données

Les données sont enregistrées dans le dossier de données de l'application
(sous Windows : `%APPDATA%\fr.chatcarbo.escarcell\escarcell.db` ;
sous Linux : `~/.local/share/fr.chatcarbo.escarcell/escarcell.db`). Une sauvegarde = une copie de ce fichier.
