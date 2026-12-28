#!/bin/zsh
set -eu
zmodload zsh/datetime
[[ $# = 3 ]] || { echo 'predict.zsh BINARY STAGE NEW_DIR' >&2;exit 2; }
export POLARS_MAX_THREADS=1
scripts=${0:A:h:h}
mkdir "$3"
echo 'mask,workers,trial,wall_s' > "$3/timing.csv"
for job in 10-1 10-2 10-3 1-1;do
  export RAYON_NUM_THREADS=${job%-*}
  mkdir "$3/$job"
  for kind in D C;do
    fixture="$2/fixture"
    if [[ $kind == C ]];then fixture="$2/conditional";fi
    start=$EPOCHREALTIME
    "$scripts/predict-macos.sh" "$1" "$fixture" "$3/$job/$kind" "$kind"
    elapsed=$(( EPOCHREALTIME - start ))
    printf '%s,%d,%s,%.6f\n' "$kind" "$RAYON_NUM_THREADS" "${job#*-}" "$elapsed" >> "$3/timing.csv"
    if [[ $job != 10-1 ]];then diff -qr "$3/10-1/$kind" "$3/$job/$kind";fi
  done
done
(cd "$3/10-1" && shasum -a 256 {C,D}/forecast.sha256 > ../forecasts.sha256)
