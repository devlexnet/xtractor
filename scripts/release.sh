#!/usr/bin/env bash
# Publish the version on main as a GitHub release with Xtractor.zip, the file site/install.sh
# downloads. Runs the checks and builds the app first, and asks before it publishes.
set -euo pipefail

REPO=devlexnet/xtractor
cd "$(dirname "$0")/.."

fail() {
  echo "nothing was released: $1" >&2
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
gh auth status >/dev/null 2>&1 || fail "sign in to GitHub first: gh auth login."
remote_tag="$(git ls-remote --tags origin "refs/tags/$tag")" || fail "GitHub could not be reached."
[[ -z "$remote_tag" ]] || fail "$tag exists already; set a new version with make version V=…"

make check
scripts/package.sh
[[ -z "$(git status --porcelain)" ]] || fail "the build changed files in the repository; commit or undo them."

echo
if [[ "$(gh repo view "$REPO" --json visibility --jq .visibility)" != PUBLIC ]]; then
  echo "$REPO is not public, so the install command will not work for others yet."
fi
read -r -p "Publish Xtractor $version to $REPO? Type $version to go ahead: " answer || true
[[ "${answer:-}" == "$version" ]] || fail "you did not type $version."

gh release create "$tag" src-tauri/target/release/bundle/Xtractor.zip \
  --repo "$REPO" --target "$(git rev-parse HEAD)" --title "Xtractor $version" --generate-notes
