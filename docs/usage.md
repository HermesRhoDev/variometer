# User guide

- [Reading the screen](#reading-the-screen)
- [Shortcuts](#shortcuts)
- [Top bar](#top-bar)
- [Options](#options)
- [Overlay or PiP mode?](#overlay-or-pip-mode)
- [What is remembered](#what-is-remembered)
- [Licenses](#licenses)
- [Updates](#updates)
- [Troubleshooting](#troubleshooting)

## Reading the screen

![Main window](images/window.png)

- **Note**: the note closest to your voice, with its octave. Below it, its name in the other notation (A4 / La4) and the frequency in hertz.
- **Dial**: the distance to the exact note, in cents. A semitone is 100 cents. On the left (♭) you are too low, on the right (♯) too high.
- **Graph**: the last 7 seconds of your voice. A gap is a moment without any detected note.

| Distance | Display in the main window |
|---|---|
| 8 cents or less | Orange note and needle: you are in tune |
| 9 to 24 cents | Orange needle, note in the normal color |
| 25 cents or more | Note and needle in the normal color |

The app recognizes pitches from about 60 to 1100 Hz, roughly B1 to C6.

## Shortcuts

| Shortcut | Action | Where |
|---|---|---|
| **Alt + Shift + O** | Show or hide the overlay | Everywhere, even in a game |
| **Alt + Shift + L** | Lock or unlock the overlay | Everywhere, even in a game |
| **Escape** | Leave the mini window (PiP mode) | When the mini window is active |

The shortcuts cannot be changed in the app. To change them in the code, see [Development](development.md#changing-the-shortcuts).

## Top bar

| Button | Effect |
|---|---|
| **EN / FR** | Changes the language of the app and the overlay. Until you touch it, the app follows Windows, and uses English if that language is not available. |
| **Light mode / Dark mode** | Changes the theme. Until you touch it, the app follows the one of Windows. |
| **Overlay** | Shows or closes the overlay, like Alt + Shift + O. |
| **PiP mode** | Shrinks the window to a mini window that always stays on top, at the bottom right of the screen. **Expand** or Escape to come back. |
| **Turn on microphone** | Starts or stops listening. |

## Options

### Overlay

![Unlocked overlay](images/overlay.png)

The overlay shows the note, its accuracy and the last 6 seconds. Opening it also turns on the microphone. Closing it does not turn it off.

| Option | Effect | Default |
|---|---|---|
| **Locked** | On: clicks go through the overlay and reach the game. Off: a dashed frame appears and you can move the overlay with the mouse. | Off |
| **Background opacity** | From 20 (almost transparent) to 100 (opaque). The text and the graph always stay clearly visible. | 82 |

Typical use: show the overlay, drag it where you want it, then lock it. Once locked, it no longer reacts to the mouse: use Alt + Shift + L or the checkbox to unlock it.

When you stop singing, the last note stays visible, dimmed.

In a game, choose the “borderless windowed” display mode. In exclusive full screen, the overlay may stay hidden.

### Microphone input

Chooses the microphone to listen to. The full list appears once the microphone has been turned on. Changing the microphone while listening restarts it at once. If the chosen one is unplugged when listening starts, the app uses the default one and says so.

### Detection threshold

Minimum volume for a sound to be analyzed, from -60 to -15 dB (**-38 dB** by default). The bar shows the input volume and the vertical mark shows the threshold.

- Your voice is not detected: move the slider **to the left**.
- Background noise triggers notes: move it **to the right**.

A good setting: the bar stays below the mark when you are silent and goes past it as soon as you sing.

### Tuning

Frequency of A4, from 400 to 480 Hz (**440** by default). A value out of these bounds is rejected. Change it to match a recording or an instrument tuned differently, such as 442 or 415. This setting also changes the reference note and clears the graph.

### Note names

**Do Ré Mi** or **C D E**. On first launch, the choice follows the language of the app. It applies everywhere, including in the overlay.

### Reference note

Plays a note at regular intervals to help you match it. Meanwhile, a dashed line shows its pitch on the graph and in the overlay.

| Option | Effect | Default |
|---|---|---|
| **Note** | The note to play, from C2 to C6. | C4 |
| **Length (s)** | Length of each note. | 3 |
| **Every (s)** | Time between the **start** of a note and the start of the next one. If it is shorter than the length, the notes follow each other almost without a pause. | 10 |
| **Volume** | Volume of the note. | 40 |
| **Detect my voice while it plays** | Off: detection pauses while the note plays. | On |
| **Play the note** | Starts the repetition, or stops it and silences the note at once. | |

With **speakers**, turn detection off, otherwise the microphone picks up the note. With **headphones**, leave it on to compare yourself live.

A change of note, length or volume is heard from the next note on.

## Overlay or PiP mode?

| | Overlay | PiP mode |
|---|---|---|
| Main window | Stays available | Replaced by the mini window |
| Lets clicks through | Yes, if locked | No |
| Graph | Yes | No |
| Shortcut to open it | Alt + Shift + O | None |
| Best for | A game, a full-screen program | A quick look during another task |

## What is remembered

Between launches, the app keeps all your settings in `%LOCALAPPDATA%\Variometre`: the language, the theme, the options of the left panel and the position of the overlay.

Listening and the reference note never start on their own at launch.

To reset everything, close the app and delete this folder.

## Licenses

The **Licenses** button, at the bottom of the left panel, shows the license of the app and those of the fonts and libraries it contains.

## Updates

At startup, the app looks for a newer stable version. If there is one, a box appears at the bottom right:

- **Update**: downloads the new version, verifies the file, installs it in place of the old one and restarts the app. Your saved settings are kept.
- **What's new**: opens the page of the version in your browser.
- **Later**: hides the box until the next launch.

Nothing is installed without your consent. Without Internet access, the app works normally. Your version is shown in the title of the window.

## Troubleshooting

| Problem | Solution |
|---|---|
| “Microphone denied” | Windows Settings > Privacy > Microphone: allow access, including for desktop apps. |
| “No microphone found” | Plug in a microphone and try again. |
| “Microphone disconnected” or “This microphone is no longer available” | Plug it back in or choose another input, then click **Turn on microphone**. |
| “Microphone in use by another application” | Close the application that uses it. |
| Nothing shows up when you sing | Check the microphone input, then lower the detection threshold. |
| “Shortcuts unavailable” | Another program uses at least one of the two shortcuts. It may be a second Vocal Variometer already open. Close it and restart the app. The **Overlay** button and the **Locked** checkbox still work. |
| The overlay is invisible in a game | Switch the game to “borderless windowed”. |
| The overlay does not react to the mouse | It is locked: Alt + Shift + L. |
| “The update failed” | Try again. If the exe is in a protected folder, such as `Program Files`, move it or click **Download manually**. |
| “Could not start” | Install *Microsoft Edge WebView2 Runtime*, available on the Microsoft website. |
