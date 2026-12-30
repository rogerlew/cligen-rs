#!/bin/bash
set -euo pipefail
export LC_ALL=C
repo=$PWD
pkg=$repo/docs/work-packages/20261229-snotel
mkdir "$1"
cd "$1"
ln -s "$pkg/raw" base
duckdb -bail -list :memory: < "$repo/research/ghcn-rs/snotel/screen-input.sql"
shasum -a256 -c "$pkg-screen/artifacts/source.sha256"
