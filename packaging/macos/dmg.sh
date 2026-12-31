#!/bin/sh
# Puts target/release/Feather.app (see bundle.sh) in a disk image: dmg.sh <file.dmg>
set -eu
case "$1" in /*) dmg=$1 ;; *) dmg=$PWD/$1 ;; esac
cd "$(dirname "$0")/../.."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# dmgbuild lays the window out without needing Finder, so this works in CI too. It isn't kept in
# target: CI's cache keeps only parts of what's there, and it can't be installed over those.
python3 -m venv "$work/tools"
"$work/tools/bin/pip" install --quiet --disable-pip-version-check dmgbuild==1.6.7

# A copy without what Finder and iCloud leave on files, which would spoil the signature.
ditto --norsrc --noextattr target/release/Feather.app "$work/Feather.app"

rm -f "$dmg"
"$work/tools/bin/dmgbuild" -s packaging/macos/dmg.py -D app="$work/Feather.app" Feather "$dmg"
echo "$dmg"
