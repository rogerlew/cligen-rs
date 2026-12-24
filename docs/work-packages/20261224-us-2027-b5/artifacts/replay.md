# Reproduce B5-1

Work from the repository root with the B5 checkout and Linux x86-64.
Use CPython 3.12.3 with NumPy 1.26.0, PyArrow 16.1.0, pandas 2.2.2,
DuckDB 1.1.1 and orjson 3.11.5. Keep assertions enabled. No network
service or production input change is needed.

## Public checks

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
t=tools/us2027_b5
d=docs/work-packages/20261224-us-2027-b5/artifacts
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
"$py" "$b/preflight.py" | cmp - "$d/preflight.json"
"$py" "$t/boundary.py" | cmp - "$d/scope.json"
"$py" -m unittest discover -s "$t"
"$py" "$t/verify.py"
uvx ruff check "$t"
uvx ruff format --check "$t"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expect 11 tests, a passing aggregate check and exact scope and calendar
receipts. No production Rust change requires additional coverage gates.

## Private execution

The original workspace is under the cligen-rs user data directory in
B5-1. Keep it intact. Use a fresh private workspace on an authorized
replay host with the original B4-1/archive and allowlisted B12-1 objects
at their canonical locations. No directory scan, rebuild, alternate
archive or replacement download. Never copy these trees into a checkout.
Use the exact [build](build.json) including the original binary if a
different build path or linker changes its digest. The commands below
use the same variables as the public checks.

### Paired generator comparison

```bash
h="$HOME/.local/share/cligen-rs/B5-1"
mkdir -m 700 "$h"
cargo build --release --locked -j 12
"$py" "$t/prepare.py"
"$py" "$t/simulate.py" runs --workers 40
"$py" "$t/simulate.py" repeat --workers 20
for output in summary resummary; do
    "$py" "$t/generation.py" "$output"
    for file in simulation.json departure.csv extremes.csv qc.csv; do
        cmp "$h/$output/$file" "$d/$file"
    done
done
```

Use fewer workers on a smaller machine. The two input transports,
read receipts and compact private results remain outside Git. Each
station result stores arm arrays ordered by horizon, then burn in
[fixture](fixtures.json) order. Each monthly pair is effective target
then generated value in comparison units. The run also stores CLI,
quality and provenance digests, QC events and annual summaries. Scratch
climates are temporary. The repeat compares all settings for the
prespecified station subset, including climate, report and provenance
digests. The full summary is recomputed twice. Never reroll failures.

On interruption retain the incomplete run and logs. Verify the original
input index and release binary, then use the same command with
`--resume` only for that incomplete directory. The job records the
completed-set digest, repeats the all-E control and starts missing station
bundles from their original burns. Only complete bundles enter summaries.
A finished digest manifest prevents resumption. Preserve the original
[restart evidence](restart.json) separately from clean replay results.

### Restricted geographic comparison

Only the separately [authorized transfer and exact replay](access.md)
may run these steps. The operator decision must precede a private
owner-only approval.json under B5-1 matching the approval_scope object
in scope.json. This records consent and cannot confer it. Stop if
authority or any required input is unavailable. Do not rerun B1 or B3.

```bash
for run in transfer recheck; do
    "$py" "$t/transfer.py" "$run"
    "$py" "$t/score.py" "$run"
    for file in eligibility.csv errors.csv grade_errors.csv gradient.csv poor.csv gates.json; do
        cmp "$h/$run/$file" "$d/$file"
    done
done
"$py" "$t/audit.py" | cmp - "$d/reads.json"
```

Each successful run contains a private access log, matched rows and masks
with bit zero for 1991. Rain counts follow PRISM, gridMET, Daymet, GHCN
order and give wet days, prior wet, prior dry, wet after wet and wet after
dry. Preserve every failed access log. Compare identical keys and inputs
before retry. Never expand the permission set. Keep all private CSVs and
unredacted diagnostics outside public artifacts.
