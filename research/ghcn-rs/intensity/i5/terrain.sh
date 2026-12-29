#!/bin/bash
# Sample the same five positions per development station in fixed order.
set -euo pipefail
export LC_ALL=C
vrt=$1
shasum -a 256 "$vrt" | grep -q '^9b141080f1cd83bf7040178e5763429851786299eabdce9299343526e4d49e50 '
awk -F, 'BEGIN{rad=atan2(0,-1)/180; dy=10/(6371*rad)}
  NR>1{dx=dy/cos($2*rad)
       printf "%.9f %.9f\n%.9f %.9f\n%.9f %.9f\n%.9f %.9f\n%.9f %.9f\n",$3,$2,$3+dx,$2,$3-dx,$2,$3,$2+dy,$3,$2-dy}' cells.csv > offsets.txt
gdallocationinfo -wgs84 -valonly "$vrt" <offsets.txt > heights.txt
test "$(wc -l < heights.txt)" -eq 590
paste -d, <(tail -n+2 cells.csv | cut -d, -f1) <(paste -d, - - - - - <heights.txt) > heights.csv
