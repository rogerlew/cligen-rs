#!/usr/bin/env bash
# Usage from cligen-rs root: bash handoff.sh STAGE WEPP_FOREST_ROOT NEW_DIRECTORY
set -euo pipefail
umask 077
stage=$(realpath "$1")
forest=$(realpath "$2")
mkdir "$3"
out=$(realpath "$3")
cligen=$PWD/target/release/cligen
wepp=$forest/target/release/wepp-forest-rs
python3 - "$stage" <<'PY'
import hashlib
import sys
from pathlib import Path
sys.path.insert(0, "tools/us2027_b6")
from project import BINARY, RELEASES, selection
assert hashlib.sha256(BINARY.read_bytes()).hexdigest() == RELEASES["2027.b6.7"]["binary"]
selection(Path(sys.argv[1]) / "2027.b6.7", "2027.b6.7", "ca048758.par")
PY
for profile in stochastic_parquet_v1 stochastic_parquet_wepppy_k10_v1; do
    work="$out/$profile"
    mkdir "$work"
    cp "$stage/2027.b6.7/ca048758.par" "$work/"
    cat > "$work/run.yaml" <<YAML
cligen_runspec: 1
station: {par: ca048758.par}
mode: continuous
generation_profile: $profile
simulation: {begin_year: 1980, years: 46, interpolation: fourier}
rng: {burn: 17}
qc_filter: faithful
output: {cli: tahoe.cli, parquet: tahoe.cli.parquet, quality: true}
YAML
    (cd "$work"; "$cligen" run run.yaml >stdout.log 2>stderr.log)
    for mode in distributed standard; do
        suffix=
        if [[ $mode == standard ]]; then suffix=.standard; fi
        deck="$work/$mode"
        mkdir "$deck"
        src="$forest/tests/fixtures/blackwood_snow/runs"
        cp "$src"/{gwcoeff,pmetpara}.txt "$deck/"
        for h in 195 417; do
            cp "$src/p$h".{man,slp,sol} "$deck/"
            sed -E "s@^climate = .*@climate = \"../tahoe.cli\"@" \
                "$src/p$h$suffix.run.toml" > "$deck/p$h.run.toml"
            printf '\nprecipitation_phase = "harder_pomeroy_hourly"\n' >> "$deck/p$h.run.toml"
        done
        "$wepp" hillslopes "$deck/out" "$deck/p195.run.toml" "$deck/p417.run.toml" > "$deck/run.log" 2>&1
    done
done
