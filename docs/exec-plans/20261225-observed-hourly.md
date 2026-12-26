# Observed daily and hourly weather for WEPP Forest

## Purpose / Big Picture

An observed climate project should be reproducible offline. Give cligen-rs
one prepared daily Parquet file and one prepared hourly Parquet file with
explicit column bindings. Use the daily file for local weather amounts and
bounds. Use hourly temperatures to locate and shape warming and cooling.
Deliver one self-contained climate file to a future WEPP Forest reader.
A project must still replay when the original data service changes or disappears.

## Progress

- [x] 2026-12-25 19:07 PST · Established the single campaign branch
  `feat/observed-hourly-parquet` from `origin/main` at `bc719ff`.
- [x] 2026-12-25 19:09 PST · Linked the [opening package](../work-packages/20261225-observed-hourly-contract/package.md)
  and [roadmap](../ROADMAP.md#observed-daily-and-hourly-parquet).
- [x] 2026-12-25 19:10 PST · Verified the unchanged Rust baseline at
  `bc719ff` with the commands below. Formatting and Clippy passed,
  256 tests passed, 10 were ignored and all 11 focused A3 tests passed.
  Checked 24 new local documentation links. These checks cover setup only.
- [x] 2026-12-25 19:16 PST · [H1](../work-packages/20261225-observed-hourly-contract/package.md) · Freeze the contract, synthetic examples and independent checks.
- [x] 2026-12-25 19:23 PST · [H2](../work-packages/20261225-observed-hourly-input/package.md) · Validate and align mapped daily and hourly inputs offline.
- [x] 2026-12-25 19:27 PST · [H3](../work-packages/20261225-observed-hourly-temperature/package.md) · Reconstruct and verify bounded hourly air temperature.
- [x] 2026-12-25 19:31 PST · [H4](../work-packages/20261225-observed-hourly-delivery/package.md) · Write, read and replay the standalone product and prepare the consumer handoff.
- [ ] Evaluate later H5 and H6 questions separately after the temperature handoff.

## Surprises & Discoveries

The existing [A3 contract](../specifications/SPEC-OBSERVED-PARQUET.md)
intentionally permits only one daily input. An extra path under that profile
would break its validation guarantee. Daily climate Parquet v2 carries a
humidity pair and storm parameters. It has no explicit hourly air series.
Storm duration and time to peak do not locate precipitation on the local clock.

## Decision Log

- Use one worktree and one topic for H1 through the end of this campaign,
  including refinements and reviews. New packages keep their own evidence.
- Use the opt-in `observed_hourly_parquet_v1` generation profile in observed
  mode. Keep the existing daily `observed.parquet`, `columns`, humidity,
  calendar and location bindings. Add an explicit `observed.hourly` block
  for the second path, source, clock, mapping and temperature method.
  H1 froze these names and UTC interval starts.
- Acquisition, site selection, products, joins within a file, gap preparation
  and unit truth belong upstream. cligen-rs validates the two declared axes,
  reconstructs temperatures and publishes the result. No reader fetches,
  discovers or silently substitutes forcing. A source label is provenance.
- Publish a standalone `.cli.parquet` v3 with a daily row and 24 ordered
  hourly air temperatures. Preserve the independent v2 contract. The text
  companion remains a daily control, incapable of replaying hourly air.
- Start with the existing A3 daily humidity conversions and CLIGEN storm
  sequence. Hourly air will drive the existing humidity method in a later
  consumer. Do not rewrite daily dew point, generate an hourly rain clock,
  modify K10 burns, recalibrate phase or change ET in this increment.
- The baseline is opt-in. Record revisions with rationale and evidence.
  Experimental reconstruction is opt-in and carries its own method revision.

## Outcomes & Retrospective

The explicit profile now delivers one standalone climate file. Daily
values and RNG states matched A3 under both conditioning policies.
The two-year example is 36,288 bytes versus 30,580 for v2, a 5,708-byte
increase on these repeating synthetic curves. That ratio does not predict
compression on real stations. Replaying twice gave identical bytes.
Input changes preserved in identity included re-encoding either file
and selecting a second identical column. Clock errors failed before
publication. PyArrow retained fixed size, DuckDB recovered all values
as variable lists. Validate 24 slots in any portable implementation.

The handoff establishes transport and numerical correctness. Continuous
joins through masked dates, fronts and dry periods still require scientific
evaluation at real sites. Operator review precedes any Forest integration,
adoption or precipitation study. No external resources were reserved.

## Context and Orientation

Read [AGENTS.md](../../AGENTS.md), [ADR-0001](../decisions/0001-source-code-authority-port.md),
[ADR-0002](../decisions/0002-quality-metrics-authority.md) and the
[coding standard](../standards/rust-scientific-coding-standard.md).
Start with [the data flow](../observed-weather-flow.md) and
[A3 examples](../work-packages/20261223-a3-observed-parquet/package.md).
The runspec is the YAML file selecting station parameters, simulation
window, generation profile, mappings and outputs. The input identity
includes both bytes and interpretation.

Under `crates/cligen/src/` inspect `profile.rs`, `runspec/climate.rs`,
`observed_parquet/reader.rs`, `observed_parquet/humidity.rs`,
`parquet_output/v2.rs` and `runspec/publication.rs`. Begin regression
coverage with `crates/cligen/tests/observed_parquet.rs`. Keep the vendored
Fortran read-only. This extension does not change faithful numerics.

## Plan of Work

### H1 · Specify and demonstrate the boundary

Follow the opening package. Register a proposed specification, example
runspec, schemas and small synthetic inputs. Provide an offline verifier
that independently checks the calendar, masks, unit conversions, expected
arrays and rejection cases before production code. Document every new
interface in the specification registry. A future reader author should
be able to implement the field and clock interpretation from those files.

### H2 · Bind both files

Create the implementation package from the template in this same worktree.
Extend only the opt-in runspec path. Validate the entire pair before
random draws or output publication. Test different physical column names,
row groups, leap days, source masks, collisions and malformed inputs.
Verify the typed normalized series against H1, including the first and last
hours. Preserve existing single-file rejection behavior.

### H3 · Reconstruct air

Use daily limits L and U. For a nonconstant supplied hourly profile x,
form b = L + (U − L)(x − min x)/(max x − min x). Anchor L and U at
the first occurrences of the donor extrema. For the smoothed variant,
minimize the sum of squared departures from b plus the sum of squared
successive temperature changes, with all temperatures bounded and anchors
fixed. Include consecutive midnight joins. Use the full continuous forcing
axis, including dry and masked days. This extends the earlier wet-day
experiment and requires a distinct test. A constant target gives 24 copies
of L. Reject a flat donor for a positive target span in the first profile.
Do not invent a diurnal cycle. Verify against an independent solution,
including ties, fronts, fixed boundary values and an isolated day.
Check runtime and memory on a representative multiyear synthetic record.

### H4 · Publish and replay

Exercise `cligen run inp.yaml` on the staged pair, then copy only the
climate Parquet to an empty directory and decode it with an independent
reader. Recover the complete daily payload, correct clock and all 24 hours
without YAML or weather sidecars. Compare unchanged daily fields, storm
sequence, RNG consumption, quality diagnostics and text body with matched
A3 controls. Enumerate intended format and provenance differences. Replay
twice and compare bytes on the pinned build. Test failed writes, incompatible
readers and corrupted artifacts. Leave a redistributable consumer fixture,
digests, expected values, limitations and integration instructions.

### H5 and H6 · Separate research decisions

H5 tests hourly precipitation timing against observed event clocks and
the CLIGEN control. Require common daily water totals, wet-hour support,
storm duration, peak concentration, phase coincidence and a disposition
for a wet target with no donor precipitation. Include a higher-resolution
alternative if suitable evidence is available. H6 considers humidity,
radiation and wind separately with explicit conservation and consistency
rules. Neither is an automatic extension of H4 or a default behavior change.

## Concrete Steps

From the root of the existing campaign worktree run

```sh
git status --short --branch
git branch --show-current
git merge-base --is-ancestor bc719ff HEAD
cargo test -p cligen --test observed_parquet
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
git diff --check
```

Expect the campaign branch and passing controls. Record exact new fixture
and replay commands as each package develops. For any production function
change also run the coverage and CRAP commands in AGENTS.md. Keep one
living plan. Timestamp progress, record decisions and append revision notes.

Reproduce the [H4 commands and checks](../work-packages/20261225-observed-hourly-delivery/package.md#offline-reproduction-and-consumer-handoff)
from this root. The [receipt](../work-packages/20261225-observed-hourly-delivery/artifacts/replay.txt)
pins both daily and paired control sizes and hashes. Checkpoints are
H1 f2e7a62, H2 da07f91 and H3 d37f880. The H4 reviewed implementation
tree is db76f35. See the H4 package for supplemental verification.

## Validation and Acceptance

Require independent review of the full interface and any numerical,
stochastic, grading or large change under AGENTS.md. Resolve blockers and
obtain reviewer verification. Repeat validation after fixes. A reader
round trip proves transport only. Promotion needs separate scientific
evidence. No observed series is eligible solely because its axis is full.

## Idempotence and Recovery

Use fresh scratch output paths for each replay. Record hashes before
retrying. On partial publication inspect final and staged identities,
preserve prior successful files and retry to a new destination. Remove
only scratch owned by this execution. Resume from the recorded branch tip
and last verified milestone. Never reset another checkout or fork a phase
into another worktree.

## Artifacts and Notes

Keep receipts, small fixtures, review dispositions and replay instructions
in each package's `artifacts/`. Store no private paths or service credentials.
For scientific context see WEPP Forest revision `0c8a0ec0`,
`docs/work-packages/20261225_climate_v2/timing/README.md` and `study.py`.
They are research references only. Offline tests must be self-contained.

## Interfaces and Dependencies

Use the existing Rust Arrow, Parquet, YAML and SHA-256 dependencies where
possible. Coordinate [runspec](../specifications/SPEC-RUNSPEC.md),
[profiles](../specifications/SPEC-GENERATION-PROFILES.md),
[output](../specifications/SPEC-CLI-PARQUET.md),
[provenance](../specifications/SPEC-PROVENANCE.md) and
[quality](../specifications/SPEC-QUALITY-REPORT.md). Upstream preparation
and downstream consumption are separate integrations. Do not edit either
repository as part of this campaign.

Revision 1 · 25 December 2026 · Created the campaign plan and H1 handoff.

Revision 2 · 2026-12-25 19:16 PST · Freeze UTC starts, fixed-size Arrow list and independent tridiagonal reference. DuckDB requires explicit length validation.

Revision 3 · 2026-12-25 19:23 PST · H2 resolves the pair in unit tests. Keep publication unavailable until H4.

Revision 4 · 2026-12-25 19:27 PST · Coordinate minimization matched the independent H1 solver. See H3 for timing and memory.

Revision 5 · 2026-12-25 19:31 PST · Deliver the opt-in development profile and portable reader example. Stop at operator review with H5 and H6 queued.
