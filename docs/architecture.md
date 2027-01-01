# How Xtractor works

Xtractor is a Tauri 2 app: a Rust core does the work, and thin web pages draw the windows ([ADR 0001](adr/0001-tauri-with-rust-core.md)). The text is read by macOS's own engine, Apple Vision, so nothing is bundled for it and nothing leaves the Mac ([ADR 0002](adr/0002-operating-systems-own-extraction-engine.md)). Words in **bold** are terms from the [glossary](../GLOSSARY.md).

## The parts

```mermaid
flowchart LR
    subgraph mac["macOS"]
        sc["screencapture<br/>the ⌘⇧4 crosshair"]
        vision["Apple Vision"]
        pb["Clipboard"]
        reader["Reader App<br/>TextEdit or your pick"]
    end

    subgraph core["Rust core (src-tauri/src)"]
        hotkey["hotkey.rs<br/>Hotkey"]
        capture["capture.rs<br/>Capture"]
        region["region.rs<br/>Region and Screenshot"]
        extraction["extraction.rs, extraction/<br/>Extraction"]
        destination["destination.rs, clipboard.rs<br/>Copy and Open"]
        settings["settings.rs<br/>settings.json"]
        update["update.rs<br/>Check for updates"]
    end

    subgraph ui["Web views (src, *.html)"]
        indicator["Indicator"]
        setup["Setup"]
        settingsui["Settings"]
    end

    hotkey --> capture --> region --> sc
    capture --> extraction --> vision
    capture --> destination
    destination --> pb
    destination --> reader
    capture --> indicator
    settings --- destination
    settings --- update
    update -.->|"only if turned on"| gh["GitHub Releases"]
    settingsui <--> settings
    setup <--> settings
```

The core owns everything that must be fast or touches the system. The pages only show state and send commands; the core pushes events back, such as how a Capture ended.

## One Capture

```mermaid
sequenceDiagram
    actor User
    participant HK as Hotkey
    participant C as capture.rs
    participant R as region.rs
    participant E as Extraction
    participant D as Destination
    participant I as Indicator

    User->>HK: presses ⌃⌥W in any app
    HK->>C: start
    par while the user drags
        C->>E: wake the engine with a small picture
    and
        C->>R: run screencapture -i -s -x
        R-->>User: the system's crosshair
        User->>R: drags across the text and lets go
    end
    R-->>C: the Screenshot, read and deleted at once
    C->>I: working, at the cursor
    C->>E: extract
    E-->>C: Extracted Text, No Text or Extraction Failure
    C->>D: Copy, Open or both
    C->>I: "Copied" and the first words
```

- One Capture runs at a time; the Hotkey does nothing while one is running. Esc in the crosshair cancels.
- The engine slows down when it has been idle, so it reads a few words as soon as the Hotkey is pressed, while the user is still dragging ([ADR 0003](adr/0003-performance-budget.md)).
- The crosshair is the system's own ([ADR 0004](adr/0004-the-systems-own-crosshair.md)). In the measurement there, the text was on the clipboard 220 ms after the Screenshot was handed over.
- The Extracted Text is never logged, only how many lines and characters it had.

## Extraction

```mermaid
flowchart LR
    shot["Screenshot"] --> border["Add a 16 px border<br/>of its own background"]
    border --> symbols["symbols.rs<br/>A letter drawn over<br/>each key symbol"]
    symbols --> read["Vision, accurate level<br/>language correction off"]
    read --> small{"Lines under<br/>13 px high?"}
    small -->|yes| again["Read those again<br/>at 3× the size"]
    small -->|no| back
    again --> back["symbols.rs<br/>The symbols put back"]
    back --> lines["layout.rs<br/>pieces back into lines,<br/>top to bottom"]
    lines --> mono{"monospace.rs<br/>Does a grid of equal<br/>cells fit the ink?"}
    mono -->|yes| lone["lone.rs<br/>Read unread ink again,<br/>after a word"]
    lone --> indent["Put the spaces and<br/>the indentation back"]
    mono -->|no| text["Extracted Text"]
    indent --> text
```

- Vision gives pieces of text with their places, not always from the top down, and sometimes two pieces for one line. `layout.rs` puts them back as they looked.
- Vision has no letters for key symbols such as ⌘ and ⌥. `symbols.rs` recognises them by their shape, in the Mac's fonts and in JetBrains Mono, which terminals use, and Vision reads a picture with a plain letter in their place ([ADR 0005](adr/0005-key-symbols-by-shape.md)). Without symbols it reads the picture as it is.
- Vision gives no indentation. It is put back only where the text is monospaced, as code is, because elsewhere the spaces would be a guess. Text counts as monospaced when a grid of equal cells can be laid over the line so that it meets almost no ink.
- In monospaced text the same grid shows where the spaces are, as Vision adds some (`main ()`), and `lone.rs` finds the brackets alone on a line that Vision left out: small pieces of ink with no text. Vision reads them in a second picture, each after a word, where it does find them.
- Each step was measured before it was kept; the numbers are in [ADR 0002](adr/0002-operating-systems-own-extraction-engine.md).

## Updates

```mermaid
sequenceDiagram
    participant U as update.rs
    participant GH as GitHub
    participant S as install.sh (embedded)
    participant T as Tray menu

    Note over U: only if Check for updates is on
    U->>GH: once a day: which release is the newest?
    GH-->>U: the version, from a redirect
    U->>T: offer it, if newer than this copy
    T->>S: the user chooses Update
    S->>GH: download Xtractor.zip
    S->>S: check the maker's signature, or stop
    S->>S: replace this copy and open the new one
```

The script is the same [site/install.sh](../site/install.sh) as the install command. It runs in its own process, so it can replace the app that started it. The question to GitHub carries nothing about the user.

## Where things are kept

| What | Where | For how long |
|---|---|---|
| Settings | `~/Library/Application Support/net.devlex.xtractor/settings.json` | until you remove Xtractor |
| The Screenshot | a folder in the system's temporary folder that only you can read | deleted as soon as it has been read, also on cancel; leftovers are removed at launch |
| Opened text | the temporary folder, unless you choose your own in Settings | macOS deletes files there 3 days after they were last opened |
| The log | `~/Library/Logs/net.devlex.xtractor/` | times and sizes only, never the text |

There is no history, no account and no telemetry.
