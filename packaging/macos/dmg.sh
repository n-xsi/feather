#!/bin/sh
# dmg.sh <file.dmg>. Run bundle.sh first.
set -eu
case "$1" in /*) dmg=$1 ;; *) dmg=$PWD/$1 ;; esac
cd "$(dirname "$0")/../.."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# dmgbuild doesn't need Finder, so this works in CI. Not in target, CI's cache only keeps parts of that
python3 -m venv "$work/tools"
"$work/tools/bin/pip" install --quiet --disable-pip-version-check dmgbuild==1.6.7

# without attributes from Finder and iCloud, they break the signature
ditto --norsrc --noextattr target/release/Feather.app "$work/Feather.app"

rm -f "$dmg"
"$work/tools/bin/dmgbuild" -s packaging/macos/dmg.py -D app="$work/Feather.app" Feather "$dmg"
echo "$dmg"
