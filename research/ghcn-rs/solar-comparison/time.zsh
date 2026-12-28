#!/bin/zsh
# Build a private timing binary from the pinned solar code. Skip the MICE arms.
set -eu
zmodload zsh/datetime
r=research/ghcn-rs
d=docs/work-packages
p=$PWD/$d/20261228-solar-comparison
group=${1:-all}
case $group in
 all) days=1008; keys=$p/raw/data/counts.csv; workers=10;;
 other) days=239; keys=$p/artifacts/other-counts.csv; workers=7;;
 *) exit 1;;
esac
fixture=$PWD/$d/20261228-solar/raw/fixture
export PATH="$PWD/$d/20261226-ghcn/raw/hourly/national/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/ghcn-rs" RAYON_NUM_THREADS=$workers POLARS_MAX_THREADS=1
w=$(mktemp -d "$p/raw/timing-XXXXXXXX")
b=$w/$r
mkdir -p "$b"/{src/bin/solar,solar,solar-validation}
cp "$r"/Cargo.{toml,lock} "$b/"
cp "$r"/solar-validation/targets "$b/solar-validation/"
for f in 20261228-solar/artifacts/fixture.sha256 20261228-solar-validation/artifacts/inputs.sha256 20261228-ghcnh-imputation/artifacts/temperature-offsets.csv;do
  mkdir -p "$w/$d/${f:h}"
  cp "$d/$f" "$w/$d/$f"
done
cp "$r/src/bin/solar/stage.rs" "$b/src/bin/solar/"
sed 's/let pmm = if window == Window::Development/let pmm = if false/' "$r/src/bin/solar/model.rs" > "$b/src/bin/solar/model.rs"
awk -F, 'NR==FNR{a[$1];next}FNR>1&&$1 in a{print $1,$5}' "$keys" "$p/raw/data/sites.csv" > "$b/solar/stations"
sed '/^        write($/,/^        )$/c\
        let fc=model::predict(id, \&obs, \&era, window)?;\
        let west= -line.split_whitespace().nth(1).unwrap().parse::<i32>()?;\
        let y=fc.column("S2")?.f64()?;\
        let mut daily=Vec::new();\
        for day in 0..1096 {\
            let start=day*24+west-8;\
            if start>=0 \&\& start+24<=N as i32 {\
                let sum=(start..start+24).map(|i|y.get(i as usize).unwrap()).sum::<f64>();\
                daily.push(Some(sum*0.0036));\
            } else {daily.push(None);}\
        }\
        write(dest,id,"daily MJ per m2",df!("idx"=>(0..1096).collect::<Vec<i32>>(),"solar_mj"=>daily)?)
' "$r/src/bin/ghcn-solar.rs" | sed 's/units\\":\\"W\/m2/units\\":\\"MJ\/m2/;s/UTC interval start since 1980-01-01/local days since 2019-01-01/' > "$b/src/bin/timed-solar.rs"
cargo build --manifest-path "$b/Cargo.toml" --bin timed-solar --release --locked
for i in {0..5};do
  start=$EPOCHREALTIME
  "$r/predict-macos.sh" "$CARGO_TARGET_DIR/release/timed-solar" "$fixture" "$w/run$i" all
  printf "%d %.6f\n" "$i" $((EPOCHREALTIME-start))
  diff -qr "$w/run0" "$w/run$i"
done
duckdb -no-agent -csv -bail :memory: <<SQL
WITH f AS (SELECT parse_filename(filename,true) station,DATE '2019-01-01'+idx AS date,solar_mj
FROM read_parquet('$w/run0/*.parquet',filename=true))
SELECT if(count(*)=$days AND count(f.solar_mj)=$days AND max(abs(f.solar_mj-n.solar_mj))<1e-10,
'ok',error('timing parity')) AS parity FROM f JOIN '$p/raw/data/native.parquet' n USING (station,date);
SQL
