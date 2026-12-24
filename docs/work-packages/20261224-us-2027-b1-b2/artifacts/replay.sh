#!/usr/bin/env bash
# Offline reconstruction in a clean checkout. B12 contains inputs from acquire.sh.
set -euo pipefail
umask 077
d=$(dirname "$0")
: "${B12:?set B12 to the private snapshot directory}"
py=${PYTHON:-python3}
export PYTHONPATH="$B12:$d" OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
"$py" "$d/calendar_check.py" | cmp - "$d/preflight.json"
"$py" "$d/test_evidence.py"
"$py" "$d/stations.py"
"$py" "$d/dependencies.py"
"$py" "$d/grid.py"
for source in gridmet daymet ghcn prism; do
    "$py" "$d/audit.py" "$source"
done
"$py" "$d/lattice.py" | cmp - "$d/lattice.json"
"$py" "$d/report.py"
"$py" "$d/months.py"
"$py" "$d/verify.py" | cmp - "$d/verification.json"
git diff --exit-code HEAD -- "$d"
