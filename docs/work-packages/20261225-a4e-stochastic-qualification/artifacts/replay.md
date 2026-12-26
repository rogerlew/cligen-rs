# Forest replay and evidence ledger

## Use a climate

Run on forest under the owning account. The verified root is
`/home/roger/.local/share/cligen-rs/A4e-X1/first/forest`. Append
`136` for original or `137` for K10, then `control`, `center` or
`dew`. Use `tahoe.cli`. Read the adjacent QUALITY.md and quality.json.
Only the control has a public-format v2 companion. Keep the complete
folder private. Every forcing carries a [digest](delivery.json).

```bash
set -euo pipefail
umask 077
cd /home/workdir/cligen-rs-integration
e=docs/work-packages/20261225-a4e-stochastic-qualification/artifacts
x=$HOME/.local/share/cligen-rs/A4e-X1
/workdir/wepppy/.venv/bin/python "$e/verify_delivery.py" "$x/first"
out=$(mktemp -d "$x/test.XXXXXXXX")
cd "$x/first/forest/136/center/HD"
/home/workdir/wepp-forest-rs/target/release/wepp-forest-rs hillslopes "$out/out" p195.run.toml p417.run.toml
cmp out/interchange/H.wat.parquet "$out/out/interchange/H.wat.parquet"
cmp out/interchange/H.pass.parquet "$out/out/interchange/H.pass.parquet"
```

Use D or S for legacy RST, HD or HS for hourly Harder–Pomeroy,
distributed or standard. The example reproduced both files. Keep
output outside the sealed decks. The [probe](probe.py) copies pinned
Forest source using git show at 608854993029a02686af38d1c833045be8575bef.
It ignores local edits, instruments the private winter split following
S14 and links the two pinned local reader libraries. The actual runs
use stock 1.3.3 SHA-256
`4c2421ea1dc42c8d2cb5893f9ac447b122954ab3ebbe43e6200ca00f4c12d7ed`.
Continuous driver → compatibility parser (13th token) → shared daily
forcing → winter.rs receiving-day tdpt → phase.rs snow_fraction.
The same scalar enters melt. The [decks](forest.py) preserve −1.5 °C
RST, 100/250 kg/m³ densities and zero HP offset. The [check](snow.py)
uses actual opening snow by element, constant cover, received P and
liquid RM, area-weighted SWE and H.pass runvol m³ ×1000 / area m².
No calibration, archived fit or connected watershed execution.

## Repeat the study

Use Linux x86_64, rustc and cargo 1.92.0, locked dependencies,
CPython 3.12.3, NumPy 1.26.0, pandas 2.2.2, PyArrow 16.1.0 and
the [A4b environment](../../20261224-a4b-stochastic-calibration/artifacts/replay.md).
Preserve Git history through 6357c9f and WEPPpy 5cadfcc7. The
[bootstrap](bootstrap.sh) keeps the two identical CLIGEN binaries
separate, SHA-256
`9dbe725b74f69000608e58f602e034673af1acd9c99e95097d27f0d79599b719`.
The isolated historical export uses its own target for A4b's exact
solar and saturation kernels. No custom RUSTFLAGS, fast math, new
Fortran build or modification to generator code. Match [source hashes](source.sha256)
and vectors. Binary hashes can include absolute build paths. The run
identity binds the algorithm and pinned kernel vectors. Original
artifacts, compilers and helper build identities are in the private
root, including probe/build.json and the [review record](review.md).

Use an unused A4e- name. The wrapper runs the stages exercised during
execution. It needs the private receipts below, no fresh data. The
historical harness stages its own fixed relative paths. A failed
comparison ends the script. Retain it and retry with a fresh name.

