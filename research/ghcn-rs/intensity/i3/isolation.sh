#!/bin/bash
# Perturb development answers only in a new scratch directory.
# Invoke from replay.sh after verifying parallel and serial output.
set -euo pipefail
bin=$1
cd "$2"
mkdir isolation
cd isolation
mkdir stage stage/reference
cp ../stage/{events,us}.csv stage/
ln -s ../../stage/hourly stage/hourly
cp ../parallel/neighbors.parquet .
# Reverse each Alaska subhourly profile within its own hour.
# Pass only the two fields used by the development donor reader.
while read -r id; do
  duckdb -bail -csv -c "COPY (SELECT start_hour,
    list_transform(range(len(five)), lambda j: five[12*(j//12)+12-(j%12)]) AS five
    FROM '../stage/reference/$id.parquet' ORDER BY start_hour)
    TO 'stage/reference/$id.parquet' (FORMAT parquet)"
done < <(awk -F, 'NR==FNR{if($3=="AK") a[$1]=1;next} ($1 in a && $9>0){print $1}' stage/us.csv stage/events.csv)
for f in ../stage/reference/*.parquet;do
  if [[ ! -f stage/reference/${f##*/} ]]; then ln -s "../../$f" stage/reference/;fi
done
"$bin" predict stage .
duckdb -bail -csv -c "
WITH changed AS (
 SELECT state,a.summaries<>b.summaries OR a.first<>b.first AS differs
 FROM 'draws.parquet' a JOIN '../parallel/draws.parquet' b USING(key)
 JOIN '../parallel/scores.parquet' c USING(key) WHERE model='multi'
)
SELECT IF(count(*)=31818 AND countif(state='AK')=6019
  AND countif(state='AK' AND differs)=0 AND countif(state!='AK' AND differs)>0,
  'pass',error('Alaska answer isolation')) AS isolation,
  countif(state='AK' AND differs) AS alaska_changed,
  countif(state!='AK' AND differs) AS other_changed FROM changed"
