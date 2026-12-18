#!/usr/bin/env bash
# Build Xtractor.app, sign it and pack it as Xtractor.zip, the file site/install.sh downloads from
# the newest release. Publishes nothing: the last line printed is the command that does.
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

codesign --verify --deep --strict "$BUILT"
rm -f "$ZIP"
ditto -c -k --keepParent "$BUILT" "$ZIP"
version="$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$BUILT/Contents/Info.plist")"
echo "packed $ZIP"
echo "to publish: gh release create v$version '$ZIP' --repo devlexnet/xtractor --title 'Xtractor $version' --generate-notes"
