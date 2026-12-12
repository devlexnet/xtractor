#!/usr/bin/env bash
# Build Xtractor and install it into /Applications, replacing the installed copy, for testing.
#
#   scripts/install.sh              build Xtractor.app, quit the running Xtractor, replace
#                                   /Applications/Xtractor.app and open it
#   scripts/install.sh --no-build   install the last build again
#   scripts/install.sh --no-open    leave it closed afterwards
#
# Each build is signed with the Developer ID Application certificate from the login keychain if
# there is one (not notarized), so macOS keeps the Screen Recording grant across rebuilds. Without
# one, builds are ad-hoc signed and macOS forgets the grant after each build: remove Xtractor and
# add it again in System Settings → Privacy & Security → Screen & System Audio Recording.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILT="$ROOT/src-tauri/target/release/bundle/macos/Xtractor.app"
APP=/Applications/Xtractor.app

build=true
open=true
for arg in "$@"; do
  case $arg in
    --no-build) build=false ;;
    --no-open) open=false ;;
    -h | --help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown option: $arg (try --help)" >&2; exit 1 ;;
  esac
done

# The first Developer ID Application identity in the keychain, if any.
developer_id="$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application: .*\)"$/\1/p' | head -n 1)"

if $build; then
  for tool in cargo pnpm; do
    if ! command -v "$tool" >/dev/null; then
      echo "$tool is missing" >&2
      exit 1
    fi
  done
  cd "$ROOT"
  pnpm install --frozen-lockfile
  if [[ -n "$developer_id" ]]; then
    echo "signing with $developer_id"
    APPLE_SIGNING_IDENTITY="$developer_id" pnpm tauri build --bundles app
  else
    pnpm tauri build --bundles app
  fi
fi

if [[ ! -d "$BUILT" ]]; then
  echo "no build at $BUILT; run without --no-build" >&2
  exit 1
fi

if pgrep -x xtractor >/dev/null; then
  echo "quitting Xtractor"
  pkill -x xtractor || true
  for _ in {1..20}; do pgrep -x xtractor >/dev/null || break; sleep 0.25; done
fi

rm -rf "$APP"
ditto "$BUILT" "$APP"
echo "installed $APP"

if $open; then
  open "$APP"
fi
