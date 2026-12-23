## What and why

<!-- What changes for the user, and why. Link the issue: "Fixes #123". -->

## How it was tested

<!-- Unit tests, Screenshots scored with the extraction tool, a built app in /Applications… -->

## Checks

- [ ] `make check` passes (build, formatting, clippy, tests, actionlint, shellcheck, cargo-deny, pnpm audit)
- [ ] New dependencies are permissively licensed (`src-tauri/deny.toml`)
- [ ] CHANGELOG's Unreleased section says what changed for users, if anything did
- [ ] GLOSSARY, SPEC and ADRs updated if this changes what they describe
- [ ] A change to Extraction is measured on Screenshots, not only on the fixtures
- [ ] Tested in a built app in /Applications (`make install`), if it touches the Hotkey, Capture or permissions
