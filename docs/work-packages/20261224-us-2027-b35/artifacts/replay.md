# Reproduce B3.5

Use the [B3 environment](../../20261224-us-2027-b3a-b3b/artifacts/replay.md)
with assertions enabled on Linux. Run from the repository root using
CPython 3.12, NumPy 1.26.0, pandas 2.2.2 and PyArrow 16.1.0.
Preflight and fixtures use no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
d=docs/work-packages/20261224-us-2027-b33/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
k=docs/work-packages/20261224-us-2027-b35/artifacts
"$py" "$b/preflight.py" | cmp - "$k/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
uvx ruff check "$k"
uvx ruff format --check "$k"
```

The numerical portion requires only the [pinned development summaries](../../20261224-us-2027-b34/artifacts/design.md).
Do not rebuild the snapshot or substitute daily records. Keep the original
numerical environment for byte identity. The first comparison reproduces
all frozen decisions. The second checks them by separate arithmetic and
records the exploratory count of subsets reaching the gain threshold.

```bash
"$py" "$k/continuation.py" | cmp - "$k/continuation.json"
"$py" "$k/verify.py" | cmp - "$k/sensitivity.json"
```
