# How much storm timing does WEPP-Forest need?

**Deferred by request on 2026-12-31 after DC0-S.** The unchecked
packages below are retained for reference. No further study or
decoder implementation is scheduled.

## Purpose / Big Picture

Find the smallest daily record that lets a user replay historical
GHCN and SNOTEL weather over an arbitrary span in wepp-forest-rs.
Start by measuring what is lost when a storm has to fit a day. Compare
against handing Forest the original sequence. The outcome can be a
simple timed daily record, a variable-size codec, or a recommendation
to keep compressed hourly data. The Rust decoder should serve any
of these outcomes.

## Progress

- [x] 2026-12-31 00:40 UTC. Inspected both B5 calendars and the Forest interface. Recorded the [design](../work-packages/20261231-daily-codec-design/package.md) and [proposed contract](../specifications/SPEC-DAILY-CODEC.md).
- [x] 2026-12-31 00:53 UTC. [DC0-S](../work-packages/20261231-daily-codec-synthetic/package.md) ran the first synthetic precipitation screen on distributed Forest.
- [ ] DC0 — Expand the sensitivity study, preregister station evaluation and establish eligible records.
- [ ] DC1 — Census storm structure and quantify the limits of one start.
- [ ] DC2 — Build the reference decoder and benchmark controls.
- [ ] DC3 — Compare storm representations at equal storage cost.
- [ ] DC4 — Measure the cost of reducing the other weather fields.
- [ ] DC5 — Separate hourly aggregation from subhourly estimation.
- [ ] DC6 — Test paired hillslope and watershed responses in Forest.
- [ ] DC7 — Freeze the candidate decoder, format and performance envelope.
- [ ] DC8 — Run independent confirmation and publish the decision.

## Surprises & Discoveries

The [inventory](../work-packages/20261231-daily-codec-design/artifacts/inventory.json)
contains 13,560,476 station-days including 2,122 shorter than 24 hours.
A full span says nothing about how many hours a gauge actually reported.
B5 covers the station parameter window. The earlier acquisition covers
additional years. Results on B5 alone cannot support a 1980–2025 claim.

A calendar-day cut can change both storm timing and the number of
sources subject to winter trace screening. Changing the forcing path
can therefore change modeled water input even with identical gross
depth. Require a forcing equivalence test before interpreting runoff.

## Decision Log

- Prefer quantizing hourly values while retaining the observed clock.
  The pilot's eight-bit rain weights are a starting point if work resumes.
  Defer the storm-shape comparisons and the rest of DC0–DC8. No bit
  depth or production format has been selected.
- Prioritize synchronization of large liquid events, then mixed phase
  and rain on snow. Score persistent cold snowfall separately. Cold
  geography alone does not identify snowfall. Keep unweighted errors
  visible. Give peak magnitude and runoff consequences priority over a
  cosmetically better peak timestamp.
- Separate historical encoding from stochastic generation. Do not
  reopen the [A8](../work-packages/20261230-station-alpha-a8/package.md)
  selection or derive individual peaks from station correction factors.
- The hypotheses, candidate budgets and margins below are proposals.
  DC0 freezes or revises them with a written justification **before**
  candidate fitting. Report negative results and insufficient support.

## Outcomes & Retrospective

The initial warm-rain screen compared 240 year runs. Eight-bit weights
used 20.95× less space than dense hourly rain and 1.17× less after
compressing both sides with Zstandard. The maximum aggregate response
error over the decks and endpoints was 0.196%. The road had only six
positive hourly-reference blocks. This leaves whole-file compression,
other weather, wet climates and real station performance open. At DC8 record
which fields earned their storage, how often fallback ran and where
the validated use ends.

## Context and Orientation

