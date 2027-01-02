# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- **Brackets alone on a line** in code, such as `{` and `},`, come out. Most of them were left out before.
- **Spaces in code** come out as on screen: `main()` was often read as `main ()`.

## [0.1.1] - 2027-01-01

### Fixed

- **Key symbols** come out as on screen: ⌃⌥W was read as `^IW`. Xtractor now reads ⌘ ⌥ ⇧ ⏎ ↩ ⌫ ⌦ ⎋ ⇥ ⇪, ⌃ beside another modifier key, and ← ↓ ✓ ≠, also in a terminal such as Ghostty, where they touch. A lone ⌃ with a letter still comes out as `^`.

## [0.1.0] - 2026-12-31

First public release, for macOS 14 or later on Apple Silicon.

### Added

- **Capture**: press ⌃⌥W in any app, drag across part of the screen with the system's own crosshair, and let go. The text in it is read on your Mac by macOS's own text recognition. Esc cancels.
- **Copy or Open**: the text goes to the clipboard, opens as a new text file in the app of your choice, or both. If the app can't open it, the text is copied instead.
- Lines come out as on screen, from the top down, and text side by side on one line stays on one line. Code and other monospaced text keeps its indentation.
- Text close to the edge of the Region and small type, as on a display that is not Retina, are read reliably.
- A small **Indicator** at the cursor shows that the text is being read and how it ended, with the first words of the text. It never takes focus. On macOS 26 it is Apple's Liquid Glass.
- **Setup** on first launch: the Screen Recording permission, a trial Capture, and your choices.
- **Settings** from the menu bar icon: the Hotkey, what happens after a Capture, the app and the folder for opened text with Show in Finder, start at login, and Check for updates. If one of your languages is one this Mac can't fully read, Settings says so, and whether macOS 26 can.
- **Check for updates** (off until you turn it on): Xtractor asks GitHub once a day for the newest version and offers it in the menu bar menu.
- **Install and update with one command**: `curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash`. It installs the app only if it carries the maker's signature.

[Unreleased]: https://github.com/devlexnet/xtractor/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/devlexnet/xtractor/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/devlexnet/xtractor/releases/tag/v0.1.0
