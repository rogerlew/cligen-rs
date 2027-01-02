#!/bin/bash
# Independent verification. Only this step may open the historical release.
# From the repository root, give the candidate, empty report location and reference.
set -euo pipefail
db=$(realpath "$1")
mkdir "$2"
out=$(realpath "$2")
ref=$(realpath "$3")
g=$PWD/research/ghcn-rs
b0=$PWD/docs/work-packages/20261230-cligen-build-b0/artifacts
storms=$PWD/docs/work-packages/20261230-ghcn-climate/artifacts/estimated-extremes.csv
[[ $(duckdb -no-agent -version | awk '{print $1,$NF}') == 'v2.0.1 8d78114e90' ]]
[[ $ref != "$db" && $ref != *"'"* && $storms != *"'"* ]]
echo "$(jq -er .networks.ghcn.artifact.sha256 "$b0/baseline.json")  $ref" |shasum -a256 -c -
shasum -a256 "$db" | cut -d' ' -f1 > "$out/candidate.sha256"
node "$g/build-audit/hourly.mjs" "$db" "$out/ghcn.csv" &
child=$!
node "$g/build-audit/tables.mjs" "$db" "$out/ghcn.json" || { wait "$child"; exit 1; }
wait "$child"
(
 cd "$out"
 sed -n '/^COPY (SELECT e.station,e.local_date/,$p' "$g/station-rain-rebuild/check.sql" |
 sed -e "s|../../20261230-ghcn-climate/artifacts/estimated-extremes.csv|$storms|" -e "s|../artifacts/storm-hours.csv|storm-hours.csv|g" |
 duckdb -readonly -bail -list "$db" > storm.log
 duckdb -readonly -bail -list "$db" <<SQL
ATTACH '$ref' AS old (READ_ONLY);
SELECT IF(count(*)=39965 AND count(DISTINCT source)=count(*) AND count(sha256)=count(*),
 'ok',error('missing or duplicate provenance')) FROM sources;
SELECT IF(count(*)=1 AND bool_and(inputs_sha256=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources)),
 'ok',error('wrong candidate identity')) FROM identity;
SELECT IF((FROM (SELECT * EXCLUDE(inputs_sha256) FROM identity INTERSECT SELECT * EXCLUDE(inputs_sha256) FROM old.identity) SELECT count(*))=1,
 'ok',error('identity schema or scope changed'));
COPY (SELECT coalesce(a.source,b.source) source_name, a.station AS candidate_station,b.station AS old_station,
 a.sha256 AS candidate_hash,b.sha256 AS old_hash FROM sources a FULL JOIN old.sources b USING(source)
 WHERE a.station IS DISTINCT FROM b.station OR a.sha256 IS DISTINCT FROM b.sha256
 ORDER BY source_name) TO 'provenance.csv' (HEADER);
COPY (SELECT inputs_sha256 FROM identity UNION ALL SELECT inputs_sha256 FROM old.identity) TO 'identities.csv' (HEADER);
SQL
)
node research/cligen-build/ghcn/compare.mjs "$b0" "$out"
