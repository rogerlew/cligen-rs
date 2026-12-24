# Reproduction and retention

Use the repository root at this package revision, Linux x86_64, rustc
and Cargo 1.92.0, locked libm 0.2.16, CPython 3.12.3, PyArrow 16.1.0,
NumPy 1.26.0, SciPy 1.13.1, pandas 2.2.2, MetPy 1.6.2, Pint 0.23,
netCDF4 1.7.3, cftime 1.6.3, pyproj 3.7.1, rasterio 1.3.10 and
requests 2.32.4. The operator host used /workdir/wepppy/.venv/bin/python.
The study producer is [prepare.py](prepare.py) at 2b553d5, with its own
SHA-256 in each receipt. [setup.sh](setup.sh) extracts provider routines
from WEPPpy 5cadfcc7e043dbe95c93381aa0b4c00e4d65f077. It substitutes the
standalone exception types. The local harness supplies transport, requests
all seven PRISM fields and never runs the WEPPpy dew-point writer.
The [Rust harness](kernel.rs) uses unchanged solar_rmx and saturation
bodies from cligen-rs 329953b and the original f32 latitude initialization.

Keep the source snapshot and companions in the operator's private
`~/.local/share/cligen-rs/A4b-X1/` directory. The study work area is
`target/study/` in the isolated research worktree. Use a new worktree
with an empty target for a replay. Copy only source artifacts for a
clean rebuild. Do not publish daily rows, temporary links, tickets,
or archives. Authority, attribution and terms are in [freeze.md](freeze.md).
The Git receipts are aggregate records. Live services can revise files
and response headers, so a new fetch is a new source snapshot even
when cell values match. Do not replace the sealed receipts.

```bash
set -euo pipefail
umask 077
d=docs/work-packages/20261224-a4b-stochastic-calibration/artifacts
t="$PWD/target/study"
archive="$HOME/.local/share/cligen-rs/A4b-X1"
export PYTHONDONTWRITEBYTECODE=1 PYTHONPATH="$t:$d"
py=/workdir/wepppy/.venv/bin/python
bash "$d/setup.sh" /workdir/wepppy
"$py" "$d/preflight.py" > "$t/synthetic.json"
cmp "$d/synthetic.json" "$t/synthetic.json"
cp -a "$archive/sample" "$archive"/*.zip "$t/"
"$py" "$d/sample.py" > "$t/sample.json"
cmp "$d/sample.json" "$t/sample.json"
"$py" "$d/contract.py" > "$t/vectors.json"
cmp "$d/vectors.json" "$t/vectors.json"
```

For each phase in order (dev, fish), copy only the indicated role
from the archive. Compare the reviewed receipt **before** either fit
or comparison. There were no native missing measurements. Both adapters
reject incomplete extractions, unexpected fill values, missing columns
and invalid geometry. Explicit source eligibility is the complete-row
check plus the X1 exclusion screen. This pilot does not admit new
missing-data conventions.

```bash
for phase in dev fish; do
    sites=(new-meadows-id mt-wilson-ca)
    if [[ "$phase" == fish ]]; then sites=(fish-springs-ut); fi
    for role in 0 1; do
        window=fit
        if [[ "$role" == 1 ]]; then window=temporal_validation; fi
        mkdir -p "$t/prism/$phase"
        cp -a "$archive/prism/$phase/$window" "$t/prism/$phase/"
        for site in "${sites[@]}"; do
            mkdir -p "$t/gridmet/$site"
            cp -a "$archive/gridmet/$site/$window" "$t/gridmet/$site/"
        done
        "$py" "$d/prepare.py" "$phase" "$role"
        "$py" "$d/review.py" "$phase" "$role"
        cmp "$t/$phase-$window.json" "$d/$phase-$window.json"
        if [[ "$role" == 0 ]]; then
            for run in first second; do
                "$py" "$d/fit.py" "$phase" "$run"
                cmp "$t/runs/$phase/$run/seal.json" "$d/$phase-seal.json"
            done
            diff -qr "$t/runs/$phase/first" "$t/runs/$phase/second"
        fi
    done
    "$py" "$d/compare.py" "$phase"
    cmp "$d/$phase-comparison.json" "$t/$phase-comparison.json"
    cmp "$d/$phase-monthly.jsonl" "$t/$phase-monthly.jsonl"
    "$py" "$d/audit.py" "$phase"
done
```

## Original acquisition sequence

On 2026-12-24 UTC use [PRISM Group, Oregon State University](https://prism.oregonstate.edu/)
and [gridMET, John Abatzoglou](https://doi.org/10.1002/joc.3413).
The [PRISM terms](https://prism.oregonstate.edu/terms/) and
[gridMET terms](https://developers.google.com/earth-engine/datasets/catalog/IDAHO_EPSCOR_GRIDMET#terms-of-use)
apply. The [sample qualification](sample.json) used the seven native
grids, EPSG:4269 cell r596c1048, 1,179 m. On a fresh acquisition use
these commands in place of copying archived files. Keep the same
sequence of reviewed gates and use new receipt identities.

```bash
"$py" "$d/acquire.py"
for f in ppt tmin tmax tdmean vpdmin vpdmax soltotal; do
    curl -fsSL -D "$t/$f.headers" "https://services.nacse.org/prism/data/get/us/800m/$f/19840229" -o "$t/$f.zip"
done
# After qualification, at each phase and role inside the loop above
"$py" "$d/acquire.py" "$phase" "$role"
"$py" "$d/grid.py" "$phase" "$role"
# Once during dev fit qualification
"$py" "$d/recheck.py"
for f in vpdmin vpdmax; do
    curl -fsSL -D "$t/check-$f.headers" "https://services.nacse.org/prism/data/get/us/800m/$f/20071229" -o "$t/check-$f.zip"
done
```

The sample and native grid checks use the printed precision and the
pixel window in sample.py. Daily inventory responses preserve the
release date, revision count and official URL at each date. The gridMET
aggregate NCSS files with metadata dated March 3, 2026 use the nearest
center (EPSG:4326) and packed integer fields with native fill 32767.
Retain netCDF4 automatic scale and offset decoding. Compute dew point
with MetPy from the unfloored temperature and humidity means, then check
via the alternate Kelvin and dimensionless-RH vapor pressure path within
1e-10 °C. No inference about existing cache contents follows.

After both phases run the supplemental wet-depth bounds check.

```bash
"$py" "$d/support.py"
cmp "$t/range.json" "$d/range.json"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The independently reconstructed study directory matched both phase
seals, monthly diagnostics and comparison records. Both audits passed.
The archive's SHA256SUMS file has SHA-256
`f2a3ea5e7421d40dea85dcde9e2d9d89259a66126fb1236c29eaab6c12364f78`.
Verify from the archive root with `sha256sum -c --quiet SHA256SUMS`.
Use `runs/{dev,fish}/first/<site>-<product>/station.weather.{json,parquet}`
as the paired A4c inputs. The second copies are identical. The developer
gates passed twice with 256 tests passing, 10 ignored and no failures.
No production functions changed. The public CI also runs coverage and
CRAP on the protected pull request.
