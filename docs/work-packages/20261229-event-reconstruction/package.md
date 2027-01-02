# Reconstructing storm peaks from hourly rainfall

2026-12-29 · `feat/ghcn` at `42c2738` · Static design · `EXECUTED-COMPLETE` for this proposal

**Build one Rust component that estimates plausible rainfall histories
within each observed hour.** Give WEPP-Forest a timed sequence for each
event. Derive CLIGEN station statistics from the same sequences. Keep
Fullhart's published adjustment in station preparation and use it as a
diagnostic when hourly peaks are available. Leave faithful CLIGEN and the
existing daily weather contract unchanged.

The first decision is whether atmospheric conditions tell us how tightly
rainfall was concentrated in time after we already know the hourly totals.
The [experiment plan](artifacts/experiments.md) specifies how to test that
claim and when to stop. This package records the design. No model has been
fitted, no new data acquired and no replay executed here.

## Why start with the event?

Consider two adjacent hours, each with 10 mm of measured rain and dry
hours on either side. Each row below satisfies every hourly observation.
The rates are illustrative rectangular pulses.

| Possible history | Wettest rolling 30 min | Wettest rolling 60 min | Maximum 30-minute rate |
|---|---:|---:|---:|
| Uniform across both hours | 5 mm | 10 mm | 10 mm/h |
| 10 mm from 00:10–00:20 and 10 mm from 01:40–01:50 | 10 mm | 10 mm | 20 mm/h |
| 20 mm from 00:50–01:10 | 20 mm | 20 mm | 40 mm/h |

The last two histories even have the same rate while it rains. Moving
the pulses changes how much water arrives in one continuous burst.
A scalar correction cannot supply that timing to an infiltration model.

The existing [WEPP-Forest breakpoint experiment][forest-study] held
hourly depths fixed across 16 simulated hillslope profiles. Summed
runoff rose about 1% and sediment export about 19% with five-minute
forcing. The fine and coarse inputs came from the same synthetic storm.
This establishes sensitivity to timing. Accuracy needs measured rainfall.

## Separate concentration from the observation clock

For a complete event with positive rainfall, let `H60` be the largest
fixed-hour depth. Let `P30` and `P60` be maximum depths over rolling
30- and 60-minute windows on the same record. Use mm for all three.
The ratio of maximum half-hour rate to fixed-hour rate has two parts.

```text
K = 2 P30 / H60 = (2 P30 / P60) × (P60 / H60)
                   concentration    clock alignment
```

With nonnegative depths and full window support each factor lies between
one and two. A storm crossing an hour boundary can therefore give an
overall ratio above two. The two factors depend on the same trajectory.
Compute both from each realization. Multiplying separately averaged
factors would lose that dependence. Keep the rolling-window convention
explicit, including the step size and support at event edges.

[Fullhart et al. (2021)][fullhart] fitted slopes to station monthly
statistics. Those slopes are a useful baseline for the station product.
They do not identify the two factors for an individual event. In our
[I0 holdouts](../20261229-hourly-peaks/results.md), rainfall concentration
helped recover some climate-class differences, but the conclusion changed
with weighting. All stations in a class shared one training label.
Use independent subhourly gauges as the next source of truth.

## Physical hypothesis

The [ingredients approach to heavy rain][doswell] relates rainfall rate
to moisture supply, ascent and precipitation efficiency. A first-order
moisture flux scales as `ρ w q`, with air density `ρ`, ascent speed `w`
and water vapor mixing ratio `q`. Efficiency determines how much reaches
the ground. At a point, cell size, motion, replenishment and repeated
passage affect how long that flux persists.

When the hourly depth is given, uniformly multiplying all rates within
a storm leaves the concentration ratios unchanged. A useful atmospheric
predictor must help explain **timing, persistence or organization** beyond
what the hourly sequence already reveals.

