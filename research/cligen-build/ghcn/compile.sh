#!/bin/bash
# Build the audited generated kernels offline. All scratch is local to the store.
set -euo pipefail
[[ $1 == /* ]] || { echo "Use an absolute fresh kit path" >&2; exit 1; }
mkdir "$1"
g=$PWD/research/ghcn-rs
export B3_WEATHER=$1/weather B3_RAIN=$1/rain CARGO_NET_OFFLINE=true
export CARGO_TARGET_DIR=$PWD/target/ghcn-rs
mkdir -p "$B3_WEATHER" "$B3_RAIN/code/src/bin" "$1/tools"
cargo build --manifest-path "$g/Cargo.toml" --release --locked --bin ghcn-hourly --bin ghcn-intensity --example eligibility
cp "$CARGO_TARGET_DIR"/release/{ghcn-hourly,ghcn-intensity,examples/eligibility} "$1/tools/"
bash "$g/station-expanded/bind.sh"
cp "$CARGO_TARGET_DIR/release/ghcn-expanded" "$1/tools/"
if [[ ! -e "$B3_RAIN/weather" ]]; then ln -s ../weather "$B3_RAIN/weather"; fi
cp "$g/station-rain-rebuild/prepare.rs" "$B3_RAIN/code/src/bin/"
cp "$g/station-rain-rebuild/extract.rs" "$B3_RAIN/code/src/bin/recover.rs"
bash "$g/station-rain-rebuild/bind.sh"
cp "$CARGO_TARGET_DIR"/release/{archive-i7,archive-rain,prepare} "$1/tools/"
cp "$CARGO_TARGET_DIR/release/recover" "$1/tools/extract"
unlink "$B3_RAIN/weather"
cp "${CLIGEN_BUILD_DUCKDB:-$(command -v duckdb)}" "$1/tools/duckdb"
mkdir "$1/adapter"
cp research/cligen-build/ghcn/{dispatch,weather,rain,roster,population,assemble,check}.sh research/cligen-build/ghcn/*.sql "$1/adapter/"
mkdir -p "$1/recipes"/{station-reconstruction,station-climate,snotel/climate/i7,sql,intensity}
cp -R "$g"/{station-expanded,station-national,station-rain-rebuild} "$1/recipes/"
cp "$g"/{Cargo.lock,Cargo.toml,temperature-terrain.sh} "$1/recipes/"
cp "$g"/station-reconstruction/{*.sh,kernels.sha256} "$1/recipes/station-reconstruction/"
cp "$g"/station-climate/{daily.sql,preflight.sql,controls.sql,clock.sh} "$1/recipes/station-climate/"
cp "$g/snotel/climate/i7/support.sql" "$1/recipes/snotel/climate/i7/"
cp "$g/intensity/factors.csv" "$1/recipes/intensity/"
cp "$g/sql/build.sql" "$1/recipes/sql/"
