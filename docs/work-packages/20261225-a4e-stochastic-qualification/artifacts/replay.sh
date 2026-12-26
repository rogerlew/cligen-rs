#!/bin/bash
# Run from integration root. The only parameter is a fresh private output name.
set -euo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
e=$(dirname "$0")
py=/workdir/wepppy/.venv/bin/python
r=$HOME/.local/share/cligen-rs
[[ ${1:?unused private name} =~ ^A4e-[A-Za-z0-9_-]+$ ]]
export X=$r/$1
mkdir "$X"
cp "$r/A4e-X1/station-cligen" "$X/"
bash "$e/bootstrap.sh"
"$py" "$e/admit.py"
cmp "$e/admission.json" "$X/admission.json"
h=$X/hourly-review
mkdir "$h"
cp -r "$r/A4e-X1/hourly-review"/{heads.json,isd-history.csv,isd-inventory.csv,isd-format-document.pdf,raw} "$h/"
"$py" "$e/station_screen.py" "$h" | cmp - "$e/screen.json"
for i in 1 2; do
    "$py" "$e/hourly.py" "$h" "$h/run$i"
    cmp "$e/hourly.json" "$h/run$i/preflight.json"
done
bash "$e/legacy.sh"
t=$X/legacy/target/debug
rustc --edition 2021 "$e/reader.rs" -L dependency="$t/deps" --extern cligen="$t/libcligen.rlib" -o "$X/reader"
for name in first second; do
    "$py" "$e/companion.py" "$name"
    cmp "$e/seal.json" "$X/$name/fit/seal.json"
    "$py" "$e/parents.py" "$name" wind
    cmp "$e/wind.json" "$X/$name/parents/wind.json"
done
"$py" "$e/rescore.py"
for name in first second; do "$py" "$e/parents.py" "$name" run; done
diff -qr "$X"/{first,second}/parents
"$py" "$e/sample.py"
"$py" "$e/assess.py" station refit
"$py" "$e/probe.py"
"$py" "$e/adjust.py" center dew balance
"$py" "$e/assess.py" center balance
"$py" "$e/forest.py"
"$py" "$e/snow.py"
"$py" "$e/disclose.py"
for name in first second; do "$py" "$e/verify_delivery.py" "$X/$name"; done
