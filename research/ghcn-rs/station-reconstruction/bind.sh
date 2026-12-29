#!/bin/bash
# Bind pinned numerical kernels without changing the historical experiment
# sources, their static calendars or their fixture entry points.
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
out=$1
cd "$base/.."
shasum -a256 -c "$base/kernels.sha256" >/dev/null
mkdir -p "$out/src/bin"
cp Cargo.toml Cargo.lock "$out"
cp src/{national_input,screen}.rs "$out/src/"
cp "$base"/*.rs "$out/src/"
cp h13/policy.rs src/bin/humidity/physics.rs "$out/src/"
printf "\n[[bin]]\nname = \"ghcn-reconstruct\"\npath = \"src/main.rs\"\n" >> "$out/Cargo.toml"
cd src/bin
{
 sed -n '133,138p;162,164p' ghcn-temperature.rs
 sed -n '84,129p;235,268p;295,322p;326,352p;363,399p' temperature/model.rs |
 sed -e 's/fn grid_adjust(/fn grid_adjust(axis: \&Axis, /' -e 's/^fn constrain(/fn constrain(axis: \&Axis,/' \
     -e 's/in days(/in axis.days(/g;s/grid\[label(/grid[axis.label(/g'
} > "$out/src/air_kernel.rs"
sed '/^#\[cfg(test)\]/,$d;s/let starts = days(/let starts = axis.days(/;s/grid\[label(/grid[axis.label(/g' temperature/chained.rs > "$out/src/chained.rs"
sed -n '25,91p;214,240p;284,317p' humidity/model.rs |
 sed -e 's/0\.\.N/0..o.t.len()/g;s/with_capacity(N)/with_capacity(o.t.len())/g' \
 -e 's/fn daily(/fn daily(axis: \&Axis, /;s/in days(/in axis.days(/;/let label =/d;s/grid\[label(/grid[axis.label(/g' > "$out/src/moist_kernel.rs"
{
 sed -n '229,234p' ghcn-rain.rs
 sed -n '9,195p' rain/storm.rs
 sed -n '4,28p' rain/draws.rs
 echo 'fn transitions(target: &[f64], weather: &[Weather]) -> Result<Vec<[f64;2]>> {'
 sed -n '211,228p;231,237p' rain/storm.rs
 echo 'Ok(transitions) }'
} > "$out/src/storm_kernel.rs"
{
 sed -n '4,51p;54,56p;194,248p;289,323p' ghcn-wind/model.rs
 sed -n '5,55p;74,89p' ghcn-wind/hybrid.rs
} > "$out/src/wind_kernel.rs"
{
 sed -n '2,4p' humidity/model.rs
 echo 'fn chained(s:&Local,air:&[f64],axis:&Axis,id:&str,delta:&[[f64;3]])->Result<Vec<f64>>{'
 sed -n '243,281p' humidity/model.rs|sed 's/c.air\[id\].clone()/air.to_vec()/;s/c.axis.waves/axis.season/'
} >> "$out/src/moist_kernel.rs"
sed -i '' 's/Column::Continuous/epistat_impute::prelude::Column::Continuous/' "$out/src/chained.rs"
sed -i '' '/    fn climatology(/,+2d' "$out/src/air_kernel.rs"
sed -i '' '/^    clim: Vec<f64>,/d;/^        clim,$/d' "$out/src/moist_kernel.rs"
