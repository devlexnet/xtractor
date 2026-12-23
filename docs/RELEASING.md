# Releasing Xtractor

A release is `Xtractor.zip`, the signed app that the install command and the in-app update download from the newest published release. Every release starts as a **draft** made from a dated section of [CHANGELOG.md](../CHANGELOG.md), and only the owner publishes it.

## Before the first public release

These are done once. Items marked **(owner)** need the repository owner, because they publish something or change repository settings. Most of them only work once the repository is public on GitHub's free plan; the owner's script `private/after-public.sh`, kept outside the repository, does those in one go.

- [ ] **(owner)** Make the repository public: Settings → General → Danger Zone → Change visibility.
- [ ] **(owner)** Put the signing keys behind your approval: an environment `release` with yourself as required reviewer, holding the secrets `APPLE_CERTIFICATE` (the Developer ID Application certificate as base64 .p12), `APPLE_CERTIFICATE_PASSWORD` and, to have Apple notarize the app, `APPLE_API_KEY_P8` (an App Store Connect API key). The variables `APPLE_SIGNING_IDENTITY`, `APPLE_API_KEY` (the key's ID) and `APPLE_API_ISSUER` aren't secret and are repository variables. Every Release run then waits for your Approve, and nobody who can push a workflow can read the keys without it.
- [ ] **(owner)** Protect `main` with a ruleset: changes only through pull requests, no force pushes or deletion, and these checks must pass: `check (macos-15)`, `check (macos-26)` and `lint workflows` (CI), `cargo-deny` and `pnpm audit` (Dependencies). CodeQL's `analyze (…)` checks can be added once they have run.
- [ ] **(owner)** Turn on private vulnerability reporting, which [SECURITY.md](../SECURITY.md) relies on.
- [ ] **(owner)** Turn on Pages with "GitHub Actions" as the source, then run the Website workflow once (Actions → Website → Run workflow). It publishes https://devlexnet.github.io/xtractor/ and `install.sh`, which the install command downloads.
- [ ] **(owner)** Upload a social preview image (Settings → General → Social preview); `site/images/settings-light.png` fits.
- [ ] **(owner)** Once public, check that the CodeQL workflow ran, and that Settings → Advanced Security shows no duplicate "default setup" (the workflow replaces it).

Already set while private: the About description, website and topics, Dependabot alerts and security updates, and immutable releases (a published release's files and tag can never be changed; a mistake is fixed with a new version).

## Every release

1. Update the pictures in `site/images/` if the windows changed.
2. On a branch, run `make version V=0.2.0`. It puts the version in `package.json`, `Cargo.toml`, `Cargo.lock` and `tauri.conf.json`, and moves the Unreleased notes in CHANGELOG.md under it with today's date. These notes are what users read on the release.
3. Optional: run the Release workflow by hand on that branch (Actions → Release → Run workflow). It builds the same signed zip without a release and keeps it as a workflow artifact, to test before merging.
4. Merge the branch into `main`. **(owner)** The Release workflow sees a dated version without a release, waits for your approval, and creates a **draft** with the notes, the signed `Xtractor.zip` and its `.sha256`, the crate licences (`THIRD_PARTY_LICENSES.md`), and a build attestation. Other merges build nothing.
5. Download the draft's zip, install it with `XTRACTOR_URL=file:///path/to/Xtractor.zip bash site/install.sh`, and make a Capture.
6. Publish the draft. **(owner)** This makes the tag `v0.2.0`, and makes it what the install command and Check for updates see.

If the draft isn't right, delete it, merge the fix, and run the Release workflow by hand on `main` with "Create the draft release" ticked. Don't push tags yourself: publishing makes them.

**Without GitHub Actions** (for instance while Actions can't run), `make release` on an up-to-date `main` does the same from this Mac: it runs `make check`, builds and signs the zip with the Developer ID certificate in your keychain, and creates the same draft. You publish it on GitHub.

## Signing

Releases are signed with the Developer ID Application certificate of team AA4BN76SVR; `site/install.sh` and the in-app update refuse any other signature. The certificate expires: make a new one on developer.apple.com, export it as .p12 and replace the two certificate secrets. If a key leaks, revoke it at Apple and store a new one.

The install command downloads with `curl`, which sets no quarantine flag, so it works without notarization. A download button for browsers would need the app notarized, which the Release workflow does when `APPLE_API_KEY_P8` is set.
