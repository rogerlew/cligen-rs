#!/bin/bash
# Private two-station sizing probe. Only the source attachment is a reference.
set -euo pipefail
mkdir "$1"
cd "$1"
for network in ghcn snotel; do
  if [[ $network == ghcn ]];then db=$2;else db=$3;fi
  duckdb -bail -csv "$network.duckdb" <<SQL
SET threads=2;
SET memory_limit='256MB';
SET max_temp_directory_size='512MB';
SET checkpoint_threshold='1GB';
ATTACH '$db' AS ref (READ_ONLY);
CREATE TEMP TABLE targets AS SELECT station FROM ref.stations ORDER BY span_hours DESC,station LIMIT 2;
COPY (FROM ref.hourly SEMI JOIN targets USING(station)) TO '$network.parquet' (FORMAT PARQUET, COMPRESSION ZSTD);
SET enable_profiling='json';
SET profiling_output='$network.profile.json';
CREATE TABLE restored AS FROM '$network.parquet' ORDER BY station,utc_start;
PRAGMA disable_profiling;
SELECT count(*) AS n_hours, string_agg(distinct station,',' order by station) stations FROM restored;
SELECT size as wal_bytes FROM read_blob('$network.duckdb.wal');
CHECKPOINT;
SQL
  wc -c "$network.parquet" "$network.duckdb"
  jq '.system | {peak_buffer_memory,peak_temp_dir_size,total_bytes_spilled}' "$network.profile.json"
done
