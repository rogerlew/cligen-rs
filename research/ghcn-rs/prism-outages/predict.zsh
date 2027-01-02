#!/bin/zsh
set -eu
zmodload zsh/datetime
[[ $# = 3 ]] || { echo 'predict.zsh TOOLS STAGE NEW_RUN' >&2;exit 2; }
r=$PWD/research/ghcn-rs
a=$PWD/docs/work-packages/20261228-prism-outages/artifacts
export POLARS_MAX_THREADS=1
mkdir "$3"
echo 'arm,stage,threads,trial,seconds' > "$3/timing.csv"
for k in V14 V13 V15;do
  fx="$3/$k"
  mkdir -p "$fx"/{temp,moisture}/{inputs,private}
  echo probe > "$fx/temp/private/manifest.csv"
  echo probe > "$fx/moisture/private/manifest.csv"
  cp "$2"/base/{hourly,stations}.{json,parquet} "$fx/temp/inputs/"
  cp "$2"/base/{channels,era}.{json,parquet} "$fx/moisture/inputs/"
  if [[ $k == V14 ]];then
    cp "$2"/base/daily.{json,parquet} "$fx/temp/inputs/"
    cp "$2"/base/prism.{json,parquet} "$fx/moisture/inputs/"
  elif [[ $k == V15 ]];then
    cp "$2"/base/extrema.{json,parquet} "$fx/temp/inputs/"
    cp "$2"/base/moisture.{json,parquet} "$fx/moisture/inputs/"
  fi
done
for job in 10-1 10-2 10-3 1-1;do
  export RAYON_NUM_THREADS=${job%-*}
  run="$3/$job"
  mkdir "$run"
  for k in V14 V13 V15;do
    fx="$3/$k"
    start=$EPOCHREALTIME
    "$r/predict-macos.sh" "$1/air" "$fx/temp" "$run/$k" "$k"
    printf '%s,air,%d,%s,%.6f\n' "$k" "$RAYON_NUM_THREADS" "${job#*-}" "$(( EPOCHREALTIME-start ))" >> "$3/timing.csv"
    if [[ $job == 10-1 ]];then
      cp -R "$run/$k" "$fx/moisture/inputs/"
    else
      diff -qr "$3/10-1/$k" "$run/$k"
    fi
    start=$EPOCHREALTIME
    "$r/predict-macos.sh" "$1/moisture" "$fx/moisture" "$run/H$k" "$k"
    printf '%s,humidity,%d,%s,%.6f\n' "$k" "$RAYON_NUM_THREADS" "${job#*-}" "$(( EPOCHREALTIME-start ))" >> "$3/timing.csv"
    if [[ $job != 10-1 ]];then diff -qr "$3/10-1/H$k" "$run/H$k";fi
  done
done
(cd "$3/10-1"
 shasum -a256 -c "$a/air.sha256" >/dev/null
 shasum -a256 HV*/* > ../forecasts.sha256)
