#!/bin/bash
# Separate crate using the frozen kernels without changing pilot identities.
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
out=$1
(cd "$src/.."; shasum -a256 -c station-national/pilot.sha256 >/dev/null)
bash "$src/../station-reconstruction/bind.sh" "$out"
sed -i '' 's/ghcn-reconstruct/ghcn-national-climate/' "$out/Cargo.toml"
cd "$out/src"
sed -i '' -e '1c\
// Retrospective reconstruction on the national joint-target roster.
' -e 's/49904c6440fea960e5c74cef21e59e288d7d63877500a803b6fc94c993a6a798/73c914ff52b4dbaffa69bbc47b0747492c1fa418e4d723bb01bd46b51fa03fad/' \
 -e 's/fs::read("pilot.csv")/fs::read("sites.csv")/' -e 's/from_path("pilot.csv")/from_path("station-records.csv")/' \
 -e 's/allowed.insert(r\[1\]/allowed.insert(r[0]/' -e 's/r\[5\] == a\[8\] \&\& r\[6\] == a\[9\] \&\& r\[3\] == a\[4\]/r[5] == a[4] \&\& r[6] == a[5] \&\& r[3] == a[3]/' \
 -e 's/11512696/39857321/' -e 's/let x=screen::channels(station);/let mut x=screen::channels(station);for v in \&mut x{if v.is_empty(){v.resize(HOURS,f64::NAN);}}/' main.rs
sed -i '' '/targets.iter().map(|s| cell(s.lat, s.lon)).collect()/c\
        fs::read_to_string("era/cells")?.lines().map(|s| s.replace(" ", "_")).collect()
' grid.rs
sed -i '' 's/fn pack(targets:/fn pack(_targets:/' grid.rs
rustfmt --edition 2024 --config skip_children=true main.rs grid.rs
patch -s -p0 < "$src/models.patch"
cp "$src/solar.rs" .
sed -i '' 's/^mod wind;/mod wind;mod solar;/;s/Some("wind") =>/Some("sun")=>solar::pack(\&sites),Some("solar")=>solar::run(\&sites),Some("wind") =>/' main.rs
cd "$src/../src/bin"
echo '985618506589926d6f5c44c7e599610855a5b8a57be039dca545df567444ac86  solar/model.rs'|shasum -a256 -c -
{
 sed -n '11,45p;61,156p' ghcn-solar-forcing.rs | sed '/^    anomaly: Vec<f64>,/d;/^        anomaly,$/d;/^    pooled: \[f64; BINS\],/d;/^        pooled,$/d'
 sed -n '14,45p' solar/model.rs
} > "$out/src/solar_kernel.rs"
cd "$out/src"
rustfmt --edition 2024 --config skip_children=true main.rs solar*.rs
