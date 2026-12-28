#!/bin/sh
# Stage only normalized, pinned features. Run at the cligen-rs root.
set -eu
test "$#" -eq 1 || { echo 'usage: stage-spokane.sh FIXTURE' >&2; exit 2; }
inputs=$(realpath "$1/inputs")
p=docs/work-packages/20261228-ghcnh-imputation
sql="$PWD/research/ghcn-rs/sql"
targets=docs/work-packages/20261226-ghcn/raw/era5
donors="$p/raw/era-neighbors"
mkdir -p "$targets" "$donors"
while read -r id url; do
    case "$url" in https://archive-api.open-meteo.com/v1/archive\?*) ;; *) exit 2;; esac
    case "$id" in
        USW00004136-20[12][0-9]--8) dir=$targets;;
        USW[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]) dir=$donors;;
        *) exit 2;;
    esac
    file="$dir/$id.json"
    if test ! -f "$file"; then
        curl --fail --silent --show-error --max-time 60 --retry 2 "$url" -o "$file.part"
        mv "$file.part" "$file"
        printf '%s' "$url" > "$file.url"
    fi
done < "$p/artifacts/era5-requests.txt"
# Raw responses contain variable timing metadata. Require exact projected values.
stage=$(mktemp -d "$p/raw/era-stage.XXXXXX")
(cd "$targets" && duckdb -no-agent -batch -bail -csv :memory: < "$sql/era5-spokane.sql") > "$stage/era5.csv"
(cd "$donors" && duckdb -no-agent -batch -bail -csv :memory: < "$sql/era5-donors.sql") > "$stage/donors.csv"
(
    cd "$stage"
    shasum -a 256 -c <<'CHECK'
11f4415e163aa1421818c82dfd6eb90fd50fa094c9fb3ba9a12098c3d2110cc2  era5.csv
a0c79d890b9bb89f027b60407b67d2ab546632310df369e739e94b366c62ee96  donors.csv
CHECK
)
for file in era5.csv donors.csv; do
    if test -e "$inputs/$file"; then
        cmp "$stage/$file" "$inputs/$file"
        unlink "$stage/$file"
    else
        mv "$stage/$file" "$inputs/$file"
    fi
done
rmdir "$stage"
