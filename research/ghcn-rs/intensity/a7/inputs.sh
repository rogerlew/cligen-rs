#!/bin/bash
set -euo pipefail
pk=$PWD/docs/work-packages
i2=$pk/20261229-hourly-peaks-i2
i0=$pk/20261229-hourly-peaks
a5=$pk/20261230-station-alpha-a5
a6=$pk/20261230-station-alpha-a6
raw=$pk/20261230-station-alpha-a7/raw
mkdir -p "$raw"/{noaa,bins,extra}
(cd "$a5/raw";grep -E '  (noaa/selected|us.csv|names.tsv|days.parquet)$' ../artifacts/inputs.sha256 | shasum -a256 -c -)
(cd "$i2/raw";grep '  noaa/manifest$' ../artifacts/sources.sha256|shasum -a256 -c -)
(cd "$i0/raw";grep '  kg.bin$' ../artifacts/inputs.sha256|shasum -a256 -c -)
ln -sf "$i0/raw/kg.bin" "$raw/kg.bin"
ln -sf "$a5/raw/us.csv" "$raw/us.csv"
ln -sf "$a5/raw/names.tsv" "$raw/names.tsv"
ln -sf "$a5/raw/days.parquet" "$raw/original.parquet"
ln -sf "$a6/artifacts/sites.csv" "$raw/groups.csv"
ln -sfn "$i2/raw/preflight/us" "$raw/native"
cat "$a5/raw/noaa/selected" "$i2/raw/noaa/manifest" > "$raw/noaa/selected"
ln -sfn "$a5/raw/noaa" "$raw/noaa/early"
ln -sfn "$i2/raw/noaa" "$raw/noaa/late"
awk -F, '$2=="USCRN"||$2=="Alabama-USRCRN"{if($7!=5) exit 1;print $1,$6,$4,$5}' "$raw/us.csv" >"$raw/sites"
awk 'NR==FNR{use["us/"$1".parquet"]=1;next}($2 in use)' "$raw/sites" "$i2/artifacts/native.sha256" > "$raw/native.sha256"
test "$(wc -l < "$raw/native.sha256")" -eq 159
(cd "$i2/raw/preflight";shasum -a256 --quiet -c "$raw/native.sha256")
