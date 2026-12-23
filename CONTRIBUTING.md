# Contributing to Xtractor

Thanks for helping. Xtractor is small and does one thing, so please open an issue before a large change, so we can agree on the approach first.

## Before you start

- Read [GLOSSARY.md](GLOSSARY.md). Code, UI text and docs use its terms (Capture, Region, Screenshot, Extraction, Destination, Indicator…), and it lists the words to avoid.
- Product rules are in [docs/SPEC.md](docs/SPEC.md), including what is left out on purpose; architectural decisions are in [docs/adr/](docs/adr/). A change that goes against one of them updates that document in the same pull request, with the reason.

## Setup

You need a Mac with Apple Silicon, Rust, Node with pnpm, and Xcode's command line tools. Then:

```sh
make dev        # runs Xtractor from source
make install    # builds it and installs it into /Applications
make check      # everything CI checks
```

`make` lists every command. `make check` also needs `brew install actionlint shellcheck cargo-deny`.

## Checks

Pull requests must pass `make check`, which runs what CI runs: the TypeScript build, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the tests, [actionlint](https://github.com/rhysd/actionlint), shellcheck, `cargo deny check` and `pnpm audit`. CI runs the tests on the oldest and the newest macOS GitHub offers, because the text recognition engine's languages grow with macOS. Once the repository is public, CodeQL runs too. Dependabot opens grouped dependency updates weekly.

## Conventions

- **Rust core, thin pages.** Anything fast, system-level or stateful belongs in `src-tauri/src`; the pages in `src/` show state and call commands.
- **Speed is a feature.** Keep to the budgets in [ADR 0003](docs/adr/0003-performance-budget.md), and log a timing line (`log::info!`) for anything between the Hotkey and the Destination.
- **Privacy.** Never log, store or send Extracted Text or Screenshots. A Screenshot is deleted as soon as it has been read. The only network request is the update check, and only when the user turns it on.
- **Measure changes to Extraction.** The fixtures in `src-tauri/tests/fixtures` guard against regressions; a change meant to read better is measured on a larger set of Screenshots with `XTRACTOR_SCORE=folder cargo test --test extraction scores -- --ignored --nocapture`, and the numbers go in ADR 0002. Screenshots are drawn for the purpose (`scripts/make-fixtures.swift`), never captures of real work.
- **Licences.** Dependencies must be permissively licensed (MIT, Apache 2.0, BSD and similar). No GPL. `src-tauri/deny.toml` lists the licences allowed for Rust crates, and CI checks every pull request against it.
- **Tests** for logic that can be tested without the OS: layout of the text, settings, file names, versions.
- Write UI text in plain, active sentences. Errors say what happened and what to do.

## Screen Recording

macOS grants Screen Recording per app and signature. When testing a built app, install it in `/Applications` with `make install`; under `make dev` the permission belongs to your terminal. A build signed ad hoc loses the permission at every build: `scripts/install.sh` explains what to do.

## Code of conduct

Everyone taking part agrees to the [Code of Conduct](CODE_OF_CONDUCT.md).
