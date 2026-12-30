#!/bin/bash
# Independent comparison only. Both weather databases are opened read-only.
set -euo pipefail
current=$(realpath "$1")
old=$(realpath "$2")
[[ $old != *"'"* && $current != "$old" ]]
ids=$(duckdb -readonly -bail -list -noheader "$current" 'SELECT station FROM stations ORDER BY 1')
[[ $(wc -w <<<"$ids") == 1077 && $(grep -Ec '^US[A-Z0-9]{9}$' <<<"$ids") == 1077 ]]
{
 cat <<SQL
ATTACH '$old' AS prior (READ_ONLY);
SET threads=4; SET memory_limit='4GB'; SET max_temp_directory_size='0B';
CREATE TEMP TABLE counts(relation VARCHAR, n BIGINT);
SELECT if(count(*)=1077 AND count(DISTINCT station)=1077,'ok',error('weather station IDs')) FROM stations;
SELECT if(count(*)=1 AND bool_and(inputs_sha256=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources)),
 'ok',error('weather lineage')) FROM identity;
SELECT if(count(*)=1,'ok',error('weather identity')) FROM
 (SELECT * EXCLUDE(inputs_sha256) FROM identity INTERSECT SELECT * EXCLUDE(inputs_sha256) FROM prior.identity);
SQL
 compare() {
    local table=$1 filter=$2
    cat <<SQL
CREATE OR REPLACE TEMP TABLE a AS FROM $table $filter;
CREATE OR REPLACE TEMP TABLE b AS FROM prior.$table $filter;
INSERT INTO counts SELECT '$table',IF(NOT EXISTS((FROM a EXCEPT ALL FROM b) UNION ALL (FROM b EXCEPT ALL FROM a)),
 count(*),error('weather $table differs')) FROM a;
SQL
 }
 for table in stations links sensor_review element_support;do compare "$table" '';done
 for table in daily hourly;do
   size=64
   if [[ $table == hourly ]];then size=4;fi
   echo "SELECT IF((SELECT count(*) FROM $table)=(SELECT count(*) FROM prior.$table),'ok',error('weather row count'));"
   while read -r a b;do
     compare "$table" "WHERE station BETWEEN '$a' AND '$b'"
   done < <(awk -v n="$size" 'NR%n==1{a=$1} NR%n==0{print a,$1} END{if(NR%n)print a,$1}' <<<"$ids")
   echo "SELECT if(sum(n)=(SELECT count(*) FROM $table),'ok',error('missing weather rows')) FROM counts WHERE relation='$table';"
 done
 echo "SELECT relation,sum(n) AS matching_rows FROM counts GROUP BY 1 ORDER BY 1;"
} |duckdb -readonly -list -bail "$current"
