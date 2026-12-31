#!/bin/sh
# Puts the release build in an app: target/release/Feather.app. Run `cargo build --release` first.
set -eu
cd "$(dirname "$0")/../.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=target/release/Feather.app

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/licenses"
sed "s/@VERSION@/$version/" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp target/release/feather "$app/Contents/MacOS/Feather"
cp assets/macos/icon.icns "$app/Contents/Resources/"
cp LICENSE assets/fonts/LICENSE-*.txt assets/linux/LICENSE-*.txt "$app/Contents/Resources/licenses/"

# Notes that Finder and iCloud leave on files would spoil the signature.
xattr -cr "$app"

# Macs with Apple silicon only run signed programs. "-" signs without a developer's certificate.
codesign --force --sign "${CODESIGN_IDENTITY:--}" "$app"
echo "$app"
