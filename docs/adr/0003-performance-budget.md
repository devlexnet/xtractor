# Performance budget

"Fast" is a core requirement, so it is pinned to testable numbers rather than left to taste: Hotkey to the crosshair under 100 ms; mouse release to Extracted Text on the clipboard under 500 ms for an ordinary Region (a paragraph of text, the size measured in [ADR 0002](0002-operating-systems-own-extraction-engine.md)); idle memory under 80 MB. Changes that break these budgets need a deliberate decision, not a silent regression.

## Measurements

Taken 2026-12-12 on macOS 26.6, Apple Silicon.

- The engine slows down when left alone. The same three-line picture took about 40 ms when the engine had just read something, 114 ms after 20 seconds without a read, and 165 to 180 ms after one to two minutes. The first Captures measured in the app, minutes apart, took 150 to 220 ms from release to delivered for this reason.
- A read of a few words wakes it: after one, the three-line picture took 39 to 59 ms again. So Xtractor reads its warm-up picture when the Hotkey is pressed, while the user marks the Region.
