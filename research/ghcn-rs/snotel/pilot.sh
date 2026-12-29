#!/bin/bash
# Run from repository root after the first 64 weather requests have packed.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
pkg=$PWD/docs/work-packages/20261229-snotel
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/ghcn-rs"}
export POLARS_MAX_THREADS=1 LC_ALL=C
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
export EXE="$CARGO_TARGET_DIR/release/ghcn-snotel"
cargo build --release --locked --manifest-path "$src/Cargo.toml"
cd "${CACHE:-$pkg/raw}"
mkdir -p controls/{raw-json,logs} tail pilot
head -64 queue |awk '{print $2}' |sort >pilot/ids
cmp pilot/ids "$pkg/artifacts/pilot-ids.txt"
# Get NRCS reporting-day checks and the final midnight end stamp.
awk '{key=$1;gsub(/:/,"_",key);print key"_DAILY_CTRL_2019_2022",$1,"DAILY",2019,2022,"PRCP::1,PREC::1,TMIN::1,TMAX::1"}' pilot/ids >controls/queue
(cd controls; xargs -n6 -P4 bash "$src/transfer.sh" <queue; "$EXE" verify)
split -l8 pilot/ids tail/sites-
export api=https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1
printf '%s\n' tail/sites-?? | xargs -P3 -n1 bash -ec '
 [[ ! -s "$0.json" ]] || exit 0
 ids=$(paste -sd, "$0")
 curl -fsSL --max-time 60 --retry 3 "$api/data?stationTriplets=$ids&elements=PREC,PRCP,RHUMV,WSPDV,WDIRV&duration=HOURLY&beginDate=2022-01-01%2000:00&endDate=2022-01-01%2000:00&periodRef=END&returnFlags=true&returnSuspectData=true&returnOriginalValues=true" -o "$0.tmp"
 jq -e "type==\"array\"" "$0.tmp" >/dev/null
 mv "$0.tmp" "$0.json"'
if [[ ! -f grid.ready ]];then
 bash "$src/weather.sh" "$PWD"
 "$EXE" grid
 touch grid.ready
fi
duckdb -list <"$src/panel.sql"
cmp pilot/counts.csv "$pkg/artifacts/counts.csv"
time "$EXE" pilot
out=pilot/staged-$$.duckdb
duckdb -list "$out" <"$src/score.sql"
for f in counts.csv gauges.csv scores.csv;do
 cmp "pilot/$f" "$pkg/artifacts/$f"
done
mv "$out" pilot/dev.duckdb
echo "$PWD/pilot/dev.duckdb"
