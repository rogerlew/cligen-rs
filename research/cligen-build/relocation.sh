#!/bin/bash
# macOS integration test. Run from the checkout root. The fresh proof directory
# must sit outside docs/work-packages, which is denied to the relocated reader.
set -euo pipefail
snapshot=$1
proof=$2
repo=$PWD
exe=$repo/research/cligen-build/target/release/cligen-snapshot
mkdir "$proof"
cp "${CLIGEN_BUILD_DUCKDB:-$(command -v duckdb)}" "$proof/duckdb"
export CLIGEN_BUILD_DUCKDB="$proof/duckdb"
sandbox-exec -p '(version 1) (allow default) (deny network*)' "$exe" sample \
  --snapshot "$snapshot" --output "$proof/first" > "$proof/sample.json"
id=$(jq -er .snapshot_id "$proof/sample.json")
cp -R "$proof/first" "$proof/second"
cd "$proof"
profile="(version 1) (allow default) (deny network*) (deny file-read* (subpath \"$repo/docs/work-packages\"))"
check() {
  sandbox-exec -p "$profile" "$exe" verify --snapshot "$1/snapshot.json" --expect "$id" --threads "$2"
}
check first 1 > first.json
profile="$profile (deny file-read* (subpath \"$PWD/first\"))"
check second 4 > second.json
diff <(jq -S 'del(.elapsed_ms)' first.json) <(jq -S 'del(.elapsed_ms)' second.json)
side=data/ghcn.era/grid/438_98.json
mv "second/$side" held.json
if check second 2 > missing.json 2> missing.log; then exit 1;fi
grep -Fq 'restore 1 file(s)' missing.log
grep -Fq "$side expected" missing.log
mv held.json "second/$side"
check second 2 > restored.json
diff <(jq -S 'del(.elapsed_ms)' second.json) <(jq -S 'del(.elapsed_ms)' restored.json)
jq -n --slurpfile a first.json --slurpfile b second.json --rawfile error missing.log \
  '{network_disabled:true, historical_inputs_denied:true, original_sample_denied_on_second:true,
    first:$a[0],second:$b[0],missing:$error,restored:true}'
