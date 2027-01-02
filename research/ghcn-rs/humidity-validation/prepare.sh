#!/bin/bash
# Materialize a private copy to preserve the two historical source locks.
set -euo pipefail
b=$1
r=research/ghcn-rs
p=docs/work-packages
mkdir -p "$b/$r/src/bin" "$b/$p"
ln -s "$PWD/$p/20261228-ghcnh-imputation" "$b/$p/20261228-ghcnh-imputation"
ln -s "$PWD/$p/20261228-humidity-validation" "$b/$p/20261228-humidity-validation"
cp "$r"/Cargo.{toml,lock} "$b/$r/"
cp "$r"/src/{lib,weather}.rs "$b/$r/src/"
cp -R "$r"/src/bin/{temperature,humidity,ghcn-temperature.rs,ghcn-humidity.rs} "$b/$r/src/bin/"
s="$b/$r/src/bin"
h="$r/humidity-validation"
# Bind just the validation reader and calendar to the new cohort.
sed -i '' 's/20261228-temperature-validation/20261228-humidity-validation/' "$s/ghcn-temperature.rs"
sed -i '' 's/368216/306824/g;s/445/413/g;s/788 \* 24/424 * 24/g;s/2022-01-02/2015-01-01/;s/2024-02-29/2016-02-29/;s/2025-01-02/2018-01-01/;s/membership.csv/audit.csv/;s/let row = row?;/let row = row?; if \&row[1] != "temperature" {continue;}/;s/row\[3\]/row[4]/' "$s/temperature/validation.rs"
sed -i '' 's/445/413/g;s/381/349/g;s/"era"/"hourly"/;s/"prism"/"daily"/;s/788 \* 24/424 * 24/;s/789 \* 24/425 * 24/' "$s/temperature/validate_predict.rs"
# Retain the exact estimators, swap the roster and grid inputs, expose just
# H6, H9 and H10. Do not compile the development humidity answer reader.
cp "$h/policy.rs" "$s/humidity/"
sed -i '' -f "$h/bind-humidity.sed" "$s/ghcn-humidity.rs"
sed -i '' -f "$h/bind-model.sed" "$s/humidity/model.rs"
rustfmt --edition 2024 "$s"/ghcn-{humidity,temperature}.rs
mv "$s/ghcn-humidity.rs" "$s/ghcn-h10-policy.rs"
mv "$s/ghcn-temperature.rs" "$s/ghcn-h10-air.rs"
