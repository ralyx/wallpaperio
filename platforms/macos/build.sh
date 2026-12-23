#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
app=target/Wallpaperio.app
mkdir -p "$app/Contents/MacOS"
cp platforms/macos/Info.plist "$app/Contents/"
version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
for arch in arm64 x86_64; do
    xcrun swiftc -swift-version 5 -O -target "$arch-apple-macosx12.0" platforms/macos/main.swift -o "target/player-$arch"
done
lipo -create target/player-arm64 target/player-x86_64 -output "$app/Contents/MacOS/Wallpaperio"
lipo -verify_arch arm64 x86_64 "$app/Contents/MacOS/Wallpaperio"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" target/Wallpaperio-macOS.zip
