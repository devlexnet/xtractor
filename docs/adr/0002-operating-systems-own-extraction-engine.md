# The operating system's own Extraction engine on each platform

Extraction uses the text recognition each operating system ships, behind one seam, instead of one engine bundled everywhere. On macOS that is Apple Vision at its accurate level, with automatic language detection and language correction off. It was faster and more accurate than the alternative we measured, knows 30 languages including Norwegian, and adds nothing to the download.

## Measurements

Taken 2026-12-12 on macOS 26.6, Apple Silicon, on generated images holding English, Norwegian, a line of Rust and a URL, in four font and colour variants. They are synthetic; real Screenshots may differ.

| Engine | Time per image | Norwegian (æ ø å) |
|---|---|---|
| Vision, accurate, correction off | 110–240 ms | correct |
| Vision, accurate, correction on | 200–625 ms | lost one `æ` at 13 px |
| Vision, fast | about 50 ms | lost every æ ø å |
| Tesseract 5.5, English pack | about 320 ms | wrong |

## Considered Options

- **One bundled engine everywhere (Tesseract, or a model run through ONNX Runtime)**: the same Extracted Text on every platform, but slower here, a larger download, and a language pack for every language.

## Consequences

- The same Screenshot may give slightly different Extracted Text on different platforms.
- Linux has no system engine and gets a bundled one in its own phase.
- The engine's languages come with the operating system, not with Xtractor. The 30 above are macOS 26's; macOS 15 has 18 of them, without Norwegian, Danish, Swedish, Dutch, Polish, Czech, Romanian, Turkish, Indonesian and Malay. On macOS 15, in CI on 2026-12-12, Norwegian was not read: `Blåbærsyltetøy på brødskiva` came out as `Bläbærsyltetey pả bredskiva`. A bundled engine would have read the same on every version.
- Vision's first run took 2.4 s, so the engine is warmed up at launch.
- Language correction is off because it rewrote correct code (`println!` became `printin!` in three of four variants).
- Look-alike characters in random strings are misread with either setting (`0O1lI` came out as `0011I`), so IDs and hashes in Extracted Text need a second look.
