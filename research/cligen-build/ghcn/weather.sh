#!/bin/bash
# Use the original numerical recipes, bypassing acquisition and publication.
set -euo pipefail
cd weather
legacy=$g/station-expanded
case $1 in
 stage|solar|wind|thermal)
    ghcn-expanded "$1" ;;
 vectors)
    # Recompute simultaneous speed/direction matches from the station reports.
    export src=$legacy
    sed -n '/^old=/,$p' "$legacy/vectors.sh" |bash -euo pipefail
    sed -n '/^duckdb -list -bail :memory:/,/^SQL$/p' "$legacy/run.sh" |bash -euo pipefail ;;
 publish)
    mkdir -p output
    cmp "$legacy/sensor-review.csv" "$data/ghcn.exceptions/sensor-review.csv"
    export src=$legacy PRUNE_OUTPUTS=0
    sed -n '/^db=output/,$p' "$legacy/publish.sh" |bash -euo pipefail ;;
 *) exit 1 ;;
esac
