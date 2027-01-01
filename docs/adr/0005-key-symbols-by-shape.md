# Key symbols are recognised by their shape

Apple Vision, the Extraction engine ([ADR 0002](0002-operating-systems-own-extraction-engine.md)), has no letters for the key symbols: `⌃⌥W` came out as `^IW`, `へEW` or upside down as `MIく`. Xtractor finds these symbols itself, by comparing the shapes in the Screenshot with the symbols as the Mac's own fonts draw them, and lets the engine read everything else.

This is the one place where Extracted Text holds characters the engine did not suggest. It is done only for a short list of symbols, and only when a shape is clearly closer to the symbol than to any ordinary sign.

## How it works

1. The grounds are found: large areas whose colour changes only little by little, so a wash is one ground and a key cap is one of its own. What is left are letters and pieces of letters.
2. Each is laid on a grid of 24 by 24 and compared with the symbols in the fonts they are mostly seen in, at several sizes. Only what looks like a symbol is also compared with ordinary signs, which makes it quick. It is taken for the symbol when the two are at least 0.90 alike, where 1 is the same, and lead the nearest ordinary sign by 0.13, or by 0.06 when they are over 0.95 alike.
3. The letter D is drawn over each symbol, as wide as the symbol, and the engine reads that picture. A blank instead made it drop letters standing alone, such as the K of `⌘K`. D did best of the ten letters tried: E was often read as a Cyrillic letter, and took the next one with it.
4. The symbols are put back where the letters came out. Spaces beside them are those in the picture.

When no symbol is found the engine reads the same picture as before, and its text is not touched.

Apple's symbols are drawn when the engine is warmed up, not shipped, because the shapes are Apple's.

### In a terminal

Terminals and code editors often draw the symbols in a font of their own, and give every character a cell which the symbols fill, so they touch. Ghostty takes them from JetBrains Mono, which it carries, where the Mac's own fonts would not do: ⌫ is a filled block there, and reaches into the cell before it. The first version of this, which knew only the Mac's fonts, read `⌃⌥W ⌘⇧P ⌘⏎ ⌥⌫ ⎋` as `^TW ⌘⇧P 1x ⎋`.

- The symbols of JetBrains Mono, regular and bold, are compared with too, but only for what was not recognised as one of the Mac's. Its ordinary signs are kept out of the first comparison, where they made ⌘ in small type unclear.
- A shape too wide for one sign is divided into cells of every likely width, and taken apart where a key symbol then comes out clearly. Pairs that reach into each other are also drawn as pairs to compare with.
- In that hand ← ↓ ✓ ≠ and ⌃ are plain shapes that parts of letters can look like. They count on a line with a key symbol, and otherwise only when nearly the same.

The font is shipped in the app, cut down to the signs compared with (two files of 18 KB), because a Mac need not have it. It is under the SIL Open Font License, which the app carries.

## Measurements

Taken 2027-01-01 on macOS 26.6, Apple Silicon, on generated Screenshots of 9 to 48 px type in light and dark.

- **Vision**: in 912 Screenshots read in nine ways (language correction, custom words, one fixed language, the fast level, an older revision, enlarged), ⌘ ⌥ ⌃ ⇧ ⏎ ⌫ ⎋ came out in none, not even as a lower candidate. With language correction off there is only one candidate.
- **Symbols**: of 1,120 Screenshots of key combinations and sentences with the symbols below, 1,085 came out right, spaces included, against none before. Most of the rest are 12 px type.
- **Ordinary text**: of 5,227 Screenshots without these symbols (Latin, Greek, Cyrillic, Chinese, Japanese, Korean and Arabic writing, code, mathematics, arrows and noise), one came out differently: a row of signs such as ★ and ■, wrong before as well. The limits in step 2 were set with the help of these Screenshots, so expect a little worse elsewhere.
- **In a terminal**: on 144 generated Screenshots of key combinations in JetBrains Mono, 13 to 19 pt on a Retina display, made after the work was done, 136 came out right, against 14 with the Mac's fonts alone. Of the 596 it was worked out on, 548 did, against 104; most of the rest are ⌃ alone, a comma or full stop after ⌘, and ⌥⎋. Adding this changed 1 of 4,831 Screenshots of ordinary text and code, which was wrong before as well, and 5 of 2,352 with symbols in the Mac's fonts, 4 of them to right. It was tested on drawings of a terminal's text, not on captures of one. It takes about 2 ms more for a line or two, 15 to 20 ms for a window, and 0.2 s at launch.
- **Cost**: 3 to 4 ms for a paragraph and 20 to 25 ms for a whole window (1.1 to 1.4 million pixels), 10 MB of memory, and 1.2 s in the background at launch.

## Considered Options

- **Choosing among the engine's own candidates**: would never invent anything, but the symbols are not among them.
- **Only the fonts on the Mac**: nothing to ship, but Ghostty's font is inside Ghostty.
- **Turning `^I` into `⌃⌥` in the text**: real text has `^` and `I` too, and the misreadings differ with size and font.

## Consequences

- Recognised: ⌘ ⌥ ⇧ ⏎ ↩ ⌫ ⌦ ⎋ ⇥ ⇪ ← ↓ ✓ ≠, and ⌃ beside ⌘, ⌥ or ⇧.
- ⌃ alone with a letter stays `^`, as in `^C`: the two have the same shape.
- ↑ is left to the engine, which misreads it, because it is too close to the Chinese 个. So is ±, which small type makes a +.
- A tick drawn as an icon comes out as ✓.
- Symbols in other fonts that draw them their own way may not be found.
- Symbols in type smaller than about 12 px, in very large type, or on a photo are often not found, and are then read as before.
- Windows and Linux need the same for their own key signs only if their engines lack them.
