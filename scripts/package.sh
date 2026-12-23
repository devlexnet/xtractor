#!/usr/bin/env bash
# Build Xtractor.app, sign it and pack it as Xtractor.zip, the file site/install.sh downloads from
# the newest release. Publishes nothing; scripts/release.sh does.
#
#   scripts/package.sh              build and pack
#   scripts/package.sh --no-build   pack the last build again
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILT="$ROOT/src-tauri/target/release/bundle/macos/Xtractor.app"
ZIP="$ROOT/src-tauri/target/release/bundle/Xtractor.zip"

case "${1:-}" in
  "")
    developer_id="$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application: .*\)"$/\1/p' | head -n 1)"
    if [[ -z "$developer_id" ]]; then
      echo "a release needs a Developer ID Application certificate in the keychain" >&2
      exit 1
    fi
    cd "$ROOT"
    pnpm install --frozen-lockfile
    APPLE_SIGNING_IDENTITY="$developer_id" pnpm tauri build --bundles app
    ;;
  --no-build) ;;
  *) sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac

# The same test as in site/install.sh, which would refuse anything else.
signer='=anchor apple generic and identifier "net.devlex.xtractor" and certificate leaf[subject.OU] = "AA4BN76SVR"'
codesign --verify --deep --strict -R "$signer" "$BUILT"
rm -f "$ZIP" "$ZIP.sha256"
ditto -c -k --keepParent "$BUILT" "$ZIP"
(cd "$(dirname "$ZIP")" && shasum -a 256 Xtractor.zip > Xtractor.zip.sha256)
# For the Release workflow.
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then echo "zip=$ZIP" >> "$GITHUB_OUTPUT"; fi
echo "packed $ZIP"
