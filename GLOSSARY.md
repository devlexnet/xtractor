# Xtractor

A small desktop app living in the Tray that turns a part of the screen the user marks into text, entirely on the user's own machine.

## Language

### Triggering

**Tray**:
Xtractor's home: the menu bar icon on macOS, the system tray icon on Windows and Linux.
_Avoid_: Toolbar, taskbar

**Hotkey**:
A global key combination that starts a Capture from any app, rebindable by the user.
_Avoid_: Shortcut, keybinding

**Setup**:
The guided steps that get Xtractor ready on first launch: the permission to see the screen, a trial Capture, and whether to start at login.
_Avoid_: Wizard, onboarding, installer

### Capturing

**Capture**:
One run from pressing the Hotkey to the Extracted Text reaching its Destination, or to the user cancelling.
_Avoid_: Snip, grab, scan, job

**Region**:
The rectangle of the screen the user drags out during a Capture.
_Avoid_: Selection, area, snip, crop

**Screenshot**:
The picture of the Region, held only until Extraction has finished and never kept.
_Avoid_: Image, snapshot, capture

**Extraction**:
Reading the text out of a Screenshot.
_Avoid_: OCR, recognition, scan, processing

**Extracted Text**:
The plain text an Extraction found in a Screenshot.
_Avoid_: Result, output, transcript

**No Text**:
The outcome of an Extraction that found nothing readable; nothing is sent to the Destination.
_Avoid_: Empty result, failure, error

**Extraction Failure**:
The outcome of an Extraction that could not finish; nothing is sent to the Destination. Different from No Text, where Extraction finished and found nothing.
_Avoid_: Error, crash, timeout

**Indicator**:
The small overlay near the Region that shows an Extraction is running and then how it ended. It never takes focus and leaves by itself.
_Avoid_: Toast, notification, popup, window

### Delivering

**Destination**:
Where Extracted Text goes when a Capture finishes: Copy, Open, or both.
_Avoid_: Output, target, action, mode

**Copy**:
The Destination that puts the Extracted Text on the clipboard.
_Avoid_: Paste, clipboard mode

**Open**:
The Destination that shows the Extracted Text in the Reader App.
_Avoid_: Export, send, share

**Reader App**:
The app that Open shows Extracted Text in: the system's default app for plain text unless the user picks another.
_Avoid_: Editor, viewer, text reader
