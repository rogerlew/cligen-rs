# A4a-STOCH — Continuous stochastic climate Parquet v2

**EXECUTED-COMPLETE · 2026-12-24 · Ran and static review**

[Roadmap](../../ROADMAP.md#active-queue) · [Living plan](../../exec-plans/20261224-stochastic-parquet.md) · [Contract](../../specifications/SPEC-STOCHASTIC-PARQUET.md) · [Baseline and verification](artifacts/verification.md)

## Objective

Let a continuous run produce a standalone 23-column climate v2 file with
derived RH extrema alongside its legacy climate. Preserve every daily
weather value, precipitation event, storm descriptor and random stream.
Provide a control for the later precipitation-conditioned model. The
existing [station A4a](../20260712-a4a-modern-station-schema/package.md)
remains closed under its original name.

## Scope and authority

Follow [ADR-0001](../../decisions/0001-source-code-authority-port.md)
for the existing generator and [ADR-0002](../../decisions/0002-quality-metrics-authority.md)
for later scientific evaluation. The [A3 package](../20261223-a3-observed-parquet/package.md)
owns mapped input and the v2 field layout. Reuse its humidity arithmetic
and publication policy. Keep mapped observation semantics separate.

Preparation froze the control runs and selection matrix. Execution added
the two profiles, schema versions, typed APIs, staging and readback.
Calibration, resampling, downstream readers, release and deployment stay
outside this package. The default generator, legacy station files and
vendored reference are unchanged.

## Data calendar and missingness preflight

No calendarized observations. Use complete synthetic Gregorian year
indices. The seven controls pin 11,322, 1,461, 365 or 366 dates per run,
including indices 4, 100 and 400. Each new file must have zero observed
days, all rows usable as forcing, and no eligible observed months or years.

## Implementation sequence

1. From current `origin/main` in `rogerlew/cligen-rs`, use topic
   `feat/stochastic-parquet-v2`. Reproduce the controls and freeze
   acceptance and rejection tests before changing code.
2. Finalize the draft, public types, registered schemas, runspec/profile
   matrix, provenance and quality envelopes and capability declaration.
   Pin positive and negative fixtures for both RNG schemes.
3. Share the continuous typed output, A3 humidity kernel and v2 staging.
   Add continuous readback and validation without constructing a mapped
   observation or changing an existing API's return type.
4. Execute the [verification matrix](artifacts/verification.md). Record
   commands, hashes, warnings, counts and discrepancies. Update the
   plan, registry, catalog and roadmap. Push only the topic and require
   resolved review and the current GitHub `cligen-required` check.

## Exit criteria

Require all controls and negative tests, independent PyArrow and Rust
readback, publication rollback, existing goldens and repository gates.
Any change to daily weather, process counters or the behavior of old
profiles blocks acceptance. A pass establishes interoperability in
cligen-rs. Humidity realism and multivariate skill require A4b–d-STOCH.

## Disposition

**Pass for continuous v2 interoperability.** The [candidate receipts](artifacts/candidate.jsonl)
and [verification record](artifacts/verification.md#execution) cover
47,480 synthetic days. Both profiles preserved every control field and
process counter. Original-stream New Meadows still exceeds saturation at
Tmin on 86.4% of the 31-year control. All rows are eligible for forcing
and none contribute observational evidence.

The development probe advances to v3 to preserve the exact 6.0.1
capability fixture. The release workflow remains pinned to that release.
A future release requires its own matching metadata and qualification.

[A4b-STOCH](../../exec-plans/20261224-stochastic-parquet.md#a4b-daily-calibration-sources)
starts with PRISM Daily source and calendar qualification and retains
gridMET as the comparator. This package makes no humidity skill claim.
