<p align="center"><img src="site/images/icon.png" width="96" alt="" /></p>

<h1 align="center">Xtractor</h1>

<p align="center">
  <a href="https://github.com/devlexnet/xtractor/actions/workflows/ci.yml"><img src="https://github.com/devlexnet/xtractor/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/devlexnet/xtractor/actions/workflows/dependencies.yml"><img src="https://github.com/devlexnet/xtractor/actions/workflows/dependencies.yml/badge.svg" alt="Dependencies" /></a>
  <a href="https://github.com/devlexnet/xtractor/releases/latest"><img src="https://img.shields.io/github/v/release/devlexnet/xtractor?label=release" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license" /></a>
</p>

Copy text from anything on your screen. Press <kbd>⌃⌥W</kbd>, drag across the text, and paste. The text is read on your Mac and never leaves it.

Xtractor is early. It runs on macOS 14 or later on Apple Silicon. Which languages it reads depends on your macOS: Norwegian, Danish, Swedish, Dutch and six more need macOS 26.

## Install

```sh
curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash
```

This downloads the newest release, checks that it is signed by its maker, puts it in Applications and opens it. Run it again to update, or turn on Check for updates in Settings and update from the menu bar. The script is [site/install.sh](site/install.sh).

The command works from the first release on; until then, [build from source](#build-from-source).

## What it does

- **Capture**: press the Hotkey in any app, mark a part of the screen with the crosshair, and let go. A small Indicator at the cursor says what happened.
- **Copy or Open**: the text goes to the clipboard, opens as a file in an app you choose, or both. Code keeps its indentation.
- **Out of the way**: Xtractor lives in the menu bar and has no window of its own. Settings holds the Hotkey, what happens after a Capture, the app and folder for opened text, and whether it starts at login and whether it checks for updates.
- **Quiet to look at**: Settings and Setup keep the icon's colours in one column beside plain controls, in light and dark. On macOS 26 the Indicator is Apple's Liquid Glass.

## Private by design

- Text is read on your Mac by macOS's own text recognition. Neither the picture nor the text is sent anywhere.
- Xtractor uses the network only if you turn on Check for updates: it then asks GitHub once a day for the newest version.
- The picture of the screen is deleted as soon as it has been read. There is no history.
- macOS asks for the Screen Recording permission before any app may capture the screen; Setup walks you through it. On macOS 15 and later, it also asks at the first Capture whether Xtractor can go past the system's window picker, and may remind you later. Choose Allow; Xtractor never records sound.

## Build from source

You need Rust, Node with pnpm, and Xcode's command line tools.

```sh
make install    # builds Xtractor.app, installs it into /Applications and opens it
make dev        # runs it from source
make check      # runs everything GitHub checks: build, formatting, lints and tests
```

`make` lists every command. `make check` also needs `brew install actionlint shellcheck`. The tests read the Screenshots in `src-tauri/tests/fixtures`.

Releases are drafted from a dated section of [CHANGELOG.md](CHANGELOG.md) and published by the owner: see [docs/RELEASING.md](docs/RELEASING.md).

## Contributing

Issues and pull requests are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) says how. Report security problems privately, as [SECURITY.md](SECURITY.md) describes.

## How it is built

A Tauri 2 app with a Rust core. The vocabulary is in [GLOSSARY.md](GLOSSARY.md), the behaviour in [docs/SPEC.md](docs/SPEC.md), and the decisions behind it in [docs/adr/](docs/adr/).

MIT licensed; see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
