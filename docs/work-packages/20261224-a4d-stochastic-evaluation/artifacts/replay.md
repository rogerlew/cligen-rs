# A4d replay and source ledger

## Environment and identities

Use the campaign repository root, Rust 1.92.0 with Cargo.lock,
Linux x86_64, CPython 3.12.3, NumPy 1.26.0, pandas 2.2.2 and
PyArrow 16.1.0. Preserve campaign history including 6357c9f.
The [A4b snapshot](../../20261224-a4b-stochastic-calibration/artifacts/replay.md)
and [A4c control executable](../../20261224-a4c-stochastic-joint/artifacts/replay.md)
remain under the operator's private ~/.local/share/cligen-rs directory.
A4d-X1 in that same directory retains raw inputs, failure logs, both
replicated matrices, per-case monthly records and aggregate evidence.
Its SHA256SUMS digest is
`1a6a6478c2bf055513f3ac1439e15b3a21ce3601e89536715fdc9beb35c5fee9`.
No new weather access is needed for reproduction.

The [freeze](freeze.md) at 2aeff98 precedes external outcome access.
[Inputs](inputs.json) at 372ff5f precede simulation. Matrix and
rejected identities at e461950 precede comparative scoring.
[Matrix execution](matrix.py) binds only the site, solar vector and
completed parent reader. It checks A4c's sampler SHA-256
`f4f1ff9550056dc7babe63dfb9d0327f346b66066d91435f15242aec5fc437ed`
and reproduces the 31-year New Meadows control before generating the
36 requested cases. The initial run stopped on rejected parent inputs.
Their directories are retained as initial-119, initial-122, initial-132
and initial-135. The harness subsequently recorded failures and verified
the identical messages through replay. No run was repaired or resampled.
[Legacy diagnostics](diagnose.py) are separate from the scoring inputs.

## Reproduction

Start with unused target/a4d in a clean checkout containing the history
and with the private archives available. Replaying without those
sources cannot verify the recorded data identities. The script uses
ten matrix workers and eight scoring workers. Keep any failed run for
diagnosis and use fresh targets for retry.

```bash
set -euo pipefail
umask 077
d=docs/work-packages/20261224-a4d-stochastic-evaluation/artifacts
b=docs/work-packages/20261224-a4b-stochastic-calibration/artifacts
py=/workdir/wepppy/.venv/bin/python
(cd "$HOME/.local/share/cligen-rs/A4d-X1" && sha256sum -c --quiet SHA256SUMS)
bash "$b/setup.sh" /workdir/wepppy
mkdir -p target/a4c
cp "$HOME/.local/share/cligen-rs/A4c-X1/cligen" target/a4c/cligen
bash "$d/replay.sh" "$py"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The [replay script](replay.sh) compares the calibration inputs,
two manifest hashes, original controls, wind diagnostics, individual
donor selections, second-run protected bytes, both sets of scores,
the gate and descriptive tables. [Checks](checks.json) and
[verification](verification.json) passed. Local formatting and
Clippy passed, with 256 tests passing, 10 ignored and none failing.
The local production-function coverage trigger does not apply.

## Data sources and limitations

- A4b-X1 station companions, PRISM Group at Oregon State University
  ([PRISM](https://prism.oregonstate.edu/), [terms](https://prism.oregonstate.edu/terms/))
  and [John Abatzoglou's gridMET](https://doi.org/10.1002/joc.3413).
  Accessed 24 December 2026. Use the original native labels and masks.
- NASA Langley Research Center's Prediction Of Worldwide Energy
  Resources project, supported by NASA's Earth Science Division.
  [POWER Hourly API](https://power.larc.nasa.gov/docs/services/api/temporal/hourly/)
  v2.10.6, accessed 24 December 2026,
  [reference guidance](https://power.larc.nasa.gov/docs/referencing/).
  The service reports MERRA2, SYN1DEG and POWER. Each station has
  43,824 valid local solar hours and 1,826 complete days, 1,825 pairs,
  60 complete months and five years. Sum hourly shortwave in MJ per
  square metre and hourly precipitation in mm. Daily deficits take
  the extremes of coincident hourly temperature and RH. These are
  external gridded benchmarks. The three POWER elevations in pilot order
  are 1,678, 395 and 1,462.16 m.
- NOAA NCEI [GHCN-Daily](https://doi.org/10.7289/V5D21VHZ), accessed
  24 December 2026. The daily summary service returned HTTP 503, so
  the acquisition used the same stations' [official fixed-width
  files](https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/) and
  [flag definitions](https://www.ncei.noaa.gov/pub/data/ghcn/daily/readme.txt).
  Select the frozen years only. Decode tenths of mm and °C. Exclude
  nonblank quality flags, absent measurements and −9999 before
  computing the three-field mask. The script [fetch.py](fetch.py)
  records the reproducible request routes for fresh snapshots. A
  changed response is a new study input. Do not overwrite receipts.

| Station | Window | Valid / 1,826 | Pairs | Complete months | Complete years |
|---|---|---:|---:|---:|---:|
| New Meadows | 2021–2025 | 612 | 552 | 5 | 0 |
| Mt Wilson | 2021–2025 | 429 | 423 | 12 | 0 |
| Fish Springs | 2011–2015 | 1,642 | 1,596 | 34 | 0 |

All twelve calendar months have some eligible daily measurements at
each point. Mt Wilson has only three eligible April dates. Daily
climatology uses available days by calendar month. No incomplete
period totals or gap-spanning lags enter the scores. The 2011–2020
PRISM and gridMET comparisons each retain all 3,653 dates per site.

## Reading the evidence

[Scores](scores.jsonl) has one record per requested case including
explicit parent failures. The field order in [decision.json](decision.json)
applies to daily weather vectors. The station vector uses its first five
entries and only the four direct targets enter the gate. The point
arrays use precipitation, Tmin, Tmax. RH arrays use minimum then maximum.
Amounts, duration, peak fraction and intensity summaries use the wet
median, 95th, 99th and maximum. Adjacent pairs are grouped by current
month. Wet depth associations use wet days only. Monthly errors use equal
calendar-month weights and common defined support. Undefined statistics
are null. The [assessment](score.py) keeps scalar-derived deficits and
the endpoint RH proxy distinct from supplied pairs. [Decision logic](decide.py)
evaluates medians of paired changes. [Verification](verify.py) uses
the second build and an independent station calculation.
