#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")/../station-reconstruction" && pwd)
cd "$1"
mkdir -p batches prism
if [[ -s $2/prism/grid.parquet && -s $2/tail.parquet && -s $2/sites.csv ]];then
awk -F, 'NR==FNR{a[$1]=1;next}FNR>1&& !($1 in a)&&$5!="AK"&&$5!="HI"' "$2/sites.csv" sites.csv | split -l 47 - batches/set-
mkdir -p batches/reuse.stage/prism
[[ -s batches/reuse.stage/prism/grid.parquet ]] || ln -s "$2/prism/grid.parquet" batches/reuse.stage/prism/
[[ -s batches/reuse.stage/tail.parquet ]] || ln -s "$2/tail.parquet" batches/reuse.stage/
else
 awk -F, 'NR>1&&$5!="AK"&&$5!="HI"' sites.csv |split -l 47 - batches/set-
fi
for f in batches/set-??; do
 dir=$f.stage
 mkdir -p "$dir/prism"
 { head -1 sites.csv;cat "$f"; } > "$dir/sites.csv"
 n=$(awk "END{print NR}" "$f")
 sed -e "s/493110/$((10958*n))/g;s/=45$/=$n/;s/=360/=$((8*n))/" "$src/pack-prism.sh" >"$dir/pack.sh"
 bash "$src/prism.sh" "$dir/prism"
 bash "$dir/pack.sh" "$dir/prism"
 bash "$src/tail.sh" "$dir"
done
duckdb -list -bail <<'SQL'
SET threads=1;
COPY (SELECT * FROM 'batches/*.stage/prism/grid.parquet' ORDER BY station)
 TO 'prism/grid.parquet' (FORMAT parquet,compression zstd);
COPY (SELECT * FROM 'batches/*.stage/tail.parquet' ORDER BY station)
 TO 'tail.parquet' (FORMAT parquet,compression zstd);
SELECT if(count(*)=184 AND count(DISTINCT station)=184 AND sum(len(lo))=2016272,'pass',error('PRISM')) FROM 'prism/grid.parquet';
SQL
