#!/bin/bash
# Run from repository root. Pass a reusable transport cache path.
set -euo pipefail
export LC_ALL=C
src=$PWD/research/ghcn-rs/intensity/i5
pins=$PWD/docs/work-packages/20261229-hourly-peaks-i5/artifacts
i2=$PWD/docs/work-packages/20261229-hourly-peaks-i2/artifacts
export wb=https://storage.googleapis.com/weatherbench2/datasets/era5/1959-2023_01_10-6h-240x121_equiangular_with_poles_conservative.zarr
mkdir -p "$1"
cd "$1"
awk -F, 'NR==FNR{if(NR>1&&$9>0)a[$1]=1;next} $1 in a{print $1,$4,$5}' "$i2/events.csv" "$i2/us.csv" |sort >points.new
if [[ -e points ]]; then cmp points.new points;fi
mv points.new points
rustc --edition 2024 -O -L "${BLOSC_LIB:-/opt/homebrew/lib}" "$src/extract.rs" -o extract
for pair in .zmetadata:.zmetadata longitude/0:longitude latitude/0:latitude level/0:level time/3:time3;do
  file=${pair#*:}
  if [[ ! -s $file ]];then
    curl -fsSL --retry 4 "$wb/${pair%:*}" -o "$file.tmp"
    mv "$file.tmp" "$file"
  fi
done
shasum -a 256 -c "$pins/axes.sha256"
./extract check
for field in surface_pressure total_column_water_vapour temperature specific_humidity vertical_velocity u_component_of_wind v_component_of_wind;do
  mkdir -p "$field"
  case $field in
    surface_pressure|total_column_water_vapour) mode=surface; suffix=.0.0; size=3776;;
    *) mode=profile; suffix=.0.0.0; size=11328;;
  esac
  for i in {10957..11686};do
    if [[ ! -s $field/$i ]];then echo "$field $i $mode $suffix $size";fi
  done
done > queue
if [[ -s queue ]];then
  xargs -n5 -P "${JOBS:-12}" bash -c '
    set -euo pipefail
    file=$1/$2
    for attempt in 1 2 3 4 5;do
      if curl -fsSL --max-time 90 "$wb/$file$4" | ./extract "$3" >"$file.tmp" && test "$(wc -c < "$file.tmp")" -eq "$5";then
        mv "$file.tmp" "$file"
        exit 0
      fi
      sleep "$attempt"
    done
    echo "failed $file" >&2
    exit 1
  ' _ <queue
fi
