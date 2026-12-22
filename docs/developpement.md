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
| `src/main.rs` | Fenêtres, raccourcis globaux, overlay, mini-fenêtre |
| `assets/source.html` | Interface principale et détection : **à modifier** |
| `assets/overlay_host.js` | Options de l'overlay, ajoutées à la page principale : **à modifier** |
| `assets/overlay_template.html` | Page de l'overlay : **à modifier** |
| `assets/make.py` | Génère les deux fichiers ci-dessous |
| `assets/index.html`, `assets/overlay.html` | **Générés, ne pas modifier à la main** |
| `app.rc`, `build.rs` | Icône du programme |

## Régénérer les pages

À faire après chaque modification d'un fichier de `assets/`. Il faut Python 3 et Node.js, qui sert à récupérer les polices.

Installez les polices dans un dossier à part, ici `../polices` :

```bash
npm install --prefix ../polices @fontsource-variable/bricolage-grotesque @fontsource-variable/instrument-sans @fontsource-variable/jetbrains-mono
```

Générez les pages :

```bash
python assets/make.py ../polices/node_modules/@fontsource-variable
```

Recompilez ensuite l'application.

`make.py` remplace des morceaux précis de `source.html`. S'il s'arrête sur une `AssertionError`, le texte affiché est celui qu'il n'a pas retrouvé : adaptez l'appel à `rep(...)` correspondant.

## Changer les raccourcis

Ils sont définis dans `src/main.rs` :

```rust
let toggle_key = HotKey::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyO);
let lock_key = HotKey::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyL);
```

Pensez à mettre à jour les textes qui les citent : `assets/overlay_host.js`, `assets/overlay_template.html`, `README.md` et `docs/utilisation.md`.

## Messages entre les pages et l'application

Les pages envoient ces textes avec `window.ipc.postMessage` :

| Message | Effet |
|---|---|
| `pip:on`, `pip:off` | Entrer dans la mini-fenêtre ou en sortir |
| `ov:toggle` | Afficher ou masquer l'overlay |
| `ov:lock:1`, `ov:lock:0` | Verrouiller ou déverrouiller |
| `ov:ready:1`, `ov:ready:0` | Page principale prête, avec le verrouillage enregistré |
| `ov:drag` | Commencer à déplacer l'overlay |
| `ov:data:{…}` | Mesure à afficher dans l'overlay |

En retour, l'application appelle `vvOverlayState(affiché, verrouillé, raccourcisOk)` dans la page principale, et `push(…)` et `setLocked(…)` dans l'overlay.
