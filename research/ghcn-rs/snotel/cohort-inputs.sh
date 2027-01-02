#!/bin/bash
# Fetch the reporting-day mass controls for the rest of the development window.
set -euo pipefail
cd "$1"
mkdir -p cohort/{pilot,tail,parquet/HOURLY,controls/parquet/DAILY,days}
for name in era grid;do [[ -L cohort/$name ]] || ln -s "../$name" cohort/;done
for f in tail/sites-*.json;do [[ -L cohort/$f ]] || ln -s "../../$f" "cohort/$f";done
for f in controls/parquet/DAILY/*.parquet;do
 [[ -L cohort/$f ]] || ln -s "../../../../$f" "cohort/$f"
done
while read -r id; do
 key=${id//:/_}_HOURLY_1_0_2019_2021
 f=parquet/HOURLY/$key.parquet
 if [[ -s $f ]];then p=$f;else p=partial/$key/$f;fi
 test -s "$p"
 if [[ ! -L cohort/$f || $(readlink "cohort/$f") != "../../../$p" ]];then
   ln -sf "../../../$p" "cohort/$f"
 fi
done <era/panel
export LC_ALL=C
sort era/panel >cohort/pilot/ids
comm -23 cohort/pilot/ids pilot/ids |split -l 16 - cohort/days/group-
cd cohort
export api=https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1
printf '%s\n' days/group-?? |xargs -P3 -n1 bash -ec '
 ids=$(paste -sd, "$0")
 for freq in HOURLY DAILY;do
 if [[ $freq == HOURLY ]];then
  f=tail/${0#days/}.json
  params="elements=PREC,PRCP,RHUMV,WSPDV,WDIRV&beginDate=2022-01-01%2000:00&endDate=2022-01-01%2000:00"
 else
  f=$0.json
  params="elements=PREC,PRCP&beginDate=2019-01-01&endDate=2021-12-31"
 fi
 [[ ! -s $f ]] || continue
 curl -fsSL --max-time 150 --retry 3 "$api/data?stationTriplets=$ids&duration=$freq&$params&periodRef=END&returnFlags=true&returnSuspectData=true&returnOriginalValues=true" -o "$f.tmp"
 jq -e "type==\"array\"" "$f.tmp" >/dev/null
 mv "$f.tmp" "$f"
 done'
duckdb -list -bail <<'SQL'
COPY (SELECT stationTriplet AS station,x.stationElement.elementCode||'::1' AS element,
 date_diff('hour',TIMESTAMP '1970-01-01',v.date::TIMESTAMP)::INT AS period,v.value::DOUBLE AS value,
 v.qcFlag AS qc,v.qaFlag AS qa,v.origValue::DOUBLE AS original,v.origQcFlag AS original_qc,NULL::VARCHAR AS collection_date
 FROM (SELECT stationTriplet,x,unnest(x.values) AS v FROM
 (SELECT stationTriplet,unnest(data) AS x FROM read_json_auto('days/*.json',union_by_name=true)))
 WHERE x.stationElement.ordinal=1 AND x.stationElement.durationName='DAILY'
 ORDER BY station,element,period)
 TO 'controls/parquet/DAILY/network.parquet' (FORMAT parquet,compression zstd);
SQL
