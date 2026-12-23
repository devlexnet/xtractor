#!/usr/bin/env bash
# Prepares a release: sets Xtractor's version everywhere it is written, and moves the Unreleased
# notes in CHANGELOG.md under it with today's date. Changes files only; merging them into main is
# what makes the Release workflow draft the release (docs/RELEASING.md).
#
#   scripts/version.sh 0.2.0
set -euo pipefail

version="${1:-}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "give a version of three numbers: make version V=0.2.0" >&2
  exit 1
fi

cd "$(dirname "$0")/.."
heading="## [$version] - "
if grep -qF "$heading" CHANGELOG.md && ! grep -qF "${heading}not yet released" CHANGELOG.md; then
  echo "CHANGELOG.md already has a dated section for $version." >&2
  exit 1
fi
# What is under Unreleased, up to the next section.
unreleased="$(awk '/^## \[Unreleased\]/ { on = 1; next } on && /^## \[/ { exit } on' CHANGELOG.md)"
today="$(date +%F)"
if grep -qF "${heading}not yet released" CHANGELOG.md; then
  # A section written ahead of its release: anything still under Unreleased would be left out.
  if [[ -n "${unreleased//[[:space:]]/}" ]]; then
    echo "CHANGELOG.md: move the Unreleased notes into the $version section first." >&2
    exit 1
  fi
  TODAY="$today" VERSION="$version" perl -pi -e 's/^(## \[\Q$ENV{VERSION}\E\] - )not yet released$/$1$ENV{TODAY}/' CHANGELOG.md
else
  if [[ -z "${unreleased//[[:space:]]/}" ]]; then
    echo "CHANGELOG.md has nothing under Unreleased." >&2
    exit 1
  fi
  TODAY="$today" VERSION="$version" perl -pi -e 's/^## \[Unreleased\]$/## [Unreleased]\n\n## [$ENV{VERSION}] - $ENV{TODAY}/' CHANGELOG.md
fi

# The first version in each of these files is the app's own.
VERSION="$version" perl -0pi -e 's/("version": ")[^"]+/$1$ENV{VERSION}/' package.json src-tauri/tauri.conf.json
VERSION="$version" perl -0pi -e 's/^(version = ")[^"]+/$1$ENV{VERSION}/m' src-tauri/Cargo.toml
VERSION="$version" perl -0pi -e 's/(name = "xtractor"\nversion = ")[^"]+/$1$ENV{VERSION}/' src-tauri/Cargo.lock
echo "Ready to release $version. Check the diff, then open a pull request and merge it into main."
