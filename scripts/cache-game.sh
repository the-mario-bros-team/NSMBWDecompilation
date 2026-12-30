#!/usr/bin/env bash
# Run from the Linux install directory. Only an explicit refresh reads ./game.
set -euo pipefail
umask 077
dest=cache/local-game

fail() { printf '%s\n' "$1" >&2; exit 1; }

usable() {
    [[ -d "$1/files" && -s "$1/sys/boot.bin" && -s "$1/sys/main.dol" &&
       -s "$1/sys/fst.bin" && -s "$1/sys/bi2.bin" && -s "$1/sys/apploader.img" ]]
}

managed() {
    [[ -d "$dest" && ! -L "$dest" && -f "$dest/.complete" && ! -L "$dest/.complete" &&
       $(<"$dest/.complete") == nsmbw-local-v1 ]]
}

[[ ! -L cache ]] || fail "Expected a local cache directory."
case "${1:-}" in
    --path)
        if [[ ${NSMBW_GAME_CACHE:-1} != 0 ]] && managed && usable "$dest/data"; then
            printf '%s\n' "$dest/data"
        else
            printf '%s\n' game
        fi
        exit 0 ;;
    --refresh) ;;
    *) fail "Usage: cache-game.sh --refresh | --path" ;;
esac

mkdir -p cache
exec 9<cache
flock -n 9 || fail "Close the game or wait for the current refresh to finish."
if [[ -e "$dest" || -L "$dest" ]]; then
    managed || fail "Refusing to replace an unmanaged cache."
fi
usable game || fail "Expected an extracted disc at ./game."
source_dir=$(realpath -e game)
cache_dir=$(realpath -e cache)
[[ "$cache_dir/" != "$source_dir/"* && "$source_dir/" != "$cache_dir/"* ]] ||
    fail "The source and cache must be separate."
special=$(find -H game -mindepth 1 ! -type f ! -type d -print -quit)
[[ -z "$special" ]] || fail "The extracted disc contains links or special files."

stage=$(mktemp -d cache/.game-XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
mkdir "$stage/data"
cp -R --no-dereference -- game/. "$stage/data/"
usable "$stage/data" || fail "Incomplete copy."
diff -qr --no-dereference -- game/ "$stage/data/"
printf '%s\n' nsmbw-local-v1 >"$stage/.complete"
# Rename on the same filesystem. After an exchange the trap removes the old copy.
if [[ -d "$dest" ]]; then
    mv -T --exchange --no-copy -- "$stage" "$dest"
else
    mv -T --no-clobber -- "$stage" "$dest"
    [[ ! -d "$stage" ]] || fail "The cache destination changed during refresh."
fi
printf 'Verified local copy in %s/data\n' "$dest"
