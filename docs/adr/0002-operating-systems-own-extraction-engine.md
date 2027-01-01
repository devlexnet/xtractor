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
- The engine reads text at the edge of a picture badly. Of 72 generated Screenshots (twelve texts, with 0, 2 and 12 points of margin, at one and two pixels a point), 50 came out exactly right as they were and 60 with a 16-pixel border of the picture's own background, line order restored and pieces on one line joined. A wider border and enlarging everything were tried and were no better.
- Small type is read better enlarged: of 135 Screenshots of 8 to 13 px type at one pixel a point, 94 came out exactly right read once and 108 when lines under 13 pixels high were read again at three times the size. Enlarging type that is not small made some results worse, so only small type is enlarged.
- The engine gives no indentation. It is put back where the text is monospaced, which is told by whether a grid of equal cells can be laid between the letters. Measured 2026-12-19 on 1,440 generated Screenshots (756 of code, 684 of ordinary text, much of it centred or right-aligned): no ordinary text was given indentation; where every line of the code was found, the indentation was right in 621 and left out in 20, and wrong in one, where the engine had misread a line. Judging by the average width of each line's characters instead gave false indentation to nearly half of the centred and right-aligned Screenshots it was not tuned on.
- Language correction was measured again on the same Screenshots and stays off: 878 came out exactly right with it and 979 without.
- Giving the engine the user's languages as a hint changed nothing in the same measurements, so it is not done.
- Lone signs are the engine's weak spot and stay so: an opening brace alone on a line is often not found, and spaces appear round punctuation in monospaced code (`println! (`).
- The engine has no letters for key symbols such as ⌘ and ⌥; Xtractor recognises them by their shape ([ADR 0005](0005-key-symbols-by-shape.md)).
- Look-alike characters in random strings are misread with either setting (`0O1lI` came out as `0011I`), so IDs and hashes in Extracted Text need a second look.
