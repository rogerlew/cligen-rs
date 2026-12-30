#!/bin/bash
# The work tree belongs to a single attempt. Inputs are mounted read-only.
set -euo pipefail
export LC_ALL=C POLARS_MAX_THREADS=1 RAYON_NUM_THREADS=${CLIGEN_RAYON_WORKERS:-8}
echo "stage=$3 rayon=$RAYON_NUM_THREADS polars=$POLARS_MAX_THREADS" >&2
source_dir=$1
export data=$2 g=$source_dir/recipes src=$source_dir/adapter
export PATH="$source_dir/tools:/usr/bin:/bin:/usr/sbin:/sbin"
export HOME=$PWD/temp TMPDIR=$PWD/temp
case $3 in
  screen) ghcn-hourly hourly screening --screen-only ;;
  intake) bash "$src/roster.sh" ;;
  population) bash "$src/population.sh" ;;
  stage|vectors|solar|wind|thermal|publish) bash "$src/weather.sh" "$3" ;;
  controls|extract|ingest|model) bash "$src/rain.sh" "$3" ;;
  i7) bash "$src/assemble.sh" i7 ;;
  archive)
    for op in assemble finish check; do bash "$src/assemble.sh" "$op"; done ;;
  *) exit 1 ;;
esac
