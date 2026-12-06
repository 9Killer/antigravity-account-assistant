#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/build.sh
name='Antigravity 账号助手.app'
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "build/$name/Contents/Info.plist")
zip="AgyDesk-$version-$(uname -m).zip"
# zip reads only this clean bundle. -X omits extended file attributes.
(cd build && rm -f "$zip" && /usr/bin/zip -Xqr "$zip" "$name")
(cd build && shasum -a 256 "$zip" > "$zip.sha256")
printf '%s\n' "build/$zip" "build/$zip.sha256"
