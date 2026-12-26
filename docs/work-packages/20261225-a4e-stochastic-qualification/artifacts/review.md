# A4e-X1 verification and independent review

This is a large scientific research change. Review covers the base
81544d3 through the commits below, including private evidence under
~/.local/share/cligen-rs/A4e-X1. The three reviewers used the same
data restrictions as the study. No production functions or grades changed.

## Design

All three Codex reviewers examined a85f515 before simulations.
Numerics and consumer found no blocker. Science required an explicit
pre-outcome amendment before the KMWS comparison. The reviewer checked
its eligibility and exposure and cleared e16e629. Science contributed
the metadata and hourly scripts. The study author reviewed and ran them,
pinned the April 2008 inventory discrepancy and retained the masked
result. Independent checks on those data used separate calculations.

## Findings and fixes

- **science** checked leakage, calendar support and scoring through
  5d81fff. Re-extraction of the four PRISM cells, joint masks, adjacent
  dates, strict hourly bins and inventory difference agreed. Recomputed
  station targets from station JSON and compared scores on five paired
  contrasts, each with 32 completed cases and 708,562 rows. Maximum
  absolute differences were below 5e−14 for station scores and 8e−14
  for POWER means, lag and depth scores. No evidence of prohibited reads.
  Retained scripts and logs in review-science.
- **numerics** checked through 5d81fff. Independent integer RANDN and
  f32 wind replay identified the same four historic and four regenerated
  failures and the separate Tahoe failure. Checked ten protected columns,
  parent digests, PCG64 advance, donor linkage and serialized values.
  Alternative pressure and RH calculations differed by at most 2.73e−12
  Pa and 8.53e−14 percentage points. Transformation and source mean
  differences were below 1.8e−14 and 2.3e−13 respectively. No unresolved
  numerical finding. Scripts in review-numeric.
- **consumer** checked the Forest path through f3c47a9. The control
  receipts had abbreviated profile names. Also, applying unequal areas
  before normalization displaced the first of two equal maxima twice.
  dc81543 uses exact profile names and normalizes weights first. Rebuilt
  the affected deliveries and both executions. The reviewer verified all
  twelve receipts, the two handoff controls, H.wat and H.pass outputs,
  1,209,744 element-days and 2,160 hill-year peaks per execution. Corrected
  first peak days on hill 417 were 124 (136 dew S, WY1983) and 127
  (137 center HS, WY2005). Both blockers cleared.
- At 2b6c7e7 science and numerics caught an overstatement of centering
  benefits. The Fish Springs Tmax median increased. Both verified
  4091dde and the underlying results. The report also distinguishes
  pooled rows from independent events. Consumer found no remaining
  blocker and requested clearer calendar support and precision labels.
  707da7d separates 46 calendar years from 45 complete water years and
  full-precision from printed saturation counts. Science rechecked the
  KMWS RHmin value (8.03 percentage points) and all six deliveries
  against the revised records. All blocking findings are closed.

The operator changed the decision model after simulation at 81c9236.
The quality records in 5915b80 and 707da7d retain the evidence and
separate the original historical criteria. There was no refit, seed
change or change to the historical A4d disposition for that decision.

## Ran on forest

[Replay commands and environment](replay.md) · [Source digests](source.sha256) ·
[Results](results.md) · [Paired run checksums](checks.json)

- Replayed A4b synthetic calendar and kernel vectors, A4d inputs and
  both A4d matrices. Exercised wind and invalid input fixtures, typed
  readback and moisture and solar rejection tests. The independent
  first and second output trees matched on the 21 summary digests,
  all six [delivery records](delivery.json) and all deck inputs.
  Each tree includes 24 two-hill Forest jobs. A fresh stock executable
  run of 136 center HD reproduced H.wat and H.pass byte for byte.
- Ran the full replay.sh A4e-verify-01 in fresh private storage. It
  exited successfully with both sets of six hashes verified, including
  the quality records. Checked the fast verifier against a deliberately
  incorrect digest and confirmed rejection. Executed the example from
  replay.md verbatim with both file comparisons passing.
- In an isolated Cargo target ran cargo fmt --check, cargo clippy
  --all-targets -- -D warnings and cargo test twice. Final test totals
  were 256 passed, 0 failed, 10 ignored. No production changes in
  crates/ to trigger coverage or CRAP. Ruff check and format --check
  on the Python scripts, rustfmt --edition 2021 --check on reader.rs,
  bash -n on each shell script and git diff --check passed.
- Early harness failures included omitted exported files and a missing
  historical fixture sample. Retried with a tracked-file export and
  sealed A4b sample. Retained the initial exports, inventory mismatch,
  text footer parsing failures and superseded outputs privately. Read
  provenance from Parquet file metadata, wait for balance scores before
  additional diagnostics and select the twelve named month entries for
  the precipitation expectation. These resolved the initial metadata,
  missing-score and mixed-key errors before disclosure. Only
  the final first and second trees supply results. The earlier tied
  peaks and abbreviated labels remain under prior for audit.

Helper executable SHA-256 in A4e-X1 follows. Fresh isolated builds may
encode other absolute paths. Check vectors and delivered content.

```text
9ee83fac14c0f4e92b268f97841e206558e78d75a584a2d7ea17b668cc8bca91  legacy/target/study/kernel
75ce2c48963976add2aee65e48321d170d8d85ade34a850b0243e44a7962c322  reader
6d9a81839ff797fc641ccbfdbb4e25973244868106c6d21d868a1082ecb2e50c  probe/probe
```
