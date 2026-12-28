#!/bin/sh
# Spokane shares its target cell with the regional run.
set -eu
test "$#" -eq 1 || { echo 'usage: stage-spokane.sh FIXTURE' >&2; exit 2; }
research/ghcn-rs/stage-weather.sh "$1" era5
research/ghcn-rs/stage-weather.sh "$1" era5-donors
