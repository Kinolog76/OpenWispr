#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "Usage: bash packaging/macos/bundle.sh <arm64-binary> <x86_64-binary>" >&2
  exit 2
fi

version="$(sed -nE 's/^version = "([^"]+)"/\1/p' Cargo.toml | head -n 1)"
bundle="dist/macos/OpenWispr.app"
mkdir -p "$bundle/Contents/MacOS"
sed "s/__VERSION__/$version/g" packaging/macos/Info.plist > "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"

lipo -create "$1" "$2" -output "$bundle/Contents/MacOS/OpenWispr"
lipo "$bundle/Contents/MacOS/OpenWispr" -verify_arch arm64 x86_64
chmod +x "$bundle/Contents/MacOS/OpenWispr"
codesign --force --sign - "$bundle"
codesign --verify --strict --verbose "$bundle"

cd dist/macos
ditto -c -k --keepParent OpenWispr.app OpenWispr-macOS.zip
shasum -a 256 OpenWispr-macOS.zip > SHA256SUMS-macOS.txt
