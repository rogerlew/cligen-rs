#!/bin/bash
# Run from repository root with an unused target/a4d directory.
set -euo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
d=$(dirname "$0")
t=target/a4d
archive="$HOME/.local/share/cligen-rs/A4d-X1"
py=${1:?Python interpreter}
test ! -e "$t"
mkdir -p "$t"
cp "$archive"/*.dly "$archive"/*.meta "$archive"/*-{id,ca,ut}.json "$t/"
"$py" "$d/inputs.py"
cmp "$d/inputs.json" "$t/inputs.json"
"$py" "$d/matrix.py" first second
cmp "$d/manifest.json" "$t/first/manifest.json"
"$py" "$d/diagnose.py" > "$t/domain.json"
cmp "$d/domain.json" "$t/domain.json"
"$py" "$d/check_matrix.py" > "$t/checks.json"
cmp "$d/checks.json" "$t/checks.json"
for r in first second; do
    "$py" "$d/score.py" "$r"
    cmp "$d/scores.jsonl" "$t/$r/scores.jsonl"
done
cmp "$t/first/reference.json" "$t/second/reference.json"
"$py" - "$t/first/reference.json" "$d/reference.jsonl" <<'PY'
import json,sys
ref=json.load(open(sys.argv[1]))
checks=[json.loads(line) for line in open(sys.argv[2])]
if len(checks)!=12 or any(ref[x["site"]][x["product"]]!=x["report"] for x in checks):
    raise ValueError("reference drift")
PY
"$py" "$d/decide.py" > "$t/decision.json"
"$py" "$d/verify.py" > "$t/verification.json"
"$py" "$d/tables.py" > "$t/tables.md"
for f in decision.json verification.json tables.md; do cmp "$d/$f" "$t/$f"; done
cat "$t/verification.json"
