# Reproduce B3.8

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
a38=docs/work-packages/20261224-us-2027-b38/artifacts
"$py" "$b/preflight.py" | cmp - "$a38/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$e/test_persistence.py"
"$py" "$k/test_continuation.py"
"$py" "$r/test_monthly.py"
"$py" "$u/test_frequency.py"
"$py" "$a38/test_joint.py"
uvx ruff check "$a38"
uvx ruff format --check "$a38"
```

The comparison requires only the two [digest-pinned fit summaries](../../20261224-us-2027-b34/artifacts/design.md).
Never rebuild or substitute a daily snapshot. The first script fits
the frozen two-parameter correction and checks the reference scores.
The second uses SciPy 1.13.1 to solve the two equations simultaneously,
verify every training moment and out-of-block prediction, and describe
the difference from B3.6. It reads no reserved observations.

```bash
"$py" "$a38/joint.py" | cmp - "$a38/joint.json"
"$py" "$a38/check_joint.py" | cmp - "$a38/contrast.json"
```
