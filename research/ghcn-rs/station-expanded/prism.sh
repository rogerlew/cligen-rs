#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")/../station-reconstruction" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-multivariate/raw
mkdir -p batches/reuse.stage/prism
ln -sfn "$PWD/national/prism/grid.parquet" batches/reuse.stage/prism/grid.parquet
ln -sfn "$PWD/national/tail.parquet" batches/reuse.stage/tail.parquet
awk -F, 'NR==FNR{a[$1]=1;next}FNR>1&& !($1 in a)&&$5!="AK"&&$5!="HI"' national/sites.csv sites.csv | split -l 47 - batches/set-
export src
printf '%s\n' batches/set-??|xargs -P 5 -n1 bash -ec '
 f=$0
 dir=$f.stage
 mkdir -p "$dir/prism"
 { head -1 sites.csv;cat "$f"; } > "$dir/sites.csv"
 n=$(awk "END{print NR}" "$f")
 sed -e "s/493110/$((10958*n))/g;s/=45$/=$n/;s/=360/=$((8*n))/" "$src/pack-prism.sh" >"$dir/pack.sh"
 bash "$src/prism.sh" "$dir/prism"
 bash "$dir/pack.sh" "$dir/prism"
 bash "$src/tail.sh" "$dir"
 echo "$f ready"'
duckdb -list -bail <<'SQL'
SET threads=1;
COPY (SELECT * FROM 'batches/*.stage/prism/grid.parquet' ORDER BY station) TO 'prism/grid.parquet' (FORMAT parquet,compression zstd);
COPY (SELECT * FROM 'batches/*.stage/tail.parquet' ORDER BY station) TO 'tail.parquet' (FORMAT parquet,compression zstd);
SELECT if(count(*)=1012 AND count(DISTINCT station)=1012 AND sum(len(p.lo))=1012*10958,'pass',error('PRISM')) FROM 'prism/grid.parquet' p JOIN 'tail.parquet' t USING(station);
SQL
bash "$src/../station-expanded/prism-meta.sh"
