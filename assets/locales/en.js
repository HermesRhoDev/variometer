// English. Also used when a text is missing in another language.
var LOCALES = window.LOCALES || {};
LOCALES.en = {
  name: "English",
  // Default note names: "en" for C D E, "fr" for Do Ré Mi.
  notation: "en",
  messages: {
    "app.name": "Vocal Variometer",
    "language.label": "Language",
    "theme.light": "☀ Light mode",
    "theme.dark": "☾ Dark mode",

    "mic.start": "Turn on microphone",
    "mic.stop": "Turn off microphone",
    "mic.off": "Microphone off",
    "mic.listening": "Listening",
    "mic.unplugged": "Microphone disconnected.",
    "mic.fallback": "Selected microphone not found: using the default one",
    "mic.none": "No microphone found.",
    "mic.busy": "Microphone in use by another application.",
    "mic.gone": "This microphone is no longer available.",
    "mic.denied": "Microphone denied ({error}). Allow it for this site.",
    "mic.deniedWindows":
      "Microphone denied ({error}). Check Windows Settings > Privacy > Microphone.",
    "mic.unavailable": "Microphone unavailable.",
    "mic.unavailableBrowser": "Microphone unavailable here: open the file in Brave or Chrome.",
    "mic.label": "Microphone input",
    "mic.default": "Default microphone",
    "mic.saved": "Saved microphone",
    "mic.numbered": "Microphone {number}",

    "threshold.label": "Detection threshold",
    "threshold.help":
      "The bar shows the input volume. The note appears when it goes past the vertical mark.",
    "tuning.label": "Tuning (A4, in Hz)",
    "notation.label": "Note names",

    "tone.label": "Reference note",
    "tone.note": "Note to play",
    "tone.duration": "Length (s)",
    "tone.interval": "Every (s)",
    "tone.volume": "Volume",
    "tone.listen": "Detect my voice while it plays",
    "tone.start": "Play the note",
    "tone.stop": "Stop the note",
    "tone.playing": "Now playing: {note} ({hz} Hz)",
    "tone.next": "Next note in {seconds} s",
    "tone.help":
      "With speakers, turn detection off: the microphone would hear the note. Headphones avoid the problem.",

    "gauge.label": "Pitch accuracy",
    "graph.label": "Pitch history",

    "pip.open": "PiP mode",
    "pip.close": "Close PiP",
    "pip.expand": "Expand",
    "pip.help":
      "PiP mode opens a small floating window that stays on top while you work on something else.",
    "pip.unsupported": "PiP mode is not supported by this browser.",
    "pip.failed": "Could not open PiP.",

    "overlay.label": "Overlay",
    "overlay.open": "Overlay",
    "overlay.close": "Close overlay",
    "overlay.locked": "Locked: clicks go through",
    "overlay.opacity": "Background opacity",
    "overlay.helpToggle": "Alt+Shift+O: show or hide.",
    "overlay.helpLock": "Alt+Shift+L: lock or unlock.",
    "overlay.helpGame": "In a game, use the “borderless windowed” display mode.",
    "overlay.noHotkeys": "Shortcuts unavailable: another program already uses them.",
    "overlay.waiting": "Waiting",
    "overlay.drag": "Drag to move",
    "overlay.lock": "Lock",
    "overlay.lockShortcut": "Alt+Shift+L",

    "update.available": "Version {version} is available (you have {current}).",
    "update.installing": "Installing version {version}… The app will restart.",
    "update.failed": "The update failed.",
    "update.install": "Update",
    "update.retry": "Try again",
    "update.notes": "What’s new",
    "update.manual": "Download manually",
    "update.later": "Later",

    "about.label": "Licenses",
    "about.text":
      "Vocal Variometer, © 2026 HermesRhoDev, is free software under the GNU GPL version 3, with no warranty. Its source code is public. It contains the following components:",
    "about.source": "View source code",
    "about.close": "Close",
  },
};