| Mechanism | Candidate observations | Question |
|---|---|---|
| Moisture supply and saturation | Prestorm dew point, vapor pressure deficit, column water, relative humidity aloft | Does the environment support sustained rain? |
| Rapid change | One- and three-hour changes of air temperature, dew point, saturation deficit and pressure | Do transitions help locate brief bursts? |
| Ascent and instability | CAPE, inhibition, vertical motion, convective share of rain | Does instability help distinguish pulses from steady rainfall? |
| Residence and replenishment | Steering winds, shear, moisture convergence and terrain-normal flow | Does the signal persist or recur over the site? |

Begin with a distribution of effective pulse widths, positions and
numbers of pulses. For a single decaying exponential with timescale
`τ` in hours and enough support, the concentration term is
`2 / (1 + exp(−0.5 / τ))`. This is a useful limiting case for synthetic
tests. Several separated cells can produce the same ratio with very
different exposure histories. Keep a multiple-pulse alternative.

Use surface stations first, then test the incremental value of ERA5.
Treat grid variables as proxies. Record their valid intervals and
distinguish prestorm predictors from retrospective evidence such as
cooling during rain. Separate observed from imputed covariates and flag
rain-derived predictors. A forecast would require its own information
cutoff and validation.

## Proposed architecture

```mermaid
flowchart TD
    A["Hourly precipitation, quality flags and station span"] --> B["Continuous event clock"]
    B --> D["Conditional storm shape in Rust"]
    C["Hourly weather, ERA5 and terrain where supported"] --> D
    D --> E["Conserve each hour and sample timed rainfall"]
    E --> F["Five-minute cumulative breakpoints"]
    F --> G["WEPP-Forest historical replay"]
    E --> H["Rolling depths and event peak timing"]
    H --> I["Monthly MX.5P and station TimePk"]
    J["I0 Fullhart lookup"] -. "station benchmark" .-> I
    I --> K["Station parameter builder"]
```

Develop in the standalone Rust research workspace. Keep the numerical
kernel independent of file readers, CLIGEN state and WEPP-Forest state.
One component owns reconstruction. Each consumer owns its conversion
and read-back checks. Define a versioned interface before adoption.

1. **Prepare hours.** Normalize source interval ends to half-open UTC
   intervals `[start, end)`. Retain source clock, station location, units,
   QC, depth, observation mask and imputation method. Accept only supported
   hourly amounts. Flag partial airport accumulations, traces, uncertain
   zeros and phase uncertainty. Begin with liquid rainfall. Keep snow,
   mixed phase and melt outside the first fit.
2. **Identify events on the continuous axis.** Start with six consecutive
   verified dry hours to separate events. Test sensitivity to this choice.
   Unknown hours never establish a dry boundary. Mark truncation at
   unsupported gaps and record ends. Keep storms intact across midnight,
   month, year and file boundaries. Never extend a station's lifespan.
3. **Condition on the full hourly sequence.** Use adjacent totals,
   rolling one-, three-, six- and 24-hour concentration, wet runs and
   intervening dry hours as the first control. Estimate a joint distribution
   of shapes for the event. A pulse can cross hours. Independent hourly
   draws would impose an artificial clock on storms.
4. **Constrain and sample.** Allocate each hour's depth across twelve
   nonnegative five-minute increments using the event shape. Their sum
   must equal the supplied hourly depth. Preserve dry intervals, honor any
   finer observations and reject inconsistent constraints. No positive
   depth in a zero hour. Carry a distinct flag when the conserved amount
   itself was imputed. Represent timing uncertainty using whole trajectories.
5. **Store and replay.** Keep hourly inputs, sparse wet-event increments,
   event summaries and split assignments in Parquet with JSON provenance.
   Store explicit coverage so omitted rows cannot silently become zeros.
   Key draws by model revision, stable station and event identity, seed
   and member. Preserve results across thread counts and chunk boundaries.
   Use Polars for columnar I/O, Rayon across events and DuckDB for audits.
   Stream members to consumers and retain replay keys to avoid materializing
   every dry five-minute interval across the national archive.

