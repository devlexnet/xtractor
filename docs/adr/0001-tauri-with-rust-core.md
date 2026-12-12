# Tauri 2 with a Rust core, macOS first

Xtractor is meant for macOS, Windows and Linux in the end, yet must start instantly and stay small. We chose Tauri 2, as Zpeak did: a Rust core owns the Hotkey, the Capture, Extraction and the Destinations, while thin web pages draw the Indicator, Setup and Settings. v1 ships on macOS 14 or later on Apple Silicon; Windows and Linux follow as phases of their own.

## Considered Options

- **Native Swift**: the smallest app and the closest to the system on macOS, but thrown away for Windows and Linux.
- **Electron**: easiest UI, but its memory and startup time contradict the performance budget ([ADR 0003](0003-performance-budget.md)).
