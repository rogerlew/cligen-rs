# Reproduce B3.6

Use the [B3.5 environment](../../20261224-us-2027-b35/artifacts/replay.md)
on Linux with assertions enabled. From the checkout root run the following.
The preflight and fixtures require no private data.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
d=docs/work-packages/20261224-us-2027-b33/artifacts
e=docs/work-packages/20261224-us-2027-b34/artifacts
k=docs/work-packages/20261224-us-2027-b35/artifacts
r=docs/work-packages/20261224-us-2027-b36/artifacts
"$py" "$b/preflight.py" | cmp - "$r/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
"$py" "$r/test_monthly.py"
uvx ruff check "$r"
uvx ruff format --check "$r"
```

The comparison requires only the two [digest-pinned fit summaries](../../20261224-us-2027-b34/artifacts/design.md).
Never rebuild or substitute a daily snapshot. The first script verifies
the target against the individual grid depth summaries, then evaluates
the frozen comparisons. The second aggregates the descriptive monthly
breakdown and checks the pooled results against the first report.

```bash
"$py" "$r/monthly.py" | cmp - "$r/monthly.json"
"$py" "$r/by_month.py" | cmp - "$r/by_month.json"
```
