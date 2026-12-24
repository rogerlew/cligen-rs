#!/bin/bash
# Run from repository root with a fresh subdirectory name and Python.
set -euo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1
d=$(dirname "$0")
run=${1:?new run name}
py=${2:?python interpreter}
[[ "$run" =~ ^[a-zA-Z0-9_-]+$ ]]
t=target/a4c
out="$t/$run"
test ! -e "$out"
"$py" "$d/preflight.py" > "$t/$run-inputs.json"
cmp "$d/inputs.json" "$t/$run-inputs.json"
"$py" "$d/control.py" "$run"
"$py" - "$d/controls.json" "$out/controls.json" <<'PY'
from pathlib import Path
import sys,json
original,current=[json.loads(Path(p).read_bytes()) for p in sys.argv[1:]]
if original['cases']!=current['cases']:
    raise ValueError('control mismatch')
print('A4a executable SHA-256',current['binary_sha256'])
PY
"$py" "$d/joint.py" "$run"
cmp "$d/seal.json" "$out/seal.json"
"$py" "$d/audit.py" "$run" > "$out/audit.json"
cmp "$d/audit.json" "$out/audit.json"
"$py" "$d/evaluate.py" "$run"
"$py" "$d/verify.py" "$run" > "$out/precision.json"
for f in quality.json monthly.jsonl precision.json; do
    cmp "$d/$f" "$out/$f"
done
echo 'Verified controls, joint outputs, audit and quality reports'
