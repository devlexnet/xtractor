#!/usr/bin/env bash
# Set Xtractor's version everywhere it is written: scripts/version.sh 0.2.0
set -euo pipefail

version="${1:-}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "give a version of three numbers: make version V=0.2.0" >&2
  exit 1
fi

cd "$(dirname "$0")/.."
# The first version in each of these files is the app's own.
VERSION="$version" perl -0pi -e 's/("version": ")[^"]+/$1$ENV{VERSION}/' package.json src-tauri/tauri.conf.json
VERSION="$version" perl -0pi -e 's/^(version = ")[^"]+/$1$ENV{VERSION}/m' src-tauri/Cargo.toml
VERSION="$version" perl -0pi -e 's/(name = "xtractor"\nversion = ")[^"]+/$1$ENV{VERSION}/' src-tauri/Cargo.lock
echo "Xtractor is now version $version. Merge this to main, then run make release."
