<p align="center"><img src="site/images/icon.png" width="96" alt="" /></p>

<h1 align="center">Xtractor</h1>

<p align="center">Copy text you can't select. Press <kbd>⌃⌥W</kbd>, drag across any text on your screen, and it is on your clipboard.<br/>A photo, a video, a scanned page, an error dialog, a locked PDF. Read on your Mac, never sent anywhere.</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="https://devlexnet.github.io/xtractor/">Website</a> ·
  <a href="docs/architecture.md">How it works</a>
</p>

<p align="center">
  <a href="https://github.com/devlexnet/xtractor/actions/workflows/ci.yml"><img src="https://github.com/devlexnet/xtractor/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/devlexnet/xtractor/actions/workflows/dependencies.yml"><img src="https://github.com/devlexnet/xtractor/actions/workflows/dependencies.yml/badge.svg" alt="Dependencies" /></a>
  <a href="https://github.com/devlexnet/xtractor/releases/latest"><img src="https://img.shields.io/github/v/release/devlexnet/xtractor?label=release" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license" /></a>
</p>

![A Capture: an error dialog marked with the crosshair, the Indicator saying Copied, and the text Xtractor put on the clipboard](site/images/capture.png)

## What it does

- **Capture**: press <kbd>⌃⌥W</kbd> in any app, mark part of the screen with the crosshair you know from macOS screenshots, and let go. Esc backs out.
- **Copy or Open**: the text goes to the clipboard, opens as a new text file in TextEdit or an app you pick, or both. Lines come out as they were on screen.
- **Code keeps its shape**: monospaced text, such as code and terminal output, keeps its indentation.
- **The Indicator**: a small note at the cursor says the text is being read, then "Copied" with its first words. It never takes focus from the app you are in. On macOS 26 it is Apple's Liquid Glass.
- **Out of the way**: Xtractor lives in the menu bar and has no Dock icon. Settings holds the Hotkey, what happens after a Capture, the app and folder for opened text, start at login and Check for updates.

![A Screenshot of three lines of Rust, and the same code on the clipboard with its indentation](site/images/code.png)

## Private by design

- The text is read on your Mac by macOS's own text recognition, Apple Vision. Neither the picture nor the text is sent anywhere.
- The picture of what you marked is deleted as soon as it has been read. There is no history, no account and no telemetry, and the log holds only times and sizes, never the text.
- Xtractor uses the network only if you turn on Check for updates: it then asks GitHub once a day for the newest version.
- macOS asks for the Screen Recording permission before any app may capture the screen; Setup walks you through it. On macOS 15 and later it also asks, at the first Capture, whether Xtractor can go past the system's window picker, and may remind you later. Choose Allow; Xtractor never records sound.

## How accurate is it

Each part of how text is read was measured on generated Screenshots before it was kept, on macOS 26 on Apple Silicon. The full numbers and what was turned down are in [ADR 0002](docs/adr/0002-operating-systems-own-extraction-engine.md).

- **Indentation**: of 1,440 Screenshots, 756 of code and 684 of ordinary text (much of it centred or right-aligned), no ordinary text was given indentation. Where every line of the code was found, the indentation was right in 621, left out in 20, and wrong in one, where the engine had misread the line.
- **Spaces and lone brackets in code**: in 664 Screenshots of real code in seven monospaced fonts, 12 to 32 px, brackets alone on a line, such as `{` and `},`, were found 646 times of 751, against 274 as the engine reads them, and 21 lines had a space too many or too few, against 183. Of 4,460 lines, 3,315 came out exactly right, against 2,760.
- **Text at the edge of what you marked**: 60 of 72 Screenshots came out exactly right with a border added round the picture, against 50 without.
- **Small type**, 8 to 13 px as on a display that is not Retina: 108 of 135 exactly right when small lines are read again at three times the size, against 94 read once.
- **Key symbols**, such as ⌘ ⌥ ⇧ ⏎ ⌫ ⎋, which Apple Vision cannot read and Xtractor recognises by their shape: in the Mac's own fonts 1,085 of 1,120 Screenshots with them came out right, against none without this. In JetBrains Mono, as the terminal Ghostty shows them, 136 of 144 did, against 14. Of 5,227 without them, one came out differently. See [ADR 0005](docs/adr/0005-key-symbols-by-shape.md).
- **Speed**: in the measurement in [ADR 0004](docs/adr/0004-the-systems-own-crosshair.md), the text was on the clipboard 220 ms after macOS handed over the Screenshot, in one Capture of two lines.

