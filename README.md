# Xtractor

Copy text from anything on your screen. Press <kbd>⌃⌥W</kbd>, drag across the text, and paste. The text is read on your Mac and never leaves it.

Xtractor is early. It runs on macOS 14 or later on Apple Silicon. Which languages it reads depends on your macOS: Norwegian, Danish, Swedish, Dutch and six more need macOS 26.

## Install

```sh
curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash
```

This downloads the newest release, checks that it is signed by its maker, puts it in Applications and opens it. Run it again to update. The script is [site/install.sh](site/install.sh).

The command works from the first release on; until then, [build from source](#build-from-source).

## What it does

- **Capture**: press the Hotkey in any app, mark a part of the screen with the crosshair, and let go. A small Indicator at the cursor says what happened.
- **Copy or Open**: the text goes to the clipboard, opens as a file in an app you choose, or both.
- **Out of the way**: Xtractor lives in the menu bar and has no window of its own. Settings holds the Hotkey, what happens after a Capture, the app and folder for opened text, and whether it starts at login.
- **Quiet to look at**: Settings and Setup keep the icon's colours in one column beside plain controls, in light and dark. On macOS 26 the Indicator is Apple's Liquid Glass.

## Private by design

- Text is read on your Mac by macOS's own text recognition. Nothing is sent anywhere.
- The picture of the screen is deleted as soon as it has been read. There is no history.
- macOS asks for the Screen Recording permission before any app may capture the screen; Setup walks you through it. On macOS 15 and later, it also asks at the first Capture whether Xtractor can go past the system's window picker, and may remind you later. Choose Allow; Xtractor never records sound.

## Build from source

You need Rust, Node with pnpm, and Xcode's command line tools.

```sh
pnpm install
pnpm app:install    # builds Xtractor.app, installs it into /Applications and opens it
```

`scripts/package.sh` makes the signed `Xtractor.zip` that a release carries, and prints the command that publishes it.

`cd src-tauri && cargo test` runs the tests, which read the Screenshots in `src-tauri/tests/fixtures`.

## How it is built

A Tauri 2 app with a Rust core. The vocabulary is in [GLOSSARY.md](GLOSSARY.md), the behaviour in [docs/SPEC.md](docs/SPEC.md), and the decisions behind it in [docs/adr/](docs/adr/).

MIT licensed.
