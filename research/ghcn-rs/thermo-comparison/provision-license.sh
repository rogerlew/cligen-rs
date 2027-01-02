#!/bin/bash
# Install in a disposable benchmark runtime only. Do not change the upstream CLI.
set -euo pipefail
rt=$1
marker=$HOME/.config/cligen-rs/weppcliff-benchmark-2.1.1
test -x "$rt/bin/weppcliff"
test -d "$rt"/lib/python*/site-packages/weppcliff-2.1.1.dist-info
grep -Fxq 'WEPPCLIFF 2.1.1 local benchmark and synthetic preflight -la y' "$marker"
mkdir -p "$rt/bench"
cp "$(dirname "$0")/benchmark-cli.sh" "$rt/bench/weppcliff"
chmod 700 "$rt/bench/weppcliff"
