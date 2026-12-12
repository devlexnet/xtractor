# Performance budget

"Fast" is a core requirement, so it is pinned to testable numbers rather than left to taste: Hotkey to the crosshair under 100 ms; mouse release to Extracted Text on the clipboard under 500 ms for an ordinary Region (a paragraph of text, the size measured in [ADR 0002](0002-operating-systems-own-extraction-engine.md)); idle memory under 80 MB. Changes that break these budgets need a deliberate decision, not a silent regression.