Known weak spots: key symbols in other fonts that draw them their own way may be misread, `⌃` alone with a letter comes out as `^`, `↑` and `±` are often misread, a bracket alone on a line may be missed in small type or, in small Courier New or Andale Mono, taken for another (`{` for `(`), and look-alike characters in random strings (`0O1lI`) can be misread, so check IDs and hashes. CI reads the Screenshots in [src-tauri/tests/fixtures](src-tauri/tests/fixtures) on macOS 15 and 26, and fails if any comes out worse than its floor.

## Install

Xtractor needs macOS 14 or later on Apple Silicon. Which languages it reads depends on your macOS: Norwegian, Danish, Swedish, Dutch and six more need macOS 26.

```sh
curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash
```

This downloads the newest release, checks that it is signed by its maker, puts it in Applications and opens it. Run it again to update, or turn on Check for updates in Settings and update from the menu bar. The script is [site/install.sh](site/install.sh).

The command works from the first release on; until then, [build from source](#build-from-source).

<table>
  <tr>
    <td><img src="site/images/setup-light.png" alt="Setup: Try a Capture, with the text Xtractor read from the note" /></td>
    <td><img src="site/images/settings-light.png" alt="Settings: the Hotkey, what happens after a Capture, the app and folder for opened text, start at login and Check for updates" /></td>
  </tr>
</table>

## Status

Xtractor is early: version 0.1.0 is the first, for macOS. Working now: Capture, Copy and Open, indentation for code, the Indicator, Setup, Settings and Check for updates. Planned: Windows and Linux, each with its own way to mark the screen and, on Linux, a bundled engine. The plan is in [docs/SPEC.md](docs/SPEC.md).

## How it works

```mermaid
flowchart LR
    hk["Hotkey"] --> x["System crosshair<br/>(screencapture)"] --> s["Screenshot"]
    s --> v["Apple Vision"] --> l["Lines and<br/>indentation"]
    l --> c["Clipboard"]
    l --> o["Reader App"]
```

A Rust core (Tauri 2) owns the Hotkey, the Capture, Extraction and where the text goes; thin TypeScript pages draw the Indicator, Setup and Settings. More diagrams, and where everything is kept, are in [docs/architecture.md](docs/architecture.md). Decisions are recorded in [docs/adr/](docs/adr/), and the project's terms in [GLOSSARY.md](GLOSSARY.md).

## Build from source

You need Rust, Node with pnpm, and Xcode's command line tools. People who use the install command need none of these.

```sh
make install    # builds Xtractor.app, installs it into /Applications and opens it
make dev        # runs it from source
make check      # runs everything GitHub checks: build, formatting, lints, tests and the dependency audit
```

`make` lists every command. `make check` also needs `brew install actionlint shellcheck cargo-deny`. The tests read the Screenshots in `src-tauri/tests/fixtures`, which `scripts/make-fixtures.swift` draws.

Releases are drafted from a dated section of [CHANGELOG.md](CHANGELOG.md) and published by the owner: see [docs/RELEASING.md](docs/RELEASING.md).

## Contributing

Issues and pull requests are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) says how. Report security problems privately, as [SECURITY.md](SECURITY.md) describes.

## Credits and license

Xtractor is [MIT licensed](LICENSE). It reads text with Apple's [Vision](https://developer.apple.com/documentation/vision) framework, which is part of macOS, and stands on [Tauri](https://tauri.app), [tauri-nspanel](https://github.com/ahkohd/tauri-nspanel) and the [objc2](https://github.com/madsmtm/objc2) crates. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
