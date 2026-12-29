#!/bin/bash
# Inspect a live acquisition without claiming that the unprocessed queue is complete.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$1"
mkdir -p audit
shasum -a256 -c catalog.sha256 >audit/catalog.check
duckdb -list <"$src/status.sql"
if [[ -n ${2:-} ]];then
 # Verify original and packed hashes for every complete request in the snapshot.
 exe=$2
 for path in raw-json parquet;do
   [[ -L audit/$path ]] || ln -s "../$path" audit/
 done
 duckdb -list -bail <<'SQL'
COPY (SELECT concat_ws(' ',job,station,duration,y,z,elements)
 FROM read_csv('queue',header=false,delim=' ',columns={job:'VARCHAR',station:'VARCHAR',
 duration:'VARCHAR',y:'INTEGER',z:'INTEGER',elements:'VARCHAR'})
 ANTI JOIN 'audit/remaining.parquet' USING(job) ORDER BY job) TO 'audit/queue' (HEADER false, QUOTE '');
SQL
 (cd audit;POLARS_MAX_THREADS=1 "$exe" verify)
fi
