# Vocal Variometer

Windows app that listens to your microphone and shows, live, the note you are singing, its frequency and how accurate it is. An overlay can stay on top of a game or any other application.

**[⬇ Download for Windows](https://github.com/HermesRhoDev/variometer/releases/latest/download/variometre.exe)** · [All versions](https://github.com/HermesRhoDev/variometer/releases) · Available in English and French

![Main window](docs/images/window.png)

## Quick start

1. Download and run `variometre.exe`. There is nothing to install.
2. Click **Turn on microphone**, then sing.
3. If nothing shows up, lower the **detection threshold**.
4. Press **Alt + Shift + O** to show the overlay.

Windows may show “Windows protected your PC” on first launch, because the exe is not signed. Click **More info**, then **Run anyway**.

The app needs *Microsoft Edge WebView2 Runtime*, already present on most recent PCs. If it is missing, a message says so at startup.

## Shortcuts

| Shortcut | Action | Where |
|---|---|---|
| **Alt + Shift + O** | Show or hide the overlay | Everywhere, even in a game |
| **Alt + Shift + L** | Lock or unlock the overlay | Everywhere, even in a game |
| **Escape** | Leave the mini window (PiP mode) | When the mini window is active |

## Documentation

- [User guide](docs/usage.md): reading the screen, shortcuts, every option, troubleshooting
- [Development](docs/development.md): building, code layout, translating, publishing a version
- [Changelog](CHANGELOG.md)

## Privacy

Sound is analyzed on your computer. The app does not record it and does not send it anywhere.

At startup, the app only asks GitHub for the number of the latest version. No data about you or your voice is attached, but GitHub sees your IP address, as with any visit.

## License

Copyright © 2026 HermesRhoDev

Vocal Variometer is free software, distributed under the [GNU General Public License, version 3](LICENSE) (GPL-3.0). You can use it, modify it and redistribute it. If you redistribute a version, modified or not, you must keep it under the same license and provide its source code.

It comes with no warranty.

The bundled fonts and libraries keep their own licenses. The app shows them with the **Licenses** button, and they are gathered in [`assets/licenses.txt`](assets/licenses.txt).
