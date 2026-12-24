#!/usr/bin/env bash
# Run from the repository root. Only the explicit full mode needs private data.
set -euo pipefail
umask 077
d=$(dirname "$0")
py=${PYTHON:-python3}
export PYTHONPATH="$d" PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
"$py" "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" "$d/test_b3.py"
"$py" - <<'PY'
import json
from inputs import verified
from preflight import HERE
from verify_catalog import verify_public
verify_public(HERE)
for name,sha in json.loads((HERE/'fit_receipt.json').read_bytes())['digests'].items():
    if name not in ('matched.parquet','fit_reads.json'):
        verified(HERE,name,sha)
print('public checks passed')
PY
case "${1:-public}" in
    public) exit 0 ;;
    full) ;;
    *) echo 'expected public or full' >&2; exit 2 ;;
esac
out=$(mktemp -d "$HOME/.local/share/cligen-rs/B3-replay.XXXXXXXX")
echo "Private output $out"
"$py" "$d/develop.py" "$out/fit"
cmp "$d/fit_receipt.json" "$out/fit/fit_receipt.json"
"$py" "$d/catalog.py" "$out/fit" "$out/catalog"
"$py" "$d/verify_catalog.py" "$out/fit" "$out/catalog" "$out/summary"
for f in "$out"/summary/*; do
    cmp "$f" "$d/$(basename "$f")"
done
echo "full replay matched"
