#!/bin/bash
# Stage public metadata and the screened development cohort. Run from repo root.
set -euo pipefail
v=$PWD/research/ghcn-rs/wind
h=$PWD/docs/work-packages/20261226-ghcn/raw/hourly
mask=$h/national/mask-1397b0e217b4e086
cd "$1"
sed "s|@DEV@|$mask/dev|" "$v/roster.sql" |duckdb -no-agent -bail -csv :memory: >roster.csv
awk -F, 'NR>1{s+=$2}END{exit !(NR==242 && s==5547736)}' roster.csv
awk 'NR==FNR{a[substr($1,1,11)];next} $1 in a{print $1,$2,$3,$4,$5}' roster.csv "$h/ghcnh-station-list.txt" >sites
awk '$1!~/^USL/&&$1!="USW00000412"' sites >land
test "$(wc -l < land)" -eq 170
awk -v h="$h" '{for(y=2019;y<=2022;y++)print h "/parquet/" y "/GHCNh_" $1 "_" y ".parquet"}' land |
 while read -r file; do if test -f "$file";then echo "$file";fi;done >raw-files
sed "s|@DEV@|$mask/dev|" "$v/stage.sql" |duckdb -no-agent -bail -csv :memory: >stage.log
test -s huc.geojson || curl -fsSL --retry 3 'https://hydro.nationalmap.gov/arcgis/rest/services/wbd/MapServer/1/query?where=1%3D1&outFields=huc2,name&outSR=4326&maxAllowableOffset=0.001&f=geojson' -o huc.geojson
echo "id,y,x,height,state" >loc.csv
tr ' ' ',' <sites >>loc.csv
ogr2ogr -f GPKG huc.gpkg huc.geojson -nln basins
ogr2ogr -update -f GPKG huc.gpkg loc.csv -oo X_POSSIBLE_NAMES=x -oo Y_POSSIBLE_NAMES=y -nln sites -a_srs EPSG:4326
ogr2ogr -f CSV basin.csv huc.gpkg -dialect sqlite -sql 'SELECT id, max(huc2) as basin, count(huc2) as hits from sites LEFT JOIN basins on ST_Intersects(sites.geom,basins.geom) group by id order by id'
bash "$v/terrain.sh" "$h/../ned1/2024/ned1-2024.vrt"
duckdb -no-agent -csv -bail wind.duckdb <"$v/split.sql"
mkdir -p met
awk '{x=int(($3+180)*4);y=int(($2+90)*4); for(i=0;i<2;i++)for(j=0;j<2;j++)print y+i,x+j}' sites | LC_ALL=C sort -u >met/cells
test "$(wc -l < met/cells)" -eq 864
