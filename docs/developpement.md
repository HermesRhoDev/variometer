# Développement

L'application est une fenêtre native en Rust (`tao` et `wry`) qui affiche une page HTML avec WebView2. La détection de la note se fait en JavaScript, dans la page.

## Compiler

Sous Windows, avec [Rust](https://rustup.rs) installé :

```bash
cargo build --release
```

Le programme se trouve ensuite dans `target/release/variometre.exe`. Les pages y sont intégrées : ce fichier suffit.

## Organisation

| Fichier | Rôle |
|---|---|
| `src/main.rs` | Point d'entrée et message d'erreur au démarrage |
| `src/app.rs` | Fenêtre principale et boucle d'événements |
| `src/command.rs` | Liste des commandes et lecture des messages des pages |
| `src/hotkeys.rs` | Raccourcis globaux |
| `src/overlay.rs` | Fenêtre de l'overlay : affichage, verrouillage, position |
| `src/pip.rs` | Mini-fenêtre |
| `src/update.rs` | Recherche, vérification et installation des mises à jour |
| `src/webview.rs` | Création des vues web et règles de sécurité |
| `assets/source.html` | Interface principale et détection : **à modifier** |
| `assets/overlay_host.js` | Options de l'overlay, ajoutées à la page principale : **à modifier** |
| `assets/pip_host.js` | Mini-fenêtre côté page : **à modifier** |
| `assets/update_host.js` | Encadré de mise à jour : **à modifier** |
| `assets/overlay_template.html` | Page de l'overlay : **à modifier** |
| `assets/about.html`, `assets/about_host.js` | Fenêtre des licences : **à modifier** |
| `licenses/` | Script qui génère `assets/licenses.txt`, et licences absentes des paquets |
| `assets/make.py` | Génère les deux pages ci-dessous |
| `assets/index.html`, `assets/overlay.html` | **Générés, ne pas modifier à la main** |
| `tests/interface.test.js` | Tests de l'interface dans Chromium |
| `app.rc`, `build.rs` | Icône du programme |

## Régénérer les pages

À faire après chaque modification d'un fichier de `assets/`. Il faut Python 3 et Node.js.

Installez les outils et les polices, une seule fois :

```bash
npm ci
```

Générez les pages :

```bash
npm run build
```

Recompilez ensuite l'application.

`make.py` insère les scripts à la place des repères `@overlay_host`, `@pip_host`, `@update_host` et `@about_host` de `source.html` : gardez-les.

## Vérifier

Tests et contrôles du code Rust :

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

Tests de l'interface, après avoir installé leur navigateur une fois avec `npx playwright install chromium` :

```bash
npm test
```

Mise en forme :

```bash
cargo fmt
```

```bash
npm run format
```

À chaque envoi, GitHub refait ces contrôles, cherche les failles connues des dépendances (aussi chaque lundi) et compile l'application sous Windows. L'exe se télécharge en bas de la page de chaque exécution, dans l'onglet **Actions**.

## Publier une version

1. Changez `version` dans `Cargo.toml`, puis lancez `cargo check` pour mettre à jour `Cargo.lock`.
2. Si des dépendances ont changé, lancez `npm run licenses`, puis `npm run build`.
3. Décrivez les changements dans `CHANGELOG.md`, sous un titre `## <version>`.
4. Intégrez le tout à `main`, par une *pull request* si la branche est protégée.

Si tous les contrôles passent, GitHub crée l'étiquette `v<version>` et publie l'exe avec ces notes. Les utilisateurs se le voient proposer à leur prochain lancement. Sans changement de numéro, rien n'est publié.

Pour une version d'essai, utilisez un numéro comme `1.3.0-beta.1` : elle est publiée comme préversion et n'est jamais proposée automatiquement.

Pour retirer une version défectueuse, supprimez-la sur GitHub, puis publiez-en une corrigée avec un numéro supérieur.

La recherche de mise à jour est désactivée avec `cargo run` et ne fonctionne que si le dépôt est public.

## Sécurité

- `is_local` (`src/webview.rs`) n'accepte que les pages intégrées.
- La politique `CSP` du même fichier interdit tout accès réseau aux pages. Un nouveau contenu externe serait bloqué.
- Une mise à jour n'est installée que si elle vient des versions de ce dépôt, en HTTPS, et si son empreinte SHA-256 est celle annoncée par GitHub. L'exe n'est pas signé : protégez votre compte GitHub par une double authentification.
- Les actions GitHub sont figées sur un commit précis, et seule la publication a le droit d'écrire. Dependabot propose leurs mises à jour.
- Relisez toute *pull request* avant de l'accepter, surtout si elle touche `.github/`, `build.rs`, `assets/make.py` ou les dépendances : une fois sur `main`, ce code produit l'exe des utilisateurs.
- Seule la page principale a accès au micro. Toute autre autorisation est refusée.

## Changer les raccourcis

Ils sont définis dans `src/hotkeys.rs`, dans le tableau `bindings`. Pensez à mettre à jour les textes qui les citent : `assets/overlay_host.js`, `assets/overlay_template.html`, `README.md` et `docs/utilisation.md`.

## Messages entre les pages et l'application

Les pages envoient ces textes avec `window.ipc.postMessage`. `Command::parse` (`src/command.rs`) les lit et ignore les autres.

| Message | Effet |
|---|---|
| `pip:on`, `pip:off` | Entrer dans la mini-fenêtre ou en sortir |
| `ov:toggle` | Afficher ou masquer l'overlay |
| `ov:lock:1`, `ov:lock:0` | Verrouiller ou déverrouiller |
| `ov:ready:1`, `ov:ready:0` | Page principale prête, avec le verrouillage enregistré |
| `ov:drag` | Commencer à déplacer l'overlay |
| `update:install` | Installer la mise à jour proposée |
| `update:open` | Ouvrir la page de la version |
| `source:open` | Ouvrir la page du code source |
| `ov:data:{…}` | Mesure à afficher dans l'overlay |

En retour, l'application appelle `vvOverlayState(affiché, verrouillé, raccourcisOk)` et `vvUpdate(étape, version, actuelle)` dans la page principale, et `push(…)` et `setLocked(…)` dans l'overlay.