```bash
set -euo pipefail
umask 077
cd /home/workdir/cligen-rs-integration
e=docs/work-packages/20261225-a4e-stochastic-qualification/artifacts
sha256sum --quiet -c "$e/source.sha256"
bash "$e/replay.sh" A4e-repeat-01
export CARGO_TARGET_DIR=$HOME/.local/share/cligen-rs/A4e-repeat-01/build
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The historical [A4d replay](../../20261224-a4d-stochastic-evaluation/artifacts/replay.sh)
compares both matrices, manifests, per-case scores, warnings,
diagnostics, decision and tables. Run the complete wrapper to preserve
the sequence. Repeating individual scripts in an existing study may
fail because their outputs already exist. The [fast verifier](verify_delivery.py)
only reads existing records.

## Allowed sources and exposure

All local paths below are relative to ~/.local/share/cligen-rs.

- A4b-X1 and A4c-X1 companions and executable, A4d-X1 checksums,
  archived point and gridded records, harder-pomeroy-20261225/tahoe.
  [Prior receipts and terms](../../20261224-a4d-stochastic-evaluation/artifacts/replay.md)
  fix the daily masks, GHCN-D quality flags and dates, gridMET
  nominal 07 UTC boundary, hourly NASA POWER LST, attribution and
  exposures. No extension to new dates of any of those point records.
- B310-1/dew-selection/stage/2027.b6.7 and its archive, [B3.8
  identities](../../20261225-us-2027-dew-point/artifacts/releases.json),
  one/science/parameters.parquet and locations.json, B12-1/us/ca048758.par.
  All four stations retain original location, elevation, historical
  storm and wind rows. Their three grids contribute to temperature
  and solar in PRISM, gridMET, Daymet proportions 1:1:2. Temperature
  uses the recorded −0.003 °C/m adjustment bounded at ±200 m.
  The rain family uses 3:1:4, totals 3:1:0, wet-after-wet counts
  3:0:4. Scalar dew uses 75% PRISM and 25% gridMET specific humidity.
  Mt Wilson January thermal overlap has 29 years. The [native
  estimates](../../20261225-us-2027-single-source/artifacts/acquisition.md)
  retain each source calendar and complete months. Daymet has 10,950
  native dates, including February 29 and excluding leap December 31.
  No station refit here.
- [Grid selection](admission.json) pins B12-1/prism (1996–2020) and
  B310-1/prism (2021–25) jobs 0, 1000 and 2000 by year. Check full
  file digests, parse only the four specified cells. Daily labels end
  at 12 UTC. Validate fields in ppt, Tmin, Tmax, solar, TD, VPDmin,
  VPDmax order, mm/day, °C, MJ/m²/day and Pa. New fit uses only PRISM.
  US source notice travels with each delivery. Credit PRISM Group,
  Oregon State University ([terms](https://prism.oregonstate.edu/terms/)),
  John Abatzoglou gridMET, Thornton et al. Daymet V4 R1 and USDA ARS
  legacy CLIGEN public domain data, per the pinned SOURCES.md. All
  daily study material and donor histories stay private.
- A4e-X1/hourly-review retains the NOAA NCEI [ISD metadata](https://www.ncei.noaa.gov/pub/data/noaa/)
  isd-history.csv, isd-inventory.csv, isd-format-document.pdf,
  HEAD receipt and 18 exact public US [Global Hourly](https://registry.opendata.aws/noaa-isd/)
  station objects, acquired 25 December 2026. [Screen](screen.json)
  and [object receipts](hourly.json) include dates, QC, missingness,
  units through [decoder](hourly.py) and the single inventory
  discrepancy. MSHR and GHCN inventory are metadata only. Preserve
  KMWS sole identifier and shared predictor exposure. Do not splice
  alternate IDs. No reserved calibration, B5 evaluation, USCRN,
  A9 or A10 confirmation weather reads.

## How to inspect a result

[Summary hashes](checks.json) apply within both first and second.
[Parents](parents.json) gives all requested case identities and
warning counts. Full logs and source spec are under parents/INDEX.
Original and rescore use the same historic weather. The next four
folders are station, refit, center and balance. The first two use
the original A4c sampler. Study metadata and `manifest.json` bind
inputs, profiles, draws and methods. `scores.json` preserves A4d's
keys a4a for parent and a4c for the tested arm. In `cases.json` see
every scenario and rejection. In each successful core case see
`monthly.json` for both 12-month vectors and `additional.json` at
the run root for seasonal and moisture disclosures. Scoring groups
retain the historical rule separately. No quality acceptance score
is used in delivery.

[Group CSV](groups.csv) gives medians of absolute monthly errors,
median paired differences and extremes of the paired differences.
Power counts show fields improved out of seven. `cold_gt` and
`warm_gt` count strict scalar saturation exceedances. [Seasons](seasons.csv)
pool related trajectories descriptively. Wet depth is positive,
cold and warm use Tmin ≤0 and ≥10 °C, near uses midpoint within
±2 °C. [Snow](snow.csv) depth totals in mm cover 46 years, means
cover water years 1981–2025, timing starts October 1. Near counts
refer to winter-dispatched wet hours, weighted by element area.
Supersaturated counts mean scalar dew above hourly air before bounding.
