# Reproduce B3.7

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
u=docs/work-packages/20261224-us-2027-b37/artifacts
"$py" "$b/preflight.py" | cmp - "$u/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
"$py" "$r/test_monthly.py"
"$py" "$u/test_frequency.py"
uvx ruff check "$u"
uvx ruff format --check "$u"
```

The comparison requires only the two [digest-pinned fit summaries](../../20261224-us-2027-b34/artifacts/design.md).
Never rebuild or substitute a daily snapshot. The first script checks the
frozen comparison, including both annual recurrences and the source
ranking sensitivity. The second is a separate exploratory decomposition.
Neither reads reserved observations.

```bash
"$py" "$u/frequency_test.py" | cmp - "$u/frequency.json"
"$py" "$u/diagnose.py" | cmp - "$u/diagnosis.json"
```
