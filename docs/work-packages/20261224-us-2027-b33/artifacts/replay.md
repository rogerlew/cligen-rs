# Reproduce B3.3

Use the cligen-rs checkout on Linux with the [B6 Python environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md)
and assertions enabled. The public fixture test needs no private data.
The scientific comparison requires only the B6-1/science/fit.parquet
object in the original operator data directory. It checks the [pinned
digest](design.md) before decoding and uses the existing fit partitions.
Never rebuild the snapshot, scan the data root or substitute daily files.

From the checkout root run the following with CPython 3.12, pandas 2.2.2,
NumPy 1.26.0 and PyArrow 16.1.0. All outputs below are aggregate only.

```bash
set -eo pipefail
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
d=docs/work-packages/20261224-us-2027-b33/artifacts
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
py=/workdir/wepppy/.venv/bin/python
"$py" "$b/preflight.py" | cmp - "$d/preflight.json"
"$py" "$d/test_constraint.py"
"$py" "$d/constraint.py" | cmp - "$d/balance.json"
"$py" "$d/diagnose.py" | cmp - "$d/diagnosis.json"
uvx ruff check "$d"
uvx ruff format --check "$d"
```

The two reports have different purposes. The first reproduces the frozen
decisions. The second explains the sign and size of the mean errors
after scoring. Its 10% frequency split never changes an estimate or gate.
The separate numerical fixture iterates one day at a time and checks the
closed-form calendar propagation on stationary and seasonal examples.
