#!/usr/bin/env bash
# Copy only the seven published-model inputs to a private staging directory.
set -eo pipefail
umask 077
root=$1
dest=$2
mkdir "$dest"
cp "$root/B3-1/catalog/details.parquet" "$dest/"
cp "$root/B38-promotion/science/rain.parquet" "$dest/2027.b6.2.parquet"
sources=(period-fix positive-events elevations/one single-source/final dew-selection/one)
for i in "${!sources[@]}"; do
    cp "$root/B310-1/${sources[$i]}/science/parameters.parquet" "$dest/2027.b6.$((i+3)).parquet"
done
