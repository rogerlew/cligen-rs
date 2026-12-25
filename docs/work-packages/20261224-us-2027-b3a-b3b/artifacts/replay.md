# B3.1 reproduction and B4 handoff

Run from the repository root at the package revision. Use Linux x86-64
with CPython 3.12.3, NumPy 1.26.0, pandas 2.2.2 and PyArrow 16.1.0.
Keep assertions enabled. The shell script pins the BLAS thread count
and private file permissions. It requires Bash, cmp and mktemp.

## Public checks

```bash
d=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
export PYTHON=/workdir/wepppy/.venv/bin/python
bash "$d/replay.sh" public
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Set PYTHON to the equivalent interpreter on another host. The public
check requires no private data. It reruns the calendar and eight tests,
reconciles both grade counts by exact key against B1/B2, checks withheld
roles and validates public development receipts. Expect public checks passed.

## Full numerical replay

Use the read-only B12-1 snapshot under `$HOME/.local/share/cligen-rs`.
Run `bash "$d/replay.sh" full`. The script creates a new private sibling
directory for each run and prints its path. Allow about 110 MB of disk
space per replay and several GB of RAM. It compares the fit receipt
before applying the frozen decision and verifies application digests
and tables. Expect full replay matched. A failure leaves its scratch
directory for inspection. Retry with a fresh scratch directory. Only
the disposable replay copy may be removed after comparison.

Do **not** run the B1/B2 reconstruction or a whole-tree checksum.
B12-1 includes protected point files. The [reader](inputs.py) verifies
the normalized manifest against the [published digest](../../20261224-us-2027-b1-b2/artifacts/replay.md).
It checks pinned selectors, rejects path redirection and verifies the
exact bytes consumed against that manifest or B1 station digests.
Only the fit stage requests point files. [Fit receipts](fit_receipt.json)
bind the 1,490 input paths and matched evidence by digest. The
[application receipt](coverage.json) binds all 10,920 catalog inputs
and private result files. The access audit checks actual recorded reads
against the complete allowed set. A missing file, different snapshot or
receipt mismatch is a failed replay. Do not fetch replacements.

## Reading the tables

Retain `$HOME/.local/share/cligen-rs/B3-1/fit` and
`$HOME/.local/share/cligen-rs/B3-1/catalog` as the canonical private
outputs. Join by exact par filename. Check SHA-256 against the receipts
before consumption. The [contract](../../../specifications/SPEC-US-2027-B3.md)
defines units, thresholds and scores. No interface here is a release.

* fit/matched.parquet carries paired point and predictor summaries.
  Keep these comparisons private. In scores.csv, empty stratification
  columns identify the overall estimates. Bias is prediction minus
  observation, MAE and p95 pool absolute errors and block_mae weights
  block means equally. The trial is selected for P only. The selected
  value for all other endpoints is first. See [training](training.csv)
  for each excluded block and the full-fit candidate shift.
* catalog/metadata.parquet retains the original digest, exact header
  records and blank interpolation record 83 without line terminators.
  The file digest resolves the original bytes including the unread tail.
  catalog/history.parquet retains all 79 numeric rows as printed numbers
  with slot_1 through slot_12. Resolve wind directions in original record
  order using [SPEC-PAR](../../../specifications/SPEC-PAR.md).
* catalog/details.parquet contains first and final together. Filter
  record > 0 and threshold other than mm1 for the 398,160 primary slots.
  Record 0 denotes auxiliary wet frequency and wet contribution per day.
  mm1 is sensitivity only. For E resolve to history in file units, or
  historical in comparison units. For U leave the selected value null
  while preserving original data. Grades apply separately to each pass.
* Columns named after a grid hold its original statistic. Suffixes
  _adjusted and _dz give the adjusted statistic and reported minus grid
  height in metres. For rain, _wet, _prior_wet and _prior_dry are event
  denominators. A version's mass columns are source masses. Its weight
  columns are effective weights for the statistic or underlying conditional
  moments. Reconstruct SD and skew from moments, never average skew values.
  Join to the [B1/B2 source tables](../../20261224-us-2027-b1-b2/artifacts/sources.md)
  for cell identity, masks, provenance, elevation and reasons for missing grids.
* years and bits describe complete instances of that month. days counts
  retained labels. spread is the adjusted range. Version suffixes _split,
  _terrain and _error are signed late minus early, adjusted minus unadjusted
  and matched prediction minus point observation. A missing error means
  no eligible comparison. A zero terrain term outside temperature records
  the absence of a modeled adjustment. _score is the largest scaled
  discrepancy. A separate elevation flag can still assign D.
* [Public flags](flags.csv) encode January through December as 12 letters
  per field and pass. other_records applies to the remaining 804 slots.
  Their reason is historical storm, time-to-peak or directional wind
  support unavailable for revision, or the station's U reason. The
  [station table](stations.csv) lists the weakest of the 12 candidate
  fields in A through U order and separately lists all D fields. The
  header disposition covers scalar and interpolation metadata.

B4 should display both revisions, retain missing diagnostics and allow
filtering by individual poor fields. Do not expose private comparison
records, score sealed observations or silently substitute history for U.
