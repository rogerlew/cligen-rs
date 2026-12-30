#!/bin/bash
# Optional independent migration audit only. Compare exact typed multisets in
# small buckets, never expose the historical vectors to the constructor.
set -euo pipefail
cd "$1"
{
 echo "SET threads=4; SET memory_limit='4GB'; SET max_temp_directory_size='0B';"
 echo "CREATE TEMP TABLE audited(n BIGINT);"
 files=(vectors/station=*/data_0.parquet)
 [[ ${#files[@]} == 935 ]]
 for ((j=0;j<935;j+=16));do
    parts=$(printf "'%s'," "${files[@]:j:16}")
    echo "SET VARIABLE parts=[$parts];"
    cat <<SQL
CREATE OR REPLACE TEMP TABLE a AS FROM read_parquet(getvariable('parts'));
CREATE OR REPLACE TEMP TABLE b AS FROM read_parquet(list_transform(getvariable('parts'),lambda x:'$2/'||x));
INSERT INTO audited SELECT IF(NOT EXISTS((FROM a EXCEPT ALL FROM b) UNION ALL (FROM b EXCEPT ALL FROM a)),count(*),error('vector mismatch batch $j')) FROM a;
SQL
 done
 echo "SELECT IF(sum(n)=161220270,sum(n),error('vector population')) AS exact_pairs FROM audited;"
} |duckdb -bail -list :memory:
