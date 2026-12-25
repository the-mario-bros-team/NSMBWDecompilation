# pack.sh <folder>: puts the universal package's files there (source only: no game code, no game files, no saves)
set -e
out=$1; pack=$(cd "$(dirname "$0")" && pwd); src=$pack/../..
rm -rf "$out/source" "$out/data"; mkdir -p "$out/source" "$out/data"
cd $src
git ls-files -co --exclude-standard -- Cargo.toml Cargo.lock rust-toolchain.toml LICENSE .cargo crates src scripts/phase3-sdk-e1*.txt \
  | grep -v '^crates/game-recomp/gen/' | tar cf - -T - | tar xf - -C "$out/source"
cp $pack/Play.cmd $pack/play.ps1 $pack/README.txt "$out/"
cp $pack/pipelines.keys "$out/data/"
echo "$(git rev-parse --short HEAD)-$(git diff HEAD | sha1sum | cut -c1-10)" > "$out/VERSION"
echo "$(find "$out/source" -type f | wc -l) source files, $(du -sh "$out/source" | cut -f1)"
ls "$out/source/crates/game-recomp"
