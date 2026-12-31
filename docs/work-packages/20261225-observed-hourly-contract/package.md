# H1 · Observed daily and hourly Parquet contract

Status: `EXECUTED-COMPLETE` · Date: 2026-12-25 · Evidence mode: Ran

[Campaign plan](../../exec-plans/20261225-observed-hourly.md) ·
[Roadmap](../../ROADMAP.md#observed-daily-and-hourly-parquet) ·
[A3 baseline](../20261223-a3-observed-parquet/package.md)

## Objective

Make a deterministic, source-independent climate project expressible with
one prepared daily file and one prepared hourly file. A fresh executor
will specify and independently exercise the interchange contract before
implementing the loader. The first hourly role is air temperature.

## Scope

Produce the proposed contract, machine-readable schemas, documented
bindings, positive and negative fixtures, independent expected results
and review evidence. Use synthetic, redistributable data. No acquisition,
production Rust, changes to active A3 behavior, changes to adjacent
repositories, station research, phase calibration or deployment in H1.

## Authority

The proposed `observed_hourly_parquet_v1` extends observed mode under
[ADR-0001](../../decisions/0001-source-code-authority-port.md). Preserve
the [one-file A3 specification](../../specifications/SPEC-OBSERVED-PARQUET.md)
and [climate v2](../../specifications/SPEC-CLI-PARQUET.md).
Register `docs/specifications/SPEC-OBSERVED-HOURLY-PARQUET.md` as proposed.
Distinguish proposed mappings and v3 layout from shipped support.

## Plan

1. Trace one existing A3 example through the runspec, loader, generator,
   publication and independent readback. Record the baseline behavior.
2. Freeze the two-input identity, effective mapping, time axis, daily
   authority, masks, failure behavior, precision, provenance, reconstruction
   and standalone output. Identify every affected schema and reader.
3. Build reproducible fixtures and an offline verifier. Include both a
   generic producer and renamed, wepppy-style columns. Record independent
   expected values for the reconstruction and text compatibility rules.
4. Review both producer and consumer boundaries. Record evidence and
   disposition. Carry the validated contract into H2 on this branch.

## Data calendar and missingness preflight

Use half-open local standard years. For the synthetic 2019 and 2020
examples expect 365 and 366 dates, 8,760 and 8,784 hourly bins respectively.
Test an explicit UTC offset, midnight rollover, leap day, both window
ends and row-group splits. An aligned masked 2020 example with one false
daily flag and otherwise complete source support must preserve 366 forcing
days and 8,784 hours, with 365 eligible days and 8,760 eligible hours.
Keep source coverage distinct from the daily flag. Specify complete-month
and year rules. Reject missing required values, mismatched windows,
duplicate or out-of-order hours and implicit daylight-saving adjustments.
Record a preflight receipt before any scientific replay.

## Execution & dispatch

Use the same cligen-rs worktree and `feat/observed-hourly-parquet` for
the executor, independent review, fixes and successors. Base `origin/main`
at `bc719ff`. If explicitly authorized later, the sole push destination is
`origin/feat/observed-hourly-parquet`. Local commits only for this handoff.

## Gates

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`, the A3 integration tests, fixture and schema checks, link
checks and `git diff --check`. Repeat the fixture builder in clean scratch
and compare digests. See [AGENTS.md](../../../AGENTS.md) for production gates
in successor packages.

## Independent agent review and disposition

This scaffold records planning only. H1 requires independent review of
the proposed interface and numerical fixtures before closure. Inspect
generic mappings, missingness, hour ownership, deterministic replay,
backwards compatibility and producer/consumer friction. Record reviewer,
revision, findings, dispositions and rechecks of blocking fixes. No grades
or production calculations change in the scaffold.

## Exit criteria

Close as `EXECUTED-COMPLETE` only with the registered proposal, repeatable
fixtures, verified preflight and negative cases, resolved review and
recorded gates. If a material decision prevents closure, record an
`EXECUTED-HOLD-<reason>` with evidence and the narrow next action. Update
the catalog, roadmap and living plan. H1 completion confers no production
or scientific adoption claim.

## Artifacts

Create `artifacts/` with the first fixture or receipt. Include the replay
recipe, fixture sources, hashes, expected normalized rows, review record
and a concise account of ran versus static evidence. Outputs had not
been generated at scaffolding.

## Execution and review disposition

See [freeze, baseline trace and replay](artifacts/README.md) and
[the registered proposal](../../specifications/SPEC-OBSERVED-HOURLY-PARQUET.md).
Two clean builds matched byte-for-byte. Both readers recovered every
sample, DuckDB exposing variable LIST. Consumers must enforce 24.
Formatting, Clippy, cargo test, focused A3, schema checks, local link
targets and diff checks passed. No production change.

Independent reviewer boundary on ea23e05 plus staged H1 identified
short rejection prefixes failing solely on length, positional daily
verification and unchecked duplicate keys. Restricted prefixes to two
days, selected by binding and added rejecting YAML checks. Reviewer
rechecked staged tree b362b814, reproduced all bytes and cleared.
Forest 0c8a0ec0 slot ownership and producer boundary clean. Independent
projected gradient on all 17,544 hours agreed within 6.76e−14 °C.
