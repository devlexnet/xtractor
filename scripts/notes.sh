#!/usr/bin/env bash
# Prints the release notes for a version: its dated section in CHANGELOG.md, then how to install.
# Fails when CHANGELOG.md has no dated section for it, or says nothing there.
#
#   scripts/notes.sh 0.2.0
set -euo pipefail

version="${1:?give a version, such as 0.2.0}"
cd "$(dirname "$0")/.."

grep -qE "^## \[${version//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" CHANGELOG.md || exit 1
notes="$(awk -v v="$version" '
  index($0, "## [" v "]") == 1 { on = 1; next }
  on && /^## \[/ { exit }
  on && /^\[/ { exit }
  on { print }' CHANGELOG.md)"
[[ -n "${notes//[[:space:]]/}" ]] || exit 1

cat <<EOF
$notes

### Install or update

\`\`\`sh
curl -fsSL https://devlexnet.github.io/xtractor/install.sh | bash
\`\`\`

Xtractor needs macOS 14 or later on Apple Silicon. The command checks that the app is signed with the maker's Developer ID before it installs it. To check the download yourself: \`shasum -a 256 -c Xtractor.zip.sha256\`.
EOF
