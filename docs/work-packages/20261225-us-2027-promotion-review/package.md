# Review 2027.b6.7 for promotion

Status EXECUTED-COMPLETE · 25 December 2026

Review B3.8 using 1996–2025 at 6149227. Separate scientific selection
for provisional opt-in use, public distribution and production defaults.
Check scientific evidence, support, release integrity and user-facing
claims. No changes to data, deployed content or release state. Use
committed reports and staged outputs only. Preserve the reserved partitions.

## Predeclared engineering check

For every packaged 2027.b6.7 station, run a 30-year faithful sequence
from year 1 with no interpolation, burn 0 and faithful quality checks.
Compare annual precipitation and days above zero in the printed output
with the stationary expectations in its quality report, weighted by the
actual month lengths of years 1–30. Report equal-station means, absolute
departures and exhausted retries. This is a one-sequence diagnostic,
without a selection threshold, uncertainty or observational claim.

## Disposition

[Promotion review and release conditions](artifacts/findings.md).
Three independent reviewers support retaining .7 as the preferred provisional
opt-in candidate for contemporary normals. Public distribution still needs
documentation, approval scope and hosting work. No default change or
independent accuracy claim. This review grants no approval and performs
no publication. Hosted publication remains on the roadmap.

## Independent review record

All three agents reviewed 6149227912a304e63845c8b607001519004f85f4.

- promotion_climate reconstructed the regional values, checked storm
  inputs and identified sample and calendar limitations. The reviewer
  also checked the new diagnostic, independently matching the two target
  means from every parameter file and verifying six generated sequences,
  including dates, precipitation, wet days, digests and warning counts.
  The reviewer recommended pinning the input set inside the script.
  Added and verified the manifest, key and digest checks. Both author
  and reviewer verified the same staged inputs separately.
- promotion_model checked 224,448 non-precipitation estimates against
  monthly summaries, reproduced station and monthly grade counts and
  reviewed the dew-point study. No numerical blocker identified.
- promotion_release verified all eight staged and preview archives
  against receipts, checked the 5,349 candidate archive members, database
  integrity and 2,673 document lineages, and reproduced all eight New
  Meadows project pins, 30-year CLI hashes and links. Outdated instructions,
  distribution scope and unverified hosting remain open publication items.

The [findings](artifacts/findings.md) give the disposition for each
issue. Publication fixes are deferred to the existing hosted publication
stage. Station grades, methods, archived files and defaults are unchanged.

## Reproduction and gates

Use the [staged inputs and pinned executable](../20261225-us-2027-dew-point/artifacts/replay.md)
and run from the repository root with Python 3.12. The program runs each
printed file in an isolated temporary directory, checks station and output
hashes and retains only aggregates. Use an ordinary Python interpreter with
assertions enabled.

```bash
a=docs/work-packages/20261225-us-2027-promotion-review/artifacts
stage=$HOME/.local/share/cligen-rs/B310-1/dew-selection/stage
python3 "$a/transfer.py" "$stage" | cmp - "$a/transfer.json"
```

Ran the diagnostic, checked the staged manifest, and verified the recorded
results. The reference campaign uses the release-pinned Rust executable.
No new Fortran run or observed input was used. Checked current main,
the Pages workflow run, ready variable and matching runner by read-only
GitHub queries. Ran Ruff on the audit script, `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings` and `cargo test` (256 passed,
ten ignored). No production functions changed.
