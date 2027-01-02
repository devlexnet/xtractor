# Xtractor v1 spec

Product decisions settled in the design grilling (2026-12-12). Vocabulary lives in [GLOSSARY.md](../GLOSSARY.md); architectural decisions in [docs/adr/](adr/). This file holds only what neither covers.

## Behaviour

- **Trigger**: a Capture starts only from the Hotkey or from Capture in the Tray menu, over any app.
- **Marking the Region**: on macOS, the system's own crosshair (the one from ⌘⇧4), in its region-only, silent mode. Esc cancels: nothing is delivered and the clipboard is untouched. There is no window capture, full-screen capture, image file or clipboard image as a source.
- **One Capture at a time**: while the crosshair is up or an Extraction is running, pressing the Hotkey again does nothing.
- **Screenshot**: written to a private temporary file for a moment and deleted as soon as it has been read, also on cancel, and any leftover is removed at the next launch after a crash. It never touches the clipboard. There is no History.
- **Extracted Text**: plain text with line breaks exactly as seen on screen and trailing spaces trimmed. Wrapped lines are not joined into paragraphs. Monospaced text, as code is set in, keeps its indentation, counted from the leftmost line, has a space only where one is on screen, and keeps brackets alone on a line, which the engine mostly leaves out; several spaces in a row within a line come out as one; other text starts every line at the left. Lines come out from the top down, and text side by side on one line comes out as one line, left to right. The language is detected automatically; there is no language picker.
- **Symbols**: the key symbols ⌘ ⌥ ⇧ ⏎ ↩ ⌫ ⌦ ⎋ ⇥ ⇪, ⌃ beside another modifier, and ← ↓ ✓ ≠ come out as on screen. The engine cannot read them, so Xtractor recognises them by their shape, and only when it is sure: otherwise the text is what the engine made of them.
- **Languages**: those the Mac's own engine reads, which grow with macOS. macOS 15 reads 18 (English, French, Italian, German, Spanish, Portuguese, Chinese, Cantonese, Korean, Japanese, Russian, Ukrainian, Thai, Vietnamese and Arabic among them); macOS 26 adds Norwegian, Danish, Swedish, Dutch, Polish, Czech, Romanian, Turkish, Indonesian and Malay. On an older macOS, text in a language the engine lacks is still delivered, with its own letters as their nearest look-alikes (å as ä, ø as e). When one of the user's own languages in System Settings is such a language, Settings and Setup say so, and say when macOS 26 reads it.
- **How a Capture ends**:

  | Outcome | Destination | Clipboard | Indicator |
  |---|---|---|---|
  | Extracted Text | delivered | set, when Copy is on | "Copied" with the first few words |
  | No Text | nothing sent | untouched | "No text found" |
  | Extraction Failure | nothing sent | untouched | "Couldn't read that" |

  A slow Extraction of a very large Region has no time limit.
- **Indicator**: appears at the mouse cursor, which sits on the Region's corner at release. It shows that Extraction is running, then the outcome, and leaves by itself after about a second. It never takes focus. Xtractor makes no sound, ever.
- **Tray icon**: shows a working state while an Extraction runs, and a warning when the Hotkey could not be registered.
- **Permission missing**: if Screen Recording is not granted when the Hotkey is pressed, Xtractor opens Setup at the permission step instead of capturing.
- **Hotkey taken**: if another app holds the Hotkey, the Tray icon shows a warning and Settings asks for a different one.
- **Changing the Hotkey**: in Settings or in Setup, the user clicks the keys shown and presses new ones; Esc or a click elsewhere keeps the old ones. While new keys are being recorded Xtractor lets go of the current Hotkey, so pressing it there starts no Capture. A Hotkey needs at least one modifier key.
- **Default Hotkey (macOS)**: ⌃⌥W, rebindable. It sits under the left hand, leaving the mouse hand free for the drag, and avoids Zpeak's letters (R, L, M, X, P, S) and the ⌃⌥ set of Rectangle, a common window manager, which takes D, E, T, F, G, U, I, J, K, C, N and B (⌃⌥T was the first choice and collides with it).

## Destinations

- One setting chooses the Destination: Copy (the default), Open, or both. There is one Hotkey; nothing is asked after a Capture.
- **Open** writes a new timestamped `.txt` file each time and hands it to the Reader App.
- **Where the files go**: the system's temporary folder, where cleanup is left to the operating system (macOS deletes files there 3 days after they were last opened), unless the user chooses a folder of their own. In a chosen folder Xtractor never deletes a file; if the folder is gone at the next Capture it is made again.
- **Reader App**: the system's default app for `.txt` files, unless the user picks another in Settings.
- **Both**: Copy happens first, then Open.
- **Open fails** (the Reader App is gone or refuses the file): Xtractor does Copy instead and the Indicator says so.

## Setup

Opens on first launch. Its steps:

