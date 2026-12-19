#!/bin/bash
# Installs Xtractor, or updates it to the newest release:
#
#   curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash
#
# Downloads the app, checks that it is signed by its maker, puts it in Applications and opens it.
# XTRACTOR_URL, XTRACTOR_DIR and XTRACTOR_OPEN=no change where it comes from, where it goes, and
# whether it opens; they are for testing.
set -euo pipefail

fail() {
  echo "Xtractor was not installed: $1" >&2
  exit 1
}

# All of it is one function called on the last line, so a download cut short runs nothing.
main() {
  local url="${XTRACTOR_URL:-https://github.com/devlexnet/xtractor/releases/latest/download/Xtractor.zip}"
  local signer='=anchor apple generic and identifier "net.devlex.xtractor" and certificate leaf[subject.OU] = "AA4BN76SVR"'

  [[ "$(uname -s)" == Darwin ]] || fail "it needs a Mac."
  [[ "$(sysctl -n hw.optional.arm64 2>/dev/null)" == 1 ]] || fail "it needs a Mac with Apple Silicon."
  local macos
  macos="$(sw_vers -productVersion)"
  [[ "${macos%%.*}" -ge 14 ]] || fail "it needs macOS 14 or later, and this is $macos."

  # An account that may not change /Applications has an Applications folder of its own.
  local folder=/Applications
  [[ -w "$folder" ]] || folder="$HOME/Applications"
  folder="${XTRACTOR_DIR:-$folder}"
  mkdir -p "$folder"

  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  echo "Downloading Xtractor"
  curl -fL --progress-bar -o "$work/Xtractor.zip" "$url" || fail "the download did not work. Try again later."
  ditto -x -k "$work/Xtractor.zip" "$work/new" || fail "the download is damaged. Try again."
  local new="$work/new/Xtractor.app"
  codesign --verify --deep --strict -R "$signer" "$new" 2>/dev/null ||
    fail "the app that was downloaded is not signed by its maker."

  if pgrep -x xtractor >/dev/null; then
    pkill -x xtractor || true
    for _ in {1..20}; do pgrep -x xtractor >/dev/null || break; sleep 0.25; done
  fi
  # The old copy is only thrown away once the new one is in place.
  local app="$folder/Xtractor.app"
  if [[ -e "$app" ]]; then mv "$app" "$work/old.app" || fail "the old copy in $folder could not be replaced."; fi
  if ! ditto "$new" "$app"; then
    rm -rf "$app"
    if [[ -e "$work/old.app" ]]; then mv "$work/old.app" "$app"; fi
    fail "it could not be copied to $folder."
  fi

  echo "Installed Xtractor in $folder"
  if [[ "${XTRACTOR_OPEN:-yes}" == yes ]]; then
    open "$app"
    echo "Look for the small viewfinder in the menu bar. The first time, Setup shows you the rest."
  fi
}

main
