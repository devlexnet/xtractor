#!/usr/bin/env bash
# Drafts the release of the version on main from this Mac, as the Release workflow does on GitHub
# (docs/RELEASING.md): runs the checks, builds and signs Xtractor.zip, and creates a draft GitHub
# Release with the zip, its SHA-256 and the version's CHANGELOG section. The owner publishes the
# draft on GitHub; nothing reaches users before that.
set -euo pipefail

REPO=devlexnet/xtractor
cd "$(dirname "$0")/.."

fail() {
  echo "nothing was drafted: $1" >&2
  exit 1
}

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' src-tauri/Cargo.toml | head -n 1)"
tag="v$version"

[[ "$(git branch --show-current)" == main ]] || fail "switch to main first."
[[ -z "$(git status --porcelain)" ]] || fail "there are changes that are not committed."
git fetch --quiet origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || fail "main is not the same as on GitHub; pull or push first."
for file in package.json src-tauri/tauri.conf.json; do
  grep -q "\"version\": \"$version\"" "$file" || fail "$file has another version than Cargo.toml; run make version V=$version."
done
notes="$(scripts/notes.sh "$version")" || fail "CHANGELOG.md has no dated section for $version; run make version V=$version."
gh auth status >/dev/null 2>&1 || fail "sign in to GitHub first: gh auth login."
existing="$(gh api --paginate "repos/$REPO/releases" --jq '.[].tag_name')" || fail "GitHub could not be reached."
! grep -qxF "$tag" <<< "$existing" || fail "$tag already has a release or a draft."

make check
scripts/package.sh
[[ -z "$(git status --porcelain)" ]] || fail "the build changed files in the repository; commit or undo them."

zip=src-tauri/target/release/bundle/Xtractor.zip
gh release create "$tag" "$zip" "$zip.sha256" --draft \
  --repo "$REPO" --target "$(git rev-parse HEAD)" --title "Xtractor $version" --notes "$notes"
echo "Drafted $tag. Check it on GitHub and publish it there."
