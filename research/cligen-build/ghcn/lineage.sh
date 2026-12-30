#!/bin/bash
# Additional, explicit lineage audit after strict B0 comparison. Reads historical
# inputs only for verification. Never rewrite a candidate or reference digest.
set -euo pipefail
build=$(realpath "$1")
kit=$(realpath "$2")
report=$3
legacy=$(realpath "$4")
root=$(realpath "$5")
audit=$PWD/research/ghcn-rs/station-rain-rebuild/validation.sql
storms=$PWD/docs/work-packages/20261230-ghcn-climate/artifacts/estimated-extremes.csv
expected=$PWD/docs/work-packages/20261230-ghcn-rain-rebuild/artifacts
driver=$PWD/research/cligen-build/ghcn
# Resolve against verified receipts rather than finding an arbitrary stage.
stage() {
  local key
  key=$(jq -er --arg name "$1" '.stages[]|select(.stage==$name and .state!="pending")|.key' "$build")
  [[ $key =~ ^[0-9a-f]{64}$ ]]
  echo "$root/objects/$key/data"
}
vectors=$(stage vectors)/weather
weather=$(stage publish)/weather/output/weather.duckdb
candidate=$(stage archive)/rain/output/build.duckdb
compare_materialized() {
  local logs=$1
  bash "$driver/compare-vectors.sh" "$vectors" "$legacy" >"$logs/vectors.log"
  bash "$driver/weather-audit.sh" "$weather" "$legacy/output/weather.duckdb" >"$logs/weather.log"
  grep -qx '161220270' "$logs/vectors.log"
  grep -qx 'hourly|213529709' "$logs/weather.log"
  grep -qx 'daily|8898006' "$logs/weather.log"
}
# With a reference argument the independent audits can overlap after construction.
if [[ $# == 6 ]];then
  test ! -e "$report"
  logs=$(mktemp -d "$report.audit.XXXXXXXX")
  bash "$driver/verify.sh" "$candidate" "$report" "$6" &
  strict=$!
  compare_materialized "$logs" &
  physical=$!
  wait "$physical" || { wait "$strict" || true; exit 1; }
  status=0
  wait "$strict" || status=$?
  [[ $status == 6 || $status == 0 ]] || exit "$status"
  mv "$logs"/{vectors,weather}.log "$report/"
  rmdir "$logs"
  if [[ $status == 0 ]];then echo "Exact B0 match";exit 0;fi
else
  compare_materialized "$report"
fi
test "$(jq -er '.candidate.sha256' "$build")" = "$(cat "$report/candidate.sha256")"
test "$(jq -er .candidate_sha256 "$report/comparison.json")" = "$(cat "$report/candidate.sha256")"
test "$(jq -er .provenance_report_sha256 "$report/comparison.json")" = "$(shasum -a256 "$report/provenance.csv" |cut -d" " -f1)"
test "$(jq -er '.candidate.path' "$build")" = "${candidate#"$root"/}"
jq -e '.differences==["identity","sources"] and .differingStations==[] and .station_signatures.count==1077' "$report/comparison.json" >/dev/null
# Keep the whole list before starting the slow digest reads. The macOS
# system Bash can interrupt a blocked pipe write when a child exits.
checks=$(mktemp "$report/checks.XXXXXXXX")
trap 'rm -f "$checks"' EXIT
rows=0
{
 read -r header
 [[ $header == source_name,candidate_station,old_station,candidate_hash,old_hash ]]
 while IFS=, read -r name station previous current old;do
   [[ -z $station && -z $previous && $current =~ ^[0-9a-f]{64}$ && $old =~ ^[0-9a-f]{64}$ ]]
   case "$name" in
    vectors/station=*/data_0.parquet)
       [[ $name =~ ^vectors/station=US[A-Z0-9]{9}/data_0.parquet$ ]]
       echo "$current  $vectors/$name"
       echo "$old  $legacy/$name" ;;
    climate/weather.duckdb)
       echo "$current  $weather"
       echo "$old  $legacy/output/weather.duckdb" ;;
    station-expanded/bind.sh|climate/station-rain-rebuild/bind.sh)
       [[ $(git show "3823f2c2:research/ghcn-rs/${name#climate/}" | shasum -a256 | cut -d" " -f1) == "$old" ]]
       case "$name" in
         station-expanded/bind.sh) [[ $current == ec25d922f6d404135f261bb2c774aeafcb8df15a430e8ec8ffeebe8a0a5ea216 ]] ;;
         climate/station-rain-rebuild/bind.sh) [[ $current == 24115654c4b3cf8a536dfeb4fbaee8460c0174cf451026f9ac121d94c319f257 ]] ;;
       esac
       echo "$current  $kit/recipes/${name#climate/}" ;;
    *) echo "Unexpected source difference $name" >&2;exit 1 ;;
   esac
   rows=$((rows+1))
 done
} < "$report/provenance.csv" > "$checks"
test "$rows" = "$(jq -er .provenance_changes "$report/comparison.json")"
shasum -a256 -c --quiet "$checks"
# Check the v3 alignment veto against the same held-out storm dates as v4.
controls=$(stage controls)/rain
ingestion=$(stage ingest)/rain
(
 cd "$report"
 [[ $controls != *"'"* && $ingestion != *"'"* && $storms != *"'"* ]]
 sed -e "s|../../20261230-ghcn-climate/artifacts/estimated-extremes.csv|$storms|" \
     -e "s|[.][.]/artifacts/||g" -e "s|'ingested/|'$ingestion/ingested/|g" \
     -e "s|'sites.csv'|'$controls/sites.csv'|g" -e "s|'daily.parquet'|'$controls/daily.parquet'|g" \
     -e "s|'baseline/|'$controls/baseline/|g" "$audit" |duckdb -bail -list :memory:
 for name in actions check-days;do cmp "$name.csv" "$expected/$name.csv";done
)
echo "Regenerated lineage and control diagnostics verified. Historical physical digests differ."
