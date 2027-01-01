# Third-party notices

Xtractor bundles no models or images made by others. Text is read by Apple's Vision framework, which is part of macOS and not shipped with Xtractor.

## JetBrains Mono

Xtractor carries a part of the font [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) 2.304, regular and bold, to recognise key symbols as terminals draw them. It is a modified version: cut down to the signs compared with, and to two weights.

Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono). Licensed under the SIL Open Font License, Version 1.1: see [OFL.txt](src-tauri/src/extraction/fonts/OFL.txt), which the app holds as `Contents/Resources/JetBrainsMono-OFL.txt`.

## Rust and JavaScript dependencies

Xtractor is built with [Tauri](https://tauri.app) and its plugins (MIT or Apache License 2.0), [tauri-nspanel](https://github.com/ahkohd/tauri-nspanel) (MIT or Apache License 2.0), and the [objc2](https://github.com/madsmtm/objc2) crates for the macOS frameworks (MIT, Apache License 2.0 or Zlib).

Every Rust crate Xtractor links is under a permissive licence: MIT, Apache 2.0, BSD-3-Clause, Unicode-3.0, MIT-0, Zlib, and MPL-2.0 for unmodified crates used by Tauri. None is GPL. CI checks every pull request against that list (`src-tauri/deny.toml`). The full list with licence texts, `THIRD_PARTY_LICENSES.md`, is attached to each release; `make licenses` writes it locally. The web pages use `@tauri-apps/api` (MIT or Apache 2.0).
