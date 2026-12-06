#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p build
stage=$(mktemp -d "$PWD/build/stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
name='Antigravity 账号助手.app'
app="$stage/$name"
res="$app/Contents/Resources"
mkdir -p "$res" "$app/Contents/MacOS"
cp src/Info.plist "$app/Contents/"
cp LICENSE "$res/LICENSE.txt"
cp src/{engine,probe,login_bridge,statusline,ui_language}.py src/assets/menu-mark.svg "$res/"
cp src/assets/{Agy.icns,google-g.png,gemini-color.png,claude-color.png,openai.png} "$res/"
cp THIRD_PARTY_NOTICES.md "$res/"
for lang in en zh-Hans; do mkdir -p "$res/$lang.lproj"; cp "src/$lang.lproj/InfoPlist.strings" "$res/$lang.lproj/"; done
export MACOSX_DEPLOYMENT_TARGET=13.0
xcrun swiftc -O -swift-version 5 -target "$(uname -m)-apple-macosx13.0" -file-prefix-map "$PWD"=. src/main.swift src/Views.swift src/Language.swift -o "$app/Contents/MacOS/AgyDesk"
strip -x "$app/Contents/MacOS/AgyDesk"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
# Replace only this script's generated bundle after the new build passes.
rm -rf "build/$name"
mv "$app" "build/$name"
printf 'Built %s\n' "build/$name"
