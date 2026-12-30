#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
cd "$src/../../.."
export PATH=$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH
cd docs/work-packages/20261230-ghcn-rain-partial/raw/"$1"
mkdir -p ../../artifacts
sed "s/@SET@/$1/g" "$src/report.sql" | duckdb -bail -list :memory:
