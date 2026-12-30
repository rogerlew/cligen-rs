#!/bin/bash
set -euo pipefail
pkg=$PWD/docs/work-packages/20261230-station-alpha-a4
previous=$PWD/docs/work-packages/20261230-station-alpha-a3
mkdir -p "$pkg/raw/nested"
bash research/ghcn-rs/intensity/a3/preflight.sh
(cd "$previous/raw" && shasum -a256 -c "$pkg/artifacts/inputs.sha256")
cd "$pkg/raw"
for file in days.parquet baseline.parquet functions.parquet; do
    ln -sf "$previous/raw/$file" "$file"
done
ln -sf ../days.parquet nested/days.parquet
duckdb -csv -c "COPY (SELECT station,y,m,dom,outer_year::INT AS omitted
 FROM 'functions.parquet' CROSS JOIN range(2019,2023) t(outer_year)
 WHERE model='Blend' AND omitted=0 AND input_depth>=1250 AND y<>outer_year
 ORDER BY y,outer_year,station,m,dom) TO 'nested/requests.parquet' (FORMAT PARQUET)"
