#!/bin/sh
# Archive the provider's original fields as typed Parquet. Run in the source directory.
set -eu
test "$#" -eq 2 || { echo 'usage: prism-source.sh pack|verify|export 2019|2020|2021|2022|data' >&2; exit 2; }
base=$2
extra=''
case "$base" in
    2019|2020|2021|2022) ;;
    data) extra=', "tmin (degrees C)"::DECIMAL(5,1) AS "tmin (degrees C)", "tmax (degrees C)"::DECIMAL(5,1) AS "tmax (degrees C)"';;
    *) exit 2;;
esac
digest() { shasum -a 256 "$1" | cut -d' ' -f1; }
check_pair() {
    test -f "$1.json" && test -f "$1.parquet" || exit 1
    test "$(digest "$1.parquet")" = "$(jq -er '.parquet_sha256' "$1.json")"
}
export_source() {
    check_pair "$1"
    jq -jr '.original_header' "$1.json"
    duckdb -no-agent -batch -bail -csv -noheader :memory: "FROM read_parquet('$1.parquet') ORDER BY Name,Date" |
        awk -F, 'NR>1 && $1!=last {printf "\r\n"} {printf "%s\r\n",$0;last=$1} END{printf "\r\n"}'
}
verify_source() {
    check_pair "$1"
    actual=$(export_source "$1" | shasum -a 256 | cut -d' ' -f1)
    test "$actual" = "$(jq -er '.source_sha256' "$1.json")" || { echo "source mismatch for $base" >&2; exit 1; }
}
case "$1" in
    verify) verify_source "$base";;
    export) export_source "$base";;
    pack)
        test ! -e "$base.parquet" && test ! -e "$base.json" || exit 2
        # A new HTTP response stays transient until both files pass the round trip.
        source="$base.part"
        if test -f "$base.csv"; then source="$base.csv"; fi
        work=$(mktemp -d "./archive-XXXXXX")
        target="$work/$base"
        duckdb -no-agent -batch -bail :memory: "
          COPY (SELECT Name, Longitude::DECIMAL(8,4) AS Longitude, Latitude::DECIMAL(8,4) AS Latitude,
            \"Elevation (m)\"::INTEGER AS \"Elevation (m)\", Date::DATE AS Date, \"ppt (mm)\"::DECIMAL(8,2) AS \"ppt (mm)\" $extra
            FROM read_csv('$source',skip=10,header=true,all_varchar=true) ORDER BY Name,Date)
          TO '$target.parquet' (FORMAT PARQUET, COMPRESSION ZSTD)"
        head -n 11 "$source" | jq -Rs --arg sha "$(digest "$source")" --arg parquet "$(digest "$target.parquet")" \
            '{schema:"prism-source-v1",source:"PRISM Climate Group, Oregon State University, Data Explorer",original_header:.,source_sha256:$sha,parquet_sha256:$parquet}' > "$target.json"
        verify_source "$target"
        mv "$target.parquet" "$target.json" .
        rmdir "$work"
        if test "$source" = "$base.part"; then unlink "$source"; fi
        ;;
    *) exit 2;;
esac
