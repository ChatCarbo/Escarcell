# Publier une version

Procédure pour Windows (PowerShell), à partir d'un dépôt à jour sur `main`. Exemple : version 0.5.0 (remplacez le numéro partout pour une autre version).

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
git commit -m "Version 0.5.0"
git push
gh run watch          # attend la fin de la CI ; tout doit être vert
```

## 4. Construire l'installateur

```powershell
cd app
npm run tauri build
cd ..
```

La construction prend plusieurs minutes et se termine par « Finished … bundles at: » suivi des chemins des installateurs. Ils sont retrouvés automatiquement, quel que soit leur dossier :

```powershell
$fichiers = Get-ChildItem -Path . -Recurse -Include "*0.5.0*setup.exe", "*0.5.0*.msi" -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\bundle\\' } | Select-Object -ExpandProperty FullName
$fichiers
```

Si la liste est vide, l'installateur n'a pas été construit : relisez la fin de `npm run tauri build`.

**Tester l'installateur avant de publier** : l'installer, lancer €scarcell, vérifier que les données sont là (reprise d'Escarcelle au premier lancement), faire une sauvegarde chiffrée et la relire.

## 5. Empreintes SHA-256

Elles permettent de vérifier qu'un fichier téléchargé n'a pas été modifié.

```powershell
$fichiers | ForEach-Object { "{0}  {1}" -f (Get-FileHash $_ -Algorithm SHA256).Hash.ToLower(), (Split-Path $_ -Leaf) } |
  Set-Content -Encoding ascii SHA256SUMS.txt
Get-Content SHA256SUMS.txt
```

## 6. Étiquette et version GitHub (en brouillon)

```powershell
git tag -a v0.5.0 -m "€scarcell 0.5.0"
git push origin v0.5.0
gh release create v0.5.0 $fichiers SHA256SUMS.txt `
  --title "€scarcell 0.5.0" `
  --notes-file docs\notes-de-version\0.5.0.md `
  --draft
```

Relisez le brouillon sur GitHub (onglet *Releases*), puis publiez-le :

```powershell
gh release edit v0.5.0 --draft=false --latest
Remove-Item SHA256SUMS.txt
```

## 7. Après la publication

- Dans €scarcell, **Paramètres → Vérifier maintenant** : la version publiée doit être reconnue.
- Description et sujets du dépôt :
  ```powershell
  gh repo edit --description "€scarcell : logiciel libre et local pour suivre ses livrets réglementés, son PEA et son PEA-PME" `
    --add-topic epargne --add-topic pea --add-topic livret-a --add-topic tauri --add-topic rust
  ```

## En cas d'erreur

- **Étiquette posée sur le mauvais commit** (avant la publication) :
  ```powershell
  gh release delete v0.5.0 --yes
  git tag -d v0.5.0
  git push origin :refs/tags/v0.5.0
  ```
  puis reprendre à l'étape 6.
- **Une version publiée a un défaut** : ne pas la remplacer ; corriger et publier 0.5.1.
