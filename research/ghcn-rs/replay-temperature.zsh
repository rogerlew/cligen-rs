#!/bin/zsh
# Predict every arm under isolation before joining any development truth.
set -eu
zmodload zsh/datetime
[[ $# = 3 ]] || { echo 'usage: replay-temperature.zsh BINARY FIXTURE NEW_DIRECTORY' >&2; exit 2; }
tool=$1
fixture=$2
dest=$3
scripts=${0:A:h}
evidence=$scripts/../../docs/work-packages/20261228-ghcnh-imputation/artifacts
export POLARS_MAX_THREADS=1
mkdir "$dest"
echo 'method,threads,trial,wall_s' > "$dest/timing.csv"
for job in 1-1 10-1 10-2 10-3; do
  export RAYON_NUM_THREADS=${job%-*}
  mkdir "$dest/$job"
  for k in T{0..9}; do
    start=$EPOCHREALTIME
    "$scripts/predict-macos.sh" "$tool" "$fixture" "$dest/$job/$k" "$k"
    elapsed=$(( EPOCHREALTIME - start ))
    printf '%s,%d,%d,%.6f\n' "$k" "$RAYON_NUM_THREADS" "${job#*-}" "$elapsed" >> "$dest/timing.csv"
    if [[ $job != 1-1 ]]; then
      diff -qr "$dest/1-1/$k" "$dest/$job/$k"
    fi
  done
done
(cd "$dest/1-1" && shasum -a256 T?/frozen.csv) > "$dest/forecasts.sha256"
cmp "$dest/forecasts.sha256" "$evidence/temperature-forecasts.sha256"
for k in T{0..9}; do
  "$tool" score "$fixture" "$dest/1-1/$k" "$k" > "$dest/$k.csv"
done
awk 'FNR>1 || NR==1' "$dest"/T?.csv > "$dest/temperature-score.csv"
"$tool" preflight "$fixture" > "$dest/temperature-preflight.csv"
(cd "$dest" && duckdb -no-agent -batch -bail :memory: < "$scripts/sql/temperature-pairs.sql")
for f in preflight score summary; do
  cmp "$dest/temperature-$f.csv" "$evidence/temperature-$f.csv"
done