The [specification](../specifications/SPEC-DAILY-CODEC.md) defines the
clocks, data authority, masks, overlap fixture, decoder and Forest seam.
The [study record](../work-packages/20261231-daily-codec-design/package.md#research-basis)
links prior work to the comparisons. A hyetograph is the precipitation
rate through time. Here timing means **when water arrives**. Rain versus
snow is the precipitation phase. An event's elapsed span includes dry
gaps. Active duration counts wet intervals only.

Distinguish three questions throughout.

| Question | Input to encoder | Reference | Claim allowed |
|---|---|---|---|
| Did the codec preserve the available series? | B5 gap-filled hourly record | Same uncompressed record | Fidelity to an assembled series |
| What happened within an hour? | Hourly sums formed from a finer gauge | Withheld native readings | Resolution loss and estimation error at those gauges |
| Did the change matter downstream? | Paired forcings with identical initial conditions | Same Forest build with reference forcing | Sensitivity of modeled response |

Do not use imputed values as independent observations or modeled runoff
as observed discharge. Keep existing imputation and I-series validation
panels labeled as previously used.

## Plan of Work

### DC0 — Protocol, splits and clocks

First extend the [synthetic study](../work-packages/20261231-daily-codec-synthetic/protocol.md).
Pin `feature/distributed-hillslope-hydrology` at the tested revision.
Set `distributed_hydrology = true` and hourly balance explicitly.
Check upwind and D6 markers. Use a new sequence design before looking
at its responses. Vary wet-hour density, long frontal rain, burst
strength, dry gaps, antecedent wetness and surface conductivity.
Include frequent storms near infiltration thresholds, overlapping
sources, mixed phase and rain on snow. Pair a timing shift with an
unchanged shape and separately perturb amplitude at fixed times.
Test 4-, 6- and 8-bit wet-hour shares, companding and adaptive
exceptions. Vary temperature, moisture, solar and wind precision
individually and together. Record the smallest representation that
passes each runoff, peak, sediment and snow criterion and compare
with plausible parameter uncertainty. Avoid counting repeat timings
or mostly dry runs as independent positive-response evidence.

Use **20× smaller complete files** as the working storage target.
Preregister the operational denominator from the actual delivery
workflow. For engineering scale a 365-day year of seven dense f32
fields occupies 245,280 bytes. A 20× budget gives 12,264 bytes per
station-year before any shared overhead is deducted. Include metadata,
templates, masks, offsets, checksums and fallback payloads in measured
totals. Compare with equivalent losslessly compressed hourly files
at matched random access and report both ratios. Do not credit a
codec for omitting fields or removing audit tables from the B5 source.
Report totals and per-climate distributions including the wettest
sites. If only dense storage clears 20×, say so.

Write the protocol, analysis code skeleton, fixture manifest and a
dated hash receipt before scoring. Name the estimands, sampling units,
exclusions, rate budgets, comparisons, margins, resampling seed,
confidence intervals, subgroup support and treatment of failures.
Inventory available USCRN five-minute and any independently qualified
minute gauges. Record licensing, clock labels, tip precision, quality
flags, common support and prior use. A fine-gauge timestamp is itself
an interval. Pin any additional data before opening outcomes.

Check every station's first and last UTC start, local offset, unique
hours, observed counts by variable, support masks, control residuals
and daily reductions. Reconcile 213,529,709 GHCN and 111,898,266 SNOTEL
hours with the inventory. Test a 24-hour date, 8,784-hour leap year,
New Year, offset conversion, a missing interior hour, partial edges
and no padding. Pin actual observed and filled counts by network
before expensive work. Complete-month and year scores require all
expected supported hours. Direct-observation scores also require all
relevant observation masks. Score valid partial intervals separately.

Assign geographically connected station groups across **both** networks
before selection. Reserve spatial groups and a later contiguous time
block separately. Use a fixed development subset stratified by network,
region, elevation, season and sensor coverage for rapid iteration.
Keep co-located and donor-linked examples together or exclude conflicting
pairs. Buffer boundaries by the event separation rule and quarantine
whole intersecting storms and shared weather systems. Freeze a file
listing the assignments and exclusions. If donor connectivity collapses
the split, use a held region and purge cross-boundary donors. B5 can
test generalization of compression to unseen records only. Require
genuinely unused fine-gauge sites or years for a new physical accuracy
claim. Otherwise restrict DC8 to available replay claims.

### DC1 — Is a single new start enough?

On development records, start with positive depth and six consecutive
valid dry hours separating events. Repeat with three and twelve hours
and a source-resolution wet threshold. Treat unknown hours as censoring.
Identify events on a continuous clock before assigning start dates.
Compare direct-only records with reconstructed and daily-constrained
periods. Count starts per day, carry-in without starts, multi-day
storms, wet gaps, elapsed versus active hours and fractions of depth
and high-intensity hours affected. Do not infer independent overlapping
cells from one scalar gauge. Test overlap with known synthetic sources.

First give each candidate perfect knowledge of available hourly bins.
Compare a midnight cut, a single start with carryover, a single start
with an explicit exception and multiple starts. Hold shape fidelity
fixed where possible. Report the minimum observed exception frequency
under each event definition and a merge-only control. Show regional,
seasonal and depth distributions, pairwise station arrival lags and
worst examples in an offline HTML report. Decide which indexing choices
deserve a prototype. Never discard difficult days to make one start fit.

### DC2 — Reference Rust implementation

Create the experimental decoder crate and a Rust encoder under
`research/daily-codec/`. First stream exact hourly bins and direct
timed breakpoints. Compare losslessly compressed hourly columns,
sparse wet-hour indices with exact amounts, and the same fields in
compressed Parquet. Include every mask, index and template in the
byte count. Verify random access including carry-in with the contract
fixtures. Build a Forest test harness now to establish that source-aware
reference delivery matches the native path before optimizing formats.

Use two daily comparators. Fit the conventional four-parameter
double exponential to the available chronology under the native
midnight assumption. Separately measure existing observed-v2 storm
generation with pinned seeds. Its generation error must not be
attributed to the four-parameter representation. Verify the reference
curve against the pinned Forest implementation and document differences.

### DC3 — Timing and shape at fixed cost

Start with the DC0 lossy hourly shortlist at fixed timing. Cross the
viable DC1 start policies with these additional representations. Separate
the benefit of moving onset from the benefit of changing shape. At each
step compare both a high-precision fit and the actual quantized decode.

| Family | What gets stored | Test |
|---|---|---|
| D0 | Depth, duration, relative peak time and peak/mean ratio | Current untimed baseline |
| D1 | D0 plus start | Marginal value of timing |
| D2 | D1 plus fraction of depth before peak | Independent rising and falling limbs subject to feasibility |
| D3 | Scaled normalized cumulative template and ID | Learn on training storms only, charge dictionary bytes |
| D4 | Times at selected cumulative depth fractions | Add dry-gap markers and test explicit peak constraints separately |
| D5 | Adaptive cumulative breakpoints | Spend bytes only where simplification degrades delivery |
| D6 | Multiple pulses | Escalate only if simpler candidates miss consequential bursts |

Screen at 0, 4, 8 and 16 extra bytes per wet event over the measured
D0 cost, plus an unconstrained reference. Compare actual total bytes
per station-year at matched quality, including dry days. Test a
per-event budget against adaptive allocation at equal total cost.
Use exact sparse hourly fallback where fitting fails. Report fallback
frequency, bytes and error by stratum. A candidate that exceeds budget
stays visible. Advance a small set for paired Forest testing.

### DC4 — Weather beyond precipitation

Hold timed rain fixed. Replace one hourly variable group at a time,
then test the combined record. Start with temperature, dew point and
humidity jointly. Compare daily extrema alone, extrema with time of
occurrence and a selective hourly correction during wet transition
hours. Next test solar and wind controls in the contract. Score
hourly errors, extrema, threshold crossings, daily energy, calm and
vector errors, and joint precipitation-temperature timing. Restore
exact inputs for ablations. Identify which weather detail the consumer
can use and charge all fields to the integrated result.

### DC5 — Resolution and subhourly inference

Use the same native events through four paths. Compare native gauge
breakpoints, hourly totals delivered uniformly, decoded hourly totals,
and optional modeled subhourly trajectories with each hour conserved.
Also encode native data directly to estimate a shape family's ceiling.
Report each paired difference and the total. Never feed a measured
subhourly peak to the hourly-only encoder. Use the existing
[I6 trajectories](../work-packages/20261229-hourly-peaks-i6/results.md)
as a separate sensitivity arm. [I7](../work-packages/20261229-hourly-peaks-i7/package.md)
evaluated station parameters. It supplies no event truth. Keep any
random draws in the research encoder and record their identities.

### DC6 — Does the difference matter in Forest?

Pin the Forest revision, adapter, inputs and surface parameters.
Run paired sequences with the same spin-up, soil water, snowpack and
routing. Include forest, disturbed or water-repellent soil, road and
snow-transition cases. Test isolated forcing swaps from a common
restart and continuous multi-year runs to expose state drift. Do not
recalibrate between arms. First reproduce gross and admitted water,
source tails, hourly arrivals and trace behavior. Compare timing-only,
shape-only, weather-only and joint substitutions.

Score infiltration, runoff volume, peak rate and time, sediment yield,
snow storage, melt and rain-on-snow response. For a connected watershed
use multiple synchronous stations on a UTC clock. Compare relative
arrivals and routed peaks under matched station-to-hillslope assignments.
Document any variables the pinned engine cannot expose. Keep spatial
interpolation fixed. Require enough paired events in each primary regime
or report the limitation. Publish hydrographs and case failures alongside
aggregate scores.

### DC7 — Freeze the implementation

Choose the simplest non-dominated representation meeting the prespecified
criteria. Compare independent station-year blocks to smaller blocks in
one indexed file. Measure bytes including metadata, cold and warm
random-day and range latency, annual throughput, memory, temporary
space and end-to-end Forest overhead. Report single-thread and bounded
machine-wide runs on the same hardware, with compiler, dependencies,
cache state and repeated medians and p95s. Include a small developer
fixture and a full development scan. Test reproducibility across thread
counts, corrupt inputs, version negotiation and an external Rust build
using only the decoder. Freeze a format specification, golden files,
release candidate hashes and evaluation command before confirmation.

### DC8 — Confirm and decide

An independent reviewer checks frozen assignments, implementation,
metrics and hashes. Run the locked comparison once on unused panels.
Report the full comparison, exceptions and uncertainty in reproducible
HTML with climate-regime examples, cumulative depth, rates, station
lags, hydrographs and storage versus error plots. Separate development,
spatial transfer, temporal transfer and confirmation. After scoring,
run all-station accounting for both networks including partial records.
Keep restricted station data local. Decide among adopting the codec,
limiting its use or retaining exact compressed hourly blocks. Changes
after confirmation require a fresh development record and fresh evidence.
Production integration and public data distribution are separate decisions.

## Concrete Steps

Start from the cligen-rs root on `feat/ghcn` with DuckDB 2.0.1 and jq.
The following read-only check requires the original private B5 pair.
It does not require any retired B3, B4 or B5 stage payloads.

```bash
design=docs/work-packages/20261231-daily-codec-design
store=docs/work-packages/20261230-cligen-build-b5/raw/build
export PATH="$PWD/docs/work-packages/20261226-ghcn/raw/hourly/national/bin:$PATH"
set -o pipefail
bash "$design/inventory.sh" "$store" | cmp - "$design/artifacts/inventory.json"
git -C ../wepp-forest-rs rev-parse origin/feature/distributed-hillslope-hydrology
```

Expect silent equality and Forest `45e406fc72e142d80d8072e95c5e7e92e6f748bb`
for DC0-S. Record and review any revision change. Use a separate
checkout and the [pilot replay](../work-packages/20261231-daily-codec-synthetic/package.md#scope-and-replay).
Next create `docs/work-packages/YYYYMMDD-daily-codec-dc0/` with a
protocol, calendar fixtures, split ledger, analysis plan and exact
replay command. No codec executable exists at design time. Add the
locked Rust commands to each package before collecting its evidence.
Keep dependency builds warm across iterations. Run the small fixed
fixture before the full development sample.

## Validation and Acceptance

**Proposed primary endpoint.** On a fixed UTC window containing the
same reference storm and its shoulders, integrate the absolute difference
of the two cumulative precipitation curves and divide by reference
depth. For equal mass this gives the mean time that water was displaced,
in hours. A uniform one-hour shift costs one hour. Score on the common
hourly grid for B5 and at native resolution in DC5. Use disjoint windows
defined on the reference clock, score all dry periods for false rain,
and report mass crossing window boundaries separately. Do not renormalize
unequal masses to hide a miss. Also compute the continuous record score
per station so event matching cannot erase shifted water.

Use reference-depth weighting within station, then equal station weights
within each network. Show unweighted, volume-weighted and upper-tail
results separately. Report events below 1, 1–5, 5–10, 10–25, 25–50
and at least 50 mm, with lower endpoints inclusive. Estimate storm
lags in absolute UTC. Use circular time only for local hour-of-day
climatology. Report onset, end, centroid, peak timing, missed events,
dry intervals and cross-midnight errors. Use the earliest maximum for
ties and additionally report distance to the nearest tied peak.

Measure peak accumulated depth converted to mm/h over moving 5, 15,
30 and 60 minute windows only where reference resolution permits.
Report energy, energy times peak 30-minute intensity (EI30), and
relative bias of the largest rates using one pinned event and energy
definition. For coarse gauges report maximum clock-hour depth separately.
Score both tails and station-level bias. Avoid percentages with tiny
denominators. Classify winter subsets from fixed reference forcing and
initial snow state, never from a candidate's predicted phase.

**Provisional decision rule for DC0 to challenge.** Test whether a
compact candidate reduces timing error over D0 on liquid storms of
at least 25 mm and stays within 0.5 h of the unrestricted alternative
at comparable storage. Require exact mass and masks, and an actual
storage or throughput advantage over the best simple hourly baseline.
As initial practical margins use 5% for runoff volume, 10% for peak
discharge and 10% for sediment yield relative to direct forcing.
For each use sum of absolute paired errors divided by sum of reference
magnitudes on a fixed panel. Report false production on zero-response
cases separately. Check both networks, large rain and transition cases
separately. Pin snow, synchronization, tail and performance limits
from application needs and reference repeatability in DC0. These
figures are planning assumptions. They have no standing as WEPP tolerances.

Predefine the candidate shortlist and one primary contrast for
confirmation. Use paired 95% intervals resampling spatial groups and
storm or year blocks, preserving simultaneous sites. Estimate required
independent groups from blinded support and development variance.
Require the upper confidence limit to clear a noninferiority margin
and the improvement interval to exclude zero for superiority. Report
inconclusive results when support is inadequate. Select no codec on
storage alone. A simpler exact hourly representation is an acceptable
outcome.

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
and `cargo test` in the repository root and affected research crates.
Apply [AGENTS.md](../../AGENTS.md) including independent scientific
review, coverage gates and the consumer repository's own checks for
later integration work. Keep numerical decisions and review dispositions
with their work packages.

## Idempotence and Recovery

Key experiment outputs by inputs, station, date block, protocol,
split, code, parameters and toolchain. Validate hashes before reuse.
Write partial results privately and publish only complete partitions.
A retry of the identical frozen evaluation resumes from its receipts.
Do not relabel exposed results as blind. Keep databases read-only,
never replace `current.json`, and clean only owned scratch after checks.

## Artifacts and Notes

Each package records scope, commands, exclusions, timing, storage,
checksums, review and disposition. Commit aggregate tables, fixture
definitions and portable reports. Keep source data and private
predictions in ignored `raw/` directories. The B0 distribution hold
continues independently of any codec outcome.

## Interfaces and Dependencies

The compiler-facing boundary belongs in
[the proposed specification](../specifications/SPEC-DAILY-CODEC.md#decoder-and-forest-boundary).
The Rust encoder may use DuckDB and Polars. The stand-alone decoder
must run without either. Forest remains responsible for hydrology and
phase. The initial study requires no acquisition or production changes.

Revision 2026-12-31. Established DC0–DC8, the timed replay hypothesis,
reference experiments and independent confirmation boundary.

Revision 2026-12-31 DC0-S. Prioritized lossy hourly encoding, measured
the distributed Forest sensitivity to rain resolution and defined the
whole-file 20× comparison.

Revision 2026-12-31. Deferred further work after the synthetic pilot
and recorded hourly quantization as the preferred direction.
