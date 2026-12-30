#!/bin/bash
# Independent B0 comparison. Run at the repository root, after construction.
set -euo pipefail
receipt=$1
store=$(realpath "$2")
mkdir "$3"
report=$(realpath "$3")
reference=$(realpath "$4")
audit=research/ghcn-rs/build-audit
b0=docs/work-packages/20261230-cligen-build-b0/artifacts
[[ $(duckdb -no-agent -version | awk '{print $1,$NF}') == 'v2.0.1 8d78114e90' ]]
file=$(jq -er 'select(.status=="ok" and .candidate.schema=="snotel-climate-v3")|.candidate.path' "$receipt")
[[ $file =~ ^objects/[0-9a-f]{64}/data/candidate\.duckdb$ ]]
db=$store/$file
[[ $(realpath "$db") == "$db" && ! "$db" -ef "$reference" && $reference != *"'"* ]]
# B0 signatures and the reference database are independent of the builder.
check_files() {
  echo "$(jq -er .networks.snotel.artifact.sha256 "$b0/baseline.json")  $reference" |shasum -a256 -c -
  shasum -a256 "$db" |cut -d' ' -f1 >"$report/candidate.sha256"
  test "$(cat "$report/candidate.sha256")" = "$(jq -er .candidate.sha256 "$receipt")"
}
check_files &
digest=$!
node "$audit/hourly.mjs" "$db" "$report/snotel.csv" &
hours=$!
node "$audit/tables.mjs" "$db" "$report/snotel.json" &
tables=$!
status=0
for pid in "$digest" "$hours" "$tables";do wait "$pid" || status=1;done
[[ $status == 0 ]]
duckdb -readonly -bail -json "$db" >"$report/controls.json" <<SQL
ATTACH '$reference' AS baseline (READ_ONLY);
SELECT count(*) AS porter_days,count(p1) AS controls,countif(abs(p1-prior_mm)>1e-7)::BIGINT AS prior_conflicts,
 countif(abs(p1-final_mm)>1e-7)::BIGINT AS unresolved,
 NOT EXISTS ((FROM porter_daily EXCEPT ALL FROM baseline.porter_daily)
 UNION ALL (FROM baseline.porter_daily EXCEPT ALL FROM porter_daily)) AS exact_porter,
 (SELECT count(*) FROM stations WHERE mx30_method='I7' AND climate_class='Dsb') AS dsb,
 (SELECT count(*) FROM stations WHERE mx30_method='Fullhart') AS fullhart,
 (SELECT count(*) FROM stations WHERE first_t<>lo OR stop_t<>stop) AS clipped,
 (SELECT first_local::VARCHAR FROM stations WHERE station='1005:CO:SNTL') AS first_local
 FROM porter_daily;
SQL
node research/cligen-build/snotel/compare.mjs "$b0" "$report" "$receipt"
