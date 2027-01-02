#!/bin/bash
set -euo pipefail
v=$PWD/research/ghcn-rs/solar-forcing
phase=$2
case $phase in
 dev) n=106; accepted=2768863; filter="fold IN ('0','1','2','3','4')";;
 confirm) n=18; accepted=472549; filter="fold='confirm'";;
 *) exit 1;;
esac
cd "$1"
(cd runs/10;shasum -a256 -c "../../$phase.sha256" >/dev/null)
sed "s|@FILTER@|$filter|g;s/@P@/$phase/g;s/@N@/$n/g;s/@ACCEPTED@/$accepted/g" "$v/score.sql" |
 duckdb -no-agent -csv -batch -bail -readonly archive.duckdb
