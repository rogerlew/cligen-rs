#!/bin/bash
set -euo pipefail
src=$(dirname "$0")
for network in ghcn snotel;do
 if [[ $network == ghcn ]];then db=$2;else db=$3;fi
 echo "$network"
 sed -e "s|@stations@|$1/$network.csv|g" "$src/calendar.sql" |
   duckdb -readonly -bail -list "$db"
done
