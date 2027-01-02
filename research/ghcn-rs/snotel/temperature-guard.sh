#!/bin/bash
# Run one child at a time. DuckDB's buffer budget excludes some allocations.
set -euo pipefail
export RAYON_NUM_THREADS=4 POLARS_MAX_THREADS=1
"$@" <&0 &
pid=$!
peak=0
while rss=$(ps -p "$pid" -o rss=); do
 if (( rss > peak ));then peak=$rss;fi
 if (( rss > 4194304 ));then
   echo "RSS exceeded 4 GiB on $1" >&2
   kill -KILL "$pid" 2>/dev/null || true
   wait "$pid" || true
   exit 1
 fi
 sleep 0.2
done
wait "$pid"
echo "$1 sampled peak RSS $((peak/1024)) MiB" >&2
