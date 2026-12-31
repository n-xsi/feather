#!/bin/sh
# Puts target/release/Feather.app (see bundle.sh) in a disk image: dmg.sh <file.dmg>
set -eu
case "$1" in /*) dmg=$1 ;; *) dmg=$PWD/$1 ;; esac
cd "$(dirname "$0")/../.."

# dmgbuild lays the window out without needing Finder, so this works in CI too.
version=1.6.7
tools=target/dmgbuild-$version
if [ ! -x "$tools/bin/dmgbuild" ]; then
    python3 -m venv "$tools"
    "$tools/bin/pip" install --quiet --disable-pip-version-check "dmgbuild==$version"
fi
# A copy without what Finder and iCloud leave on files, which would spoil the signature.
copy=$(mktemp -d)
trap 'rm -rf "$copy"' EXIT
ditto --norsrc --noextattr target/release/Feather.app "$copy/Feather.app"

rm -f "$dmg"
"$tools/bin/dmgbuild" -s packaging/macos/dmg.py -D app="$copy/Feather.app" Feather "$dmg"
echo "$dmg"
