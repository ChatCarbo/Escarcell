# Publier une version

Procédure pour Windows (PowerShell), à partir d'un dépôt à jour sur `main`. Les paquets Linux (PC et Raspberry Pi) sont construits par GitHub : aucune machine Linux n'est nécessaire. Exemple : version 0.7.0 (remplacez le numéro partout pour une autre version).

## 0. Une seule fois : l'outil `gh`

```powershell
winget install --id GitHub.cli
gh auth login        # GitHub.com, HTTPS, connexion par le navigateur
```

## 1. Vérifier le numéro de version

Il doit être identique à quatre endroits : `Cargo.toml` (racine), `app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json` et `app/package.json`.

```powershell
Select-String -Path Cargo.toml, app\src-tauri\Cargo.toml -Pattern '^version = '
Select-String -Path app\src-tauri\tauri.conf.json, app\package.json -Pattern '"version"'
```

## 2. Tout vérifier

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cd app
npm install
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets
cargo test
cd ..\..
```

## 3. Envoyer sur GitHub et attendre l'intégration continue

```powershell
git status
git add -A
git commit -m "Version 0.7.0"
git push
gh run watch          # attend la fin de la CI ; tout doit être vert
```

## 4. Construire l'installateur Windows

```powershell
cd app
npm run tauri build
cd ..
```

La construction prend plusieurs minutes et se termine par « Finished … bundles at: » suivi des chemins des installateurs. Ils sont retrouvés automatiquement, quel que soit leur dossier :

```powershell
$fichiers = Get-ChildItem -Path . -Recurse -Include "*0.7.0*setup.exe", "*0.7.0*.msi" -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\bundle\\' } | Select-Object -ExpandProperty FullName
$fichiers
```

Si la liste est vide, l'installateur n'a pas été construit : relisez la fin de `npm run tauri build`.

**Tester l'installateur avant de publier** : l'installer, lancer €scarcell, vérifier que les données sont là (reprise d'Escarcelle au premier lancement), faire une sauvegarde chiffrée et la relire.

## 5. Recette

Avant de poser l'étiquette, faites la **recette avant publication** de [RECETTE.md](RECETTE.md) sur l'installateur construit à l'étape 4 : CI verte, chaque page du menu en mode normal et en démo, un livret et le PEA comparés aux relevés, nouveautés essayées, sauvegarde et restauration. Une case non cochée bloque la publication. Après la publication, ajoutez la version au journal de RECETTE.md.

## 6. Étiquette et brouillon de release (fichiers Windows)

```powershell
git tag -a v0.7.0 -m "€scarcell 0.7.0"
git push origin v0.7.0
gh release create v0.7.0 $fichiers `
  --title "€scarcell 0.7.0" `
  --notes-file docs\notes-de-version\0.7.0.md `
  --draft
```

Créez le brouillon **dans les 30 minutes** qui suivent l'envoi de l'étiquette : c'est le temps que le flux Linux l'attend.

## 7. Attendre les paquets Linux

L'envoi de l'étiquette a lancé `release-linux.yml` sur GitHub. Il construit les paquets pour PC et Raspberry Pi (une quinzaine de minutes), les ajoute au brouillon, puis calcule `SHA256SUMS.txt` sur **tous** les fichiers (Windows et Linux) : plus rien à calculer à la main.

```powershell
gh run list --workflow release-linux.yml --limit 1
gh run watch          # choisir le flux « Release Linux » ; il doit finir en vert
gh release view v0.7.0
```

Le brouillon doit contenir **7 fichiers** :

| Fichier | Pour |
| :--- | :--- |
| `Escarcell_0.7.0_x64-setup.exe`, `Escarcell_0.7.0_x64_en-US.msi` | Windows |
| `Escarcell_0.7.0_amd64.deb`, `Escarcell_0.7.0_amd64.AppImage` | Linux sur PC |
| `Escarcell_0.7.0_arm64.deb`, `Escarcell_0.7.0_aarch64.AppImage` | Raspberry Pi (64 bits) |
| `SHA256SUMS.txt` | Empreintes des six fichiers |

**Si le flux a échoué** :
- « Aucun brouillon après 30 minutes » : le brouillon a été créé trop tard. Onglet **Actions → Release Linux → Run workflow**, étiquette `v0.7.0` ; ou `gh workflow run release-linux.yml -f etiquette=v0.7.0`.
- « L'étiquette ne correspond pas à la version » : le numéro de `tauri.conf.json` n'est pas celui de l'étiquette ; voir *En cas d'erreur*.
- Erreur de construction : corriger, puis reprendre l'étiquette (*En cas d'erreur*).

**Essayer sur le Raspberry Pi avant de publier** : sur la page du brouillon (onglet *Releases*, connecté à GitHub), téléchargez `Escarcell_0.7.0_arm64.deb`, puis sur le Pi :

```sh
sudo apt install ./Escarcell_0.7.0_arm64.deb
```

Ouvrir €scarcell, mode démo, une courbe, fermer ; si la sauvegarde automatique est activée, vérifier qu'un fichier `escarcell-auto-…` est apparu.

## 8. Publier

Relisez le brouillon sur GitHub, puis publiez-le :

```powershell
gh release edit v0.7.0 --draft=false --latest
```

## 9. Après la publication

- Dans €scarcell, **Aide et à propos → Vérifier maintenant** : la version publiée doit être reconnue.
- Description et sujets du dépôt :
  ```powershell
  gh repo edit --description "€scarcell : logiciel libre et local pour suivre ses livrets réglementés, son PEA et son PEA-PME" `
    --add-topic epargne --add-topic pea --add-topic livret-a --add-topic tauri --add-topic rust --add-topic linux --add-topic raspberry-pi
  ```

## En cas d'erreur

- **Étiquette posée sur le mauvais commit** (avant la publication) :
  ```powershell
  gh release delete v0.7.0 --yes
  git tag -d v0.7.0
  git push origin :refs/tags/v0.7.0
  ```
  puis reprendre à l'étape 6 (le flux Linux repart avec la nouvelle étiquette).
- **Une version publiée a un défaut** : ne pas la remplacer ; corriger et publier 0.7.1.
