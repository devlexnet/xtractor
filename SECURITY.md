# Security

Xtractor takes pictures of the screen, so it runs with macOS's Screen Recording permission. Please treat problems in that area seriously and report them privately.

## Reporting a vulnerability

Use GitHub's private reporting: on the repository's **Security** tab, choose **Report a vulnerability**. Please don't open a public issue.

Include what you found, how to reproduce it, and the Xtractor and macOS versions. You should get a reply within a week. Once a fix is released, the advisory is published with credit to you, unless you'd rather stay anonymous.

## Supported versions

Only the latest release gets fixes.

## What Xtractor does with your data

- Text is read on your Mac by macOS's own text recognition. Neither the picture nor the text is sent anywhere.
- The picture of the Region is written to a private temporary file for a moment and deleted as soon as it has been read; one left by a crash is deleted at the next launch.
- Extracted Text goes to the clipboard, or, with Open, to a text file in the system's temporary folder (which macOS clears after 3 days) or in a folder you choose.
- Settings are stored in `~/Library/Application Support/net.devlex.xtractor/settings.json`.
- The log (`~/Library/Logs/net.devlex.xtractor/Xtractor.log`) holds how each Capture ended and how long it took, never the text that was read.
- The only network request is the update check, and only if you turn on Check for updates: once a day it asks GitHub which release is the newest, and sends nothing about you.

## Releases

- Releases are signed with the maintainer's Developer ID (team `AA4BN76SVR`). The install command and the in-app update refuse an app without that signature.
- Each release carries the zip's SHA-256, and releases built in this public repository carry a GitHub build attestation: `gh attestation verify Xtractor.zip -R devlexnet/xtractor`.
- Download Xtractor only from this repository's Releases, or with the install command on the website.
