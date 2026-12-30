#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH CARGO_TARGET_DIR=$PWD/target/ghcn-rs
cd docs/work-packages/20261230-ghcn-rain-o7/raw
cp "$src/dates.rs" code/examples/
sed -E '/^fn score\(/,$d; /^    (midnight|shifted|short|peak|high): /d' "$src/../rain-combined/score.rs" > code/examples/blocks.rs
# Reuse all mask, calendar and fallback assertions from the original scorer.
sed -e 's|prior/||g;s/1496/368/;s/("O6", 2)/("D5", 1)/;s/else { \&timed }/else if model=="D5" { \&out } else { \&timed }/' \
 -e '/^include!("blocks.rs");/a\
include!("dates.rs");
' -e '/let mut rows = vec!/a\
    let mut events = vec![];
' -e '/let mut r = Block/i\
            let mut days = Dates::default();
' -e '/r.add_date/i\
                    days.record(d,\&y,\&p);
' -e '/rows.push(r);/a\
            events.push(days);
' -e '/^    ParquetWriter/i\
    macro_rules! counters{($($k:ident),*)=>{$(df.with_column(Column::new(stringify!($k).into(),events.iter().map(|m|m.$k).collect::<Vec<_>>()))?;)*}}\
    counters!(wet,estimated,false_wet,transitions,starts,predicted_starts,false_start);
' "$src/../rain-obstime/score_clock.rs" > code/examples/o7_score.rs
cargo test --release --locked --manifest-path code/Cargo.toml --example o7_score
cargo run --release --locked --manifest-path code/Cargo.toml --example o7_score >coverage.csv
duckdb -list -bail :memory: < "$src/report.sql"
cp "$src/../src/rng.rs" code/src/
sed -e 's/obstime-v1/o7-confirm-v1/;s/== 1337/== 315/;s/== 159/== 35/; /("O5", "S5")/d; /("O6", "D5")/d' "$src/../rain-obstime/paired_clock.rs" > code/examples/o7_paired.rs
cargo test --release --manifest-path code/Cargo.toml --locked --example o7_paired
cargo run --release --manifest-path code/Cargo.toml --locked --example o7_paired > ../artifacts/paired.csv
