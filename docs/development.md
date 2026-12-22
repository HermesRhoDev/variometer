# Development

The app is a native window written in Rust (`tao` and `wry`) that shows an HTML page with WebView2. Pitch detection runs in JavaScript, in the page.

## Building

On Windows, with [Rust](https://rustup.rs) installed:

```bash
cargo build --release
```

The program is then in `target/release/variometre.exe`. The pages are embedded in it: this file is all you need.

## Layout

| File | Role |
|---|---|
| `src/main.rs` | Entry point and startup error message |
| `src/app.rs` | Main window and event loop |
| `src/command.rs` | List of commands, and parsing of the messages from the pages |
| `src/hotkeys.rs` | Global shortcuts |
| `src/language.rs` | Texts shown outside the pages |
| `src/overlay.rs` | Overlay window: display, lock, position |
| `src/pip.rs` | Mini window |
| `src/update.rs` | Finding, verifying and installing updates |
| `src/webview.rs` | Creation of the web views and security rules |
| `assets/source.html` | Main interface and detection |
| `assets/overlay_template.html` | Page of the overlay |
| `assets/locales/` | Translations, one file per language |
| `assets/i18n.js` | Translation engine shared by both pages |
| `assets/overlay_host.js` | Overlay options, added to the main page |
| `assets/pip_host.js` | Page side of the mini window |
| `assets/update_host.js` | Update box |
| `assets/about.html`, `assets/about_host.js` | Licenses window |
| `assets/make.py` | Generates the two pages below |
| `assets/index.html`, `assets/overlay.html` | **Generated, do not edit by hand** |
| `licenses/` | Script that generates `assets/licenses.txt`, and licenses missing from the packages |
| `tests/interface.test.js` | Interface tests in Chromium |
| `app.rc`, `build.rs` | Icon of the program |

## Regenerating the pages

Needed after every change to a file in `assets/`. You need Python 3 and Node.js.

Install the tools and fonts, once:

```bash
npm ci
```

Generate the pages:

```bash
npm run build
```

Then rebuild the app.

`make.py` embeds the files loaded with `<script src="…">` and puts the other scripts in place of the markers `@overlay_host`, `@pip_host`, `@update_host` and `@about_host` of `source.html`: keep them.

## Translations

No text is written directly in the pages or the scripts. Each one has a key, such as `mic.start`, and its translations are in `assets/locales/`.

- **In HTML**: `data-i18n="mic.start"` for the text of an element, `data-i18n-attr="aria-label:gauge.label"` for an attribute.
- **In JavaScript**: `I18N.set(element, "tone.next", { seconds: 5 })`. The text then follows changes of language. The value replaces `{seconds}` in the translation.
- **In Rust**: the few texts shown outside the pages, such as the title of the window, are in `src/language.rs`.

### Changing a text

Edit it in every file of `assets/locales/`, then run `npm run build`.

### Adding a language

1. Copy `assets/locales/en.js` to a file named after the two-letter code of the language, such as `de.js`. Change `LOCALES.en`, `name` and the texts, but not the keys.
2. Load it in `assets/source.html` and `assets/overlay_template.html`, next to the others.
3. Add the language to `src/language.rs`. The compiler points out every place to complete.
4. Add its code to the list checked in `tests/interface.test.js`.
5. Run `npm run build`, then `npm test`.

The button of the language appears on its own in the top bar. The tests fail if a translation is missing, unused, or does not have the same parameters as the English one.

## Checking

Tests and lints of the Rust code:

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

Interface tests, after installing their browser once with `npx playwright install chromium`:

```bash
npm test
```

Formatting:

```bash
cargo fmt
```

```bash
npm run format
```

On every push, GitHub runs these checks again, looks for known vulnerabilities in the dependencies (also every Monday) and builds the app on Windows. The exe can be downloaded at the bottom of the page of each run, in the **Actions** tab.

## Publishing a version

1. Change `version` in `Cargo.toml`, then run `cargo check` to update `Cargo.lock`.
2. If dependencies have changed, run `npm run licenses`, then `npm run build`.
3. Describe the changes in `CHANGELOG.md`, under a `## <version>` heading.
4. Merge everything into `main`, with a pull request if the branch is protected.

If all checks pass, GitHub creates the `v<version>` tag and publishes the exe with these notes. Users are offered the version at their next launch. If the number does not change, nothing is published.

For a trial version, use a number such as `1.3.0-beta.1`: it is published as a pre-release and never offered automatically.

To withdraw a faulty version, delete its release on GitHub, then publish a fixed one with a higher number.

The search for updates is disabled with `cargo run`, and only works if the repository is public.

Do not rename `variometre.exe`: installed versions look for this name to update themselves.

## Security

- `is_local` (`src/webview.rs`) only accepts the embedded pages.
- The `CSP` policy in the same file forbids the pages any network access. New external content would be blocked.
- An update is only installed if it comes from the releases of this repository, over HTTPS, and if its SHA-256 digest is the one announced by GitHub. The exe is not signed: protect your GitHub account with two-factor authentication.
- GitHub actions are pinned to a specific commit, and only the release job may write. Dependabot suggests their updates.
- Review every pull request before accepting it, especially if it touches `.github/`, `build.rs`, `assets/make.py` or the dependencies: once on `main`, this code produces the exe of the users.
- Only the main page has access to the microphone. Any other permission is denied.

## Changing the shortcuts

They are defined in `src/hotkeys.rs`, in the `bindings` array. Remember to update the texts that mention them: `assets/locales/`, `README.md` and `docs/usage.md`.

## Messages between the pages and the app

The pages send these texts with `window.ipc.postMessage`. `Command::parse` (`src/command.rs`) reads them and ignores the others.

| Message | Effect |
|---|---|
| `pip:on`, `pip:off` | Enter or leave the mini window |
| `lang:en`, `lang:fr` | Change the language of the title and the overlay |
| `ov:toggle` | Show or hide the overlay |
| `ov:lock:1`, `ov:lock:0` | Lock or unlock |
| `ov:ready:1`, `ov:ready:0` | Main page ready, with the saved lock state |
| `ov:drag` | Start moving the overlay |
| `update:install` | Install the offered update |
| `update:open` | Open the page of the version |
| `source:open` | Open the source code page |
| `ov:data:{…}` | Reading to show in the overlay |

In return, the app calls `vvOverlayState(shown, locked, hotkeysOk)` and `vvUpdate(step, version, current)` in the main page, and `push(…)`, `setLocked(…)` and `I18N.use(code)` in the overlay.
