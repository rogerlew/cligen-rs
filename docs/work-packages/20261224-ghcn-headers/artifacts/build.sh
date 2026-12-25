#!/usr/bin/env bash
# Run from cligen-rs with the repaired jimf-cligen532 checkout and a fresh output directory.
set -euo pipefail
source_root=${1:?path to jimf-cligen532}
out=${2:?output directory}
revision=3a88ee67b2648e3dfb48f052a5ecdbdf04d457c9
mkdir -p "$out"
dest="$out/ghcn-intl-2026.12.tar.gz"
test ! -e "$dest"
stage=$(mktemp -d)
trap 'rm -r -- "$stage"' EXIT
git -C "$source_root" archive "$revision" db/GHCN_Intl_Stations db/ghcn_stations.db |
    tar -xf - -C "$stage"
mv "$stage/db/ghcn_stations.db" "$stage/db/GHCN_Intl_Stations/"
tar --sort=name --owner=0 --group=0 --numeric-owner --mode='u=rwX,g=rwX,o=rX' \
    --mtime='2026-12-24 00:00Z' -C "$stage/db/GHCN_Intl_Stations" -cf - . |
    gzip -n > "$dest"
sha256sum "$dest"
stat -c '%s bytes' "$dest"