1. Screen Recording, granted in System Settings.
2. A trial Capture: the user presses the Hotkey and marks a sample. The Hotkey can be changed right there, which is also the way out when another app holds it. The step says beforehand that macOS (15 and later) may ask whether Xtractor can go past the system's window picker, and to choose Allow: that alert is separate from the Screen Recording permission, comes with the first real Capture, and cannot be answered in advance.
3. The user's own choices, each with a working default so the step can be passed with one click: Hotkey, Destination, Reader App, the folder for opened files, start at login (on by default, applied when Setup ends), and checking for updates (off by default).

## Settings and Tray

- There is no main window.
- **Tray menu**: Capture · Settings… · Quit Xtractor. When an update is found, "Update to Xtractor …" comes first.
- **Settings**: one small window holding Hotkey, Destination, Reader App, the folder for opened files, start at login and checking for updates. Each change applies at once; there is no Save button. The Reader App and the folder are menus, as in macOS: the default first, the user's own choice if there is one, then "Choose…". Under the folder, a line says what happens to the files there, with "Show in Finder" to open it.

## Look

- **Brand column**: Settings and Setup are solid windows split in two. On the left, a column in the icon's wash (violet through blue to sea green) holds the icon and the name, and the Hotkey as key caps in Settings or the numbered steps in Setup; the traffic lights sit over it. On the right, the controls on a plain surface, one setting per row with a hairline between rows. Solid, so they look the same over any desktop picture.
- **Glass**: the Indicator's capsule is Apple's Liquid Glass on macOS 26; on macOS 14 and 15, which have none, the capsule draws its own surface.
- The Indicator is a capsule: a round sign (turning while it reads, a tick when done, an amber mark when there is nothing to paste), a word or two, and the first words of the text.
- Colours follow the Mac's light or dark appearance. One accent, the violet of the icon; the main buttons and switches carry the wash. Type is the system's own, rounded for headings and for the Hotkey.
- **Icon**: a viewfinder marking a Region with the letter X inside it, on a wash from violet through blue to sea green. The Tray icon is the same viewfinder and X in one colour.

## Reliability

- A set of Screenshots with their expected text lives in the repo: prose, code, brackets alone on a line, Norwegian, dark mode, small type, Regions marked close round the text, key symbols and signs that look like them, and pieces the engine gives out of order. They are made for the purpose, never captures of real work.
- CI runs Extraction against the set on macOS 15 and on macOS 26, the oldest and the newest GitHub offers; macOS 14 is supported but GitHub has retired it, so it is not tested; a drop in matched text fails the build. Each of the two is told which languages its engine must read, and the Norwegian Screenshot is held to its text only where the engine reads Norwegian.
- **Helping the engine**, each measured before it went in ([ADR 0002](adr/0002-operating-systems-own-extraction-engine.md)): the Screenshot gets a border of its own background before it is read, because a Region is often marked close round the text and the engine reads text at a picture's edge badly; type of about 11 px and under is read a second time at three times its size; and the engine is woken when the Hotkey is pressed, because it slows down when left alone.
- The log says how each Capture ended and how long it took, never what was read. A Hotkey press that starts nothing because a Capture is running is logged too.
- Speed is pinned in [ADR 0003](adr/0003-performance-budget.md).

## Distribution

- Named Xtractor, identifier `net.devlex.xtractor`, MIT-licensed, on GitHub under `devlexnet`.
- **Install and update are one command**: `curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash`. The script takes `Xtractor.zip` from the newest release, refuses it unless it carries our Developer ID, and replaces the copy in Applications. The user needs no developer tools.
- Requires macOS 14 or later on Apple Silicon.
- **Updates**: off until the user turns on Check for updates. Then Xtractor asks GitHub once a day which release is the newest; that is the only time it uses the network, and the question carries nothing about the user. When there is a newer one the Tray menu offers it, and choosing it runs the install script on the copy that is running. Without an answer it asks again the next day, and the user is not bothered.

## Out of v1

QR codes and barcodes · table structure · handwriting tuning · translation · History · window and full-screen capture · image files as a source · editing the text before it is delivered · joining wrapped lines · a second Hotkey for Open · Windows and Linux.

## Build order

The first slice was a bare bundled app that proved the whole path (Hotkey, system crosshair, Extraction, Copy) and measured it against the budget in ADR 0003. It passed on 2026-12-12 ([ADR 0004](adr/0004-the-systems-own-crosshair.md)); the Indicator, Destinations, Setup and Settings followed it.

## Open items

- [x] **Spaces and lone brackets** in code come out as on screen ([ADR 0002](adr/0002-operating-systems-own-extraction-engine.md)), with fixtures and tests. Not solved: some brackets in small type.
- [x] **Release**: 0.1.0 is published (2026-12-31), signed and notarized; the install command and the update check work. A notarized DMG, for people who download in a browser, is not built.
- [x] **Symbols**: key symbols and a few other common ones come out as on screen ([ADR 0005](adr/0005-key-symbols-by-shape.md)), with a fixture and a test for each. Not solved: ⌃ alone with a letter, ↑ and ±, and fonts with key symbols of their own other than JetBrains Mono.
- [ ] **Windows and Linux**: capture, the Extraction engine (Linux needs a bundled one) and the default Hotkey scheme (Ctrl+Alt acts as AltGr on European layouts) are decided in their own phases.
