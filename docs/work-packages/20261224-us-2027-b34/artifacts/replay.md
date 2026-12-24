# B3.4 replay

Use the [B3 environment](../../20261224-us-2027-b3a-b3b/artifacts/replay.md)
on Linux with assertions enabled, NumPy 1.26.0, pandas 2.2.2 and PyArrow
16.1.0. From the checkout root run the following. The preflight and
synthetic fixtures use no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
"$py" "$b/preflight.py" | cmp - "$e/preflight.json"
"$py" "$e/test_persistence.py"
uvx ruff check "$e"
uvx ruff format --check "$e"
```

Numerical replay reads the two digest-pinned [fit files](design.md)
under the operator data directory. Never substitute other files or
rebuild a snapshot. Output contains aggregate probabilities only.

```bash
"$py" "$e/persistence.py" | cmp - "$e/persistence.json"
```

Use the original numerical environment for byte-level comparison.
Other linear algebra libraries may differ in the last digits. The
fixtures independently compare against direct integer counts for
5,000 synthetic cases and check tied and inconsistent probabilities.
