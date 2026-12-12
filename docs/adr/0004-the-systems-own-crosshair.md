# The system's own crosshair marks the Region

On macOS the Region is marked with the system's crosshair, the one from ⌘⇧4, which Xtractor starts by running `screencapture` in its region-only, silent mode. It is the gesture users already know, it handles several displays, Retina and full-screen apps, and it costs almost no code. We give up styling it and knowing where the Region was.

Verified 2026-12-12 from a bundled app signed with a Developer ID, with Screen Recording granted, on macOS 26.6: the crosshair was asked for 3 ms after the Hotkey, and the Extracted Text was on the clipboard 220 ms after the system handed the Screenshot over (one Capture of two lines; the time until the crosshair is drawn cannot be measured from outside).

## Considered Options

- **Our own overlay**: full control over looks and hints, the Screenshot could stay in memory, and the Region's place would be known. It means handling every display arrangement, Space and full-screen app ourselves, on each platform.

## Consequences

- The Screenshot passes through a file: it is written to a folder only the user can read, read back and deleted at once, also on cancel, and leftovers are removed at launch.
- Xtractor is not told where the Region was, so the Indicator appears at the mouse cursor.
- Windows and Linux need their own way to mark a Region.
