#!/bin/zsh
set -eu
zmodload zsh/datetime
[[ $# = 3 ]] || { echo 'usage: predict.zsh BINARY FIXTURE NEW_DIRECTORY' >&2; exit 2; }
tool=$1
fx=$2
out=$3
scripts=${0:A:h:h}
export POLARS_MAX_THREADS=1
mkdir "$out"
echo 'method,threads,trial,seconds' > "$out/timing.csv"
for job in 10-1 10-2 10-3 1-1; do
  export RAYON_NUM_THREADS=${job%-*}
  mkdir "$out/$job"
  for k in V2 V6 V7 V8 V13 V14; do
    start=$EPOCHREALTIME
    "$scripts/predict-macos.sh" "$tool" "$fx" "$out/$job/$k" "$k"
    elapsed=$(( EPOCHREALTIME - start ))
    printf '%s,%d,%d,%.6f\n' "$k" "$RAYON_NUM_THREADS" "${job#*-}" "$elapsed" >> "$out/timing.csv"
    if [[ $job != 10-1 ]]; then
      diff -qr "$out/10-1/$k" "$out/$job/$k"
    fi
  done
done
(cd "$out/10-1" && shasum -a256 V*/frozen.csv V*/scope) > "$out/forecasts.sha256"
"$tool" audit-validation "$fx" "$out/10-1" > "$out/audit.csv"
