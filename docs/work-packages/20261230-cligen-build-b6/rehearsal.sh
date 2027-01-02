#!/bin/bash
# Opt-in destructive tests are confined to a newly created private directory.
# Run at the repository root on APFS with the B5 inputs and store in place.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
base=$PWD/docs/work-packages/20261230-cligen-build-b5/raw
cli=$PWD/research/cligen-build/target/release/cligen-build
mkdir -p "$here/raw"
work=$(mktemp -d "$here/raw/rehearsal.XXXXXXXX")
echo "$work"
store=$work/store
rustc --edition 2024 "$here/clone.rs" -o "$work/clone"
"$work/clone" "$base/build" "$store"
# Recreate each B5 terminal link strictly within the disposable store.
for n in ghcn snotel;do
 id=$(jq -er --arg n "$n" '.[$n].release_id' "$store/current.json")
 key=$(jq -er --arg n "$n" '.[$n].terminal' "$store/current.json")
 [[ $id =~ ^[a-f0-9]{64}$ && $key =~ ^[a-f0-9]{64}$ ]]
 file="releases/$id/climate.duckdb"
 [[ ! "$store/$file" -ef "$base/build/$file" ]]
 data="$store/objects/$key/data"
 if [[ $n == ghcn ]];then db="$data/rain/output/build.duckdb";else db="$data/candidate.duckdb";fi
 cmp "$store/$file" "$db"
 unlink "$store/$file"
 ln "$db" "$store/$file"
done
key=$(jq -er '.ghcn.lineage.intake' "$store/current.json")
[[ $key =~ ^[a-f0-9]{64}$ ]]
for f in "$store/objects/$key/data/weather/"*;do
 cat "$f" > "$f.new";cmp "$f" "$f.new";mv "$f.new" "$f"
done
run() {
 local label=$1
 shift
 /usr/bin/time -l "$cli" "$@" --store "$store" --snapshot "$base/relocated/snapshot.json" \
  --ghcn-kit "$base/kits/ghcn" --snotel-kit "$base/kits/snotel" --rayon-workers 6 --json \
  >"$work/$label.json" 2>"$work/$label.log"
 jq -e '.status=="ok" and .pointer_changed==false' "$work/$label.json" >/dev/null
 cmp "$base/build/current.json" "$store/current.json"
}
stamps() {
 (cd "$store";shasum -a256 current.json objects/*/receipt.json releases/*/receipt.json
 stat -f '%i %m %z %N' releases/*/climate.duckdb)
}
run before build --all
key=$(jq -er '.snotel.lineage.solar' "$store/current.json")
[[ $key =~ ^[a-f0-9]{64}$ ]]
mv "$store/objects/$key/data" "$work/held-solar"
run loss build --network snotel --restore solar
run preview clean --all --intermediates
jq -e '.cleanup.preview_only and (.cleanup.files|length)==22 and .cleanup.bytes==28364364182' "$work/preview.json"
stamps > "$work/before.stat"
du -sk "$store" >"$work/before.size"
run apply clean --all --intermediates --apply "$(jq -er .cleanup.plan_id "$work/preview.json")"
du -sk "$store" >"$work/after.size"
run noop build --all
run restore build --network ghcn --restore intake
run verify verify --all
stamps > "$work/after.stat"
cmp "$work/before.stat" "$work/after.stat"
node "$here/national.mjs" "$work" > "$work/national.json"