Preserve observed totals before and after serialization. For a quantized
export, work in representable depth units, distribute rounding residuals
within the source hour and verify cumulative depths on read-back. Reject
lossy handoffs that cannot preserve the required hourly totals.

## Two consumers

### WEPP-Forest historical replay, 1980–2025

Construct each member's cumulative rain series on the destination model's
local day clock. Split only at export. Begin at zero cumulative mm, include
dry plateaus and close at the correct daily depth. Preserve the same event
and member across a 24:00 to 00:00 boundary. Supply the series through
[breakpoint climate][forest-input] with hourly water balance. Do not
also schedule the same rain using `inputs.rain_events` or pass it through
daily stochastic storm generation.

Compare complete member histories from identical initial conditions.
For isolated event tests also use a shared antecedent state. Keep
hourly depths, other weather, terrain, burn severity, soils and management
fixed. Vary only the within-hour history. Report distributions of runoff,
sediment export and peak magnitude and timing. Separate this uncertainty
from uncertainty in imputed hourly rain.

The existing [five-minute direct runoff estimate][forest-peak] is a
diagnostic on eligible hillslopes. It does not feed the erosion or
watershed calculations. The rainfall breakpoints change model forcing.
Track input resolution, hydraulic steps and reporting windows separately.
For eventual hillslope networks, preserve shared event timing across
nearby sites before interpreting synchronized watershed peaks.

### CLIGEN station statistics, 1996–2025

Within each member, find each complete local year-month's maximum
rolling 30-minute depth and multiply by two for mm/h. Average those
rates by calendar month across eligible years. Convert to inches/hour
once at the `MX .5 P` boundary. Record month-edge window assignment,
missing support and the number of measured versus reconstructed years.
Calculate maxima **before** summarizing members. Averaging rainfall
curves first would flatten misaligned peaks.

Separately compute the station's 12 cumulative `TimePk` probabilities
from relative time to peak within eligible events. Freeze event boundaries,
peak duration, ties and censoring before fitting. These bins describe
fractions of storm duration, independent of calendar month. Preserve
uncertainty across members and report parameter recovery separately.

Retain I0 outside generation for supported stations until the physical
model earns replacement. Never apply its multiplier to a reconstructed
30-minute peak. Preserve the [station representation](../../specifications/SPEC-STATION-DOCUMENT.md#parameter-mapping)
and [observed daily v2 path](../../specifications/SPEC-OBSERVED-PARQUET.md).
Neither needs to carry the event archive.

## Decision and scope

The design is complete when both consumers, conservation rules, evidence
limits and a falsifiable next test are documented. This is a static
proposal with no observed-data run, interface adoption or numerical
change. Calendar preflight applies to the first empirical package.
The [next experiment](artifacts/experiments.md) begins with a synthetic
fixture and matched gauge records. Either consumer can remain on its
existing path if only the other benefits.

[fullhart]: https://www.tucson.ars.ag.gov/unit/publications/PDFfiles/2549.pdf
[doswell]: https://www.atmos.albany.edu/daes/atmclasses/atm509/papers/Doswell_etal_1996.pdf
[forest-study]: https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/43c919f91ddf0e1b483855abf6f43f19dbfd2f87/docs/work-packages/20261217_peakflow_suite/package.md#breakpoint-experiment
[forest-input]: https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/43c919f91ddf0e1b483855abf6f43f19dbfd2f87/docs/run-files/v1/hillslope.md#timed-rain
[forest-peak]: https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/43c919f91ddf0e1b483855abf6f43f19dbfd2f87/docs/user-guide.md#five-minute-hillslope-peaks

Root formatting, Clippy with warnings denied and tests passed. The
checks cover the existing workspace. The proposal adds no executable behavior.
