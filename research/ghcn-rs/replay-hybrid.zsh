#!/bin/zsh
# Complete and freeze all predictions before accessing development labels.
set -eu
zmodload zsh/datetime
[[ $# = 3 ]] || { echo 'usage: replay-hybrid.zsh BINARY FIXTURE NEW_DIRECTORY' >&2; exit 2; }
tool=$1
fixture=$2
dest=$3
scripts=${0:A:h}
evidence=$scripts/../../docs/work-packages/20261228-ghcnh-imputation/artifacts
export POLARS_MAX_THREADS=1
mkdir "$dest"
echo 'method,threads,trial,wall_s' > "$dest/hybrid-timing.csv"
for job in 1-1 10-1 10-2 10-3; do
  export RAYON_NUM_THREADS=${job%-*}
  mkdir "$dest/$job"
  for k in T{6..14}; do
    start=$EPOCHREALTIME
    "$scripts/predict-macos.sh" "$tool" "$fixture" "$dest/$job/$k" "$k"
    elapsed=$(( EPOCHREALTIME - start ))
    printf '%s,%d,%d,%.6f\n' "$k" "$RAYON_NUM_THREADS" "${job#*-}" "$elapsed" >> "$dest/hybrid-timing.csv"
    if [[ $job != 1-1 ]]; then
      diff -qr "$dest/1-1/$k" "$dest/$job/$k"
    fi
  done
done
(cd "$dest/1-1" && shasum -a256 T{6..14}/frozen.csv) > "$dest/hybrid-forecasts.sha256"
tail -4 "$evidence/temperature-forecasts.sha256" > "$dest/original"
head -4 "$dest/hybrid-forecasts.sha256" | cmp - "$dest/original"
for k in T{6..14}; do
  "$tool" diagnose "$fixture" "$dest/1-1/$k" "$k" > "$dest/$k.csv"
done
awk 'FNR>1 || NR==1' "$dest"/T{6..14}.csv > "$dest/hybrid-score.csv"
"$tool" preflight "$fixture" > "$dest/temperature-preflight.csv"
cmp "$dest/temperature-preflight.csv" "$evidence/temperature-preflight.csv"
(cd "$dest" && duckdb -no-agent -batch -bail :memory: < "$scripts/sql/hybrid-pairs.sql")
for f in forecasts.sha256 score.csv summary.csv; do
  cmp "$dest/hybrid-$f" "$evidence/temperature-hybrid-$f"
done
