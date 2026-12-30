#!/bin/bash
# Independent of the builder. Use the unmodified B0 references and the
# separately reviewed B3 provenance and B4 serial-reduction checks.
# Arguments: network, build JSON, store, kit, new report dir, B0 reference,
# then historical weather root (GHCN) or a serial scratch DB (SNOTEL).
set -euo pipefail
name=$1
build=$(realpath "$2")
store=$(realpath "$3")
kit=$(realpath "$4")
dir=$5
ref=$(realpath "$6")
src=research/cligen-build
export PATH="$kit/tools:$PATH"
test ! -e "$dir"
test ! -L "$dir"
jq -e --arg name "$name" '.status=="ok" and .networks==[$name]' "$build" >/dev/null
case "$name" in
 ghcn)
  bash "$src/ghcn/lineage.sh" "$build" "$kit" "$dir" "$7" "$store" "$ref"
  ;;
 snotel)
  status=0
  bash "$src/snotel/verify.sh" "$build" "$store" "$dir" "$ref" || status=$?
  if [[ $status == 6 ]]; then
   test -f "$7.json" || bash "$src/snotel/reference.sh" "$ref" "$7"
   node "$src/snotel/reductions.mjs" "$dir" "$store/$(jq -er .candidate.path "$build")" "$ref" "$7"
   jq -e '.exact_reaggregation' "$dir/reductions.json" >/dev/null
  elif [[ $status != 0 ]]; then exit "$status"; fi
  ;;
 *) exit 2 ;;
esac
# Make completion distinguishable from an interrupted audit that wrote a
# strict discrepancy but never finished the supplemental checks.
shasum -a256 "$dir/comparison.json" | cut -d' ' -f1 >"$dir/checked.sha256"
