#!/bin/bash
set -euo pipefail
cd rain
v4=$g/station-rain-rebuild
case $1 in
 i7)
    # Compare the regenerated windows to those in the completed weather stage.
    mkdir -p axis i7
    (
      cd axis
      ln -sfn ../../weather .
      sed "s/(SELECT inputs_sha256 FROM identity)='0591dbd1f044394bb3b02083ac0d54efb286db9528a8fd11b0921e5926881ee3'/(SELECT inputs_sha256 FROM identity)=(SELECT sha256(string_agg(source||':'||sha256,chr(10) ORDER BY source)) FROM sources)/" "$g/station-climate/preflight.sql" |
        duckdb -readonly -bail -list ../weather.duckdb
      cmp sites.csv ../sites.csv
      cmp edges.csv ../edges.csv
    )
    duckdb -readonly -list -bail weather.duckdb < "$v4/i7.sql"
    cd i7
    ln -sfn "$data/common.i7" stage
    (cd stage; shasum -a256 hourly/*.parquet reference/*.parquet) >donors.sha256
    test "$(wc -l <donors.sha256)" -eq 236
    duckdb -list -bail :memory: < "$g/snotel/climate/i7/support.sql"
    archive-i7
    cmp mask.csv selected.csv ;;
 assemble)
    mkdir -p output
    export src=$v4
    sed -n '/^db=output/,$p' "$v4/assemble.sh" |bash -euo pipefail ;;
 finish)
    export src=$v4
    sed -n '/^db=output/,$p' "$v4/finish.sh" |bash -euo pipefail ;;
 check)
    bash "$src/check.sh" ;;
 *) exit 1 ;;
esac
