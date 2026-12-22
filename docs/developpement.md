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
| `src/webview.rs` | Création des vues web et règles de sécurité |
| `assets/source.html` | Interface principale et détection : **à modifier** |
| `assets/overlay_host.js` | Options de l'overlay, ajoutées à la page principale : **à modifier** |
| `assets/pip_host.js` | Mini-fenêtre côté page : **à modifier** |
| `assets/overlay_template.html` | Page de l'overlay : **à modifier** |
| `assets/make.py` | Génère les deux fichiers ci-dessous |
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

`make.py` insère les scripts à la place des repères `@overlay_host` et `@pip_host` de `source.html` : gardez-les.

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

## Sécurité

- `is_local` (`src/webview.rs`) n'accepte que les pages intégrées.
- La politique `CSP` du même fichier interdit tout accès réseau aux pages. Un nouveau contenu externe serait bloqué.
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
| `ov:data:{…}` | Mesure à afficher dans l'overlay |

En retour, l'application appelle `vvOverlayState(affiché, verrouillé, raccourcisOk)` dans la page principale, et `push(…)` et `setLocked(…)` dans l'overlay.
