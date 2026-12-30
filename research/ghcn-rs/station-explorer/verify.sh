#!/bin/bash
# Replay Q0 against the real archives. All fault injection uses a disposable copy.
set -euo pipefail
umask 077
src=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$src/../../.." && pwd)
pk=$root/docs/work-packages
pkg=$pk/20261230-station-explorer-q0
export PATH="$pk/20261226-ghcn/raw/hourly/national/bin:$PATH" LC_ALL=C
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target/ghcn-rs}
g=$pk/20261229-station-national/raw/database/climate.duckdb
s=$pk/20261230-snotel-porter/raw/snotel-climate-v3.duckdb
mkdir -p "$pkg/raw" "$CARGO_TARGET_DIR"
bin=$(cd "$CARGO_TARGET_DIR" && pwd)/release/station-explorer
cargo build --manifest-path "$src/Cargo.toml" --release --locked
work=$(mktemp -d "$pkg/raw/verify.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
ln -s "$g" g.duckdb
ln -s "$s" s.duckdb
echo "ATTACH 'g.duckdb' AS g (READ_ONLY); ATTACH 's.duckdb' AS s (READ_ONLY);" > attach.sql
cat attach.sql "$pkg/artifacts/preflight.sql" | duckdb -bail -list :memory:
for file in axis.csv schema.csv boundaries.csv; do cmp "$file" "$pkg/artifacts/$file"; done

if [[ $(uname -s) = Darwin ]];then cp -c "$g" bad.duckdb || cp "$g" bad.duckdb
else cp --reflink=auto "$g" bad.duckdb;fi
chmod u+w bad.duckdb
reject() {
    duckdb -bail -list bad.duckdb "$1" >/dev/null
    if "$bin" bad.duckdb "$s" rejected >fault.log 2>&1; then echo "Accepted $2" >&2; exit 1;fi
    grep -Fq "$2" fault.log || { cat fault.log; exit 1; }
    test ! -e rejected
    echo "Rejected $2"
    if [[ -n "$3" ]];then duckdb -bail -list bad.duckdb "$3" >/dev/null;fi
}
reject "UPDATE identity SET schema_id='unknown'" "archive version" "UPDATE identity SET schema_id='station-climate-v2'"
reject "UPDATE flags SET bit_value=64 WHERE bit_value=32" "mask dictionary" "UPDATE flags SET bit_value=32 WHERE bit_value=64"
reject "UPDATE stations SET station='USW00014732' WHERE station='USW00094075'" "duplicate station" "UPDATE stations SET station='USW00094075' WHERE name='BOULDER 14 W'"
reject "UPDATE monthly SET month=1 WHERE station='USW00014732' AND month=2" "duplicate or missing monthly key" "UPDATE monthly SET month=2 WHERE station='USW00014732' AND month=1 AND rowid=(SELECT max(rowid) FROM monthly WHERE station='USW00014732' AND month=1)"
reject "UPDATE hourly SET utc_start=utc_start+INTERVAL 1 HOUR WHERE rowid=0" "hourly calendar" "UPDATE hourly SET utc_start=utc_start-INTERVAL 1 HOUR WHERE rowid=0"
reject "DROP TABLE sources" "missing or incompatible source relation" ""

dest=$pkg/raw/bundle
"$bin" "$g" "$s" replay > checks.txt
if [[ ! -e $dest ]];then "$bin" "$g" "$s" "$dest";fi
diff -qr "$dest" replay
echo 'Byte-identical replay'
for table in monthly observed_monthly annual support; do
    # Both directions enforce multiplicities and native values, including nulls.
    {
        cat attach.sql "$src/views.sql"
        echo "CREATE TEMP TABLE actual AS FROM 'replay/$table.parquet';"
        echo "SELECT if((SELECT count(*) FROM (FROM actual EXCEPT ALL FROM q0_$table))=0
          AND (SELECT count(*) FROM (FROM q0_$table EXCEPT ALL FROM actual))=0,
          'pass',error('round trip')) AS $table;"
    } | duckdb -bail -list :memory:
done
cat attach.sql "$src/views.sql" "$src/parity.sql" | duckdb -bail -list :memory:
