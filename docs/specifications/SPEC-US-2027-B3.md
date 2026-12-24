# SPEC-US-2027-B3 · Provisional reconciliation 1

Research contract frozen before comparison. [B1/B2](SPEC-US-2027-EVIDENCE.md)
defines provenance, units, masks, station keys and geographic roles.
[Package](../work-packages/20261224-us-2027-b3a-b3b/package.md).

## Immutable identities

A future release manifest binds collection, never-reassigned version,
database revision and SHA-256 of exact database bytes, reconciliation
revision, source-manifest digest and per-station exact case-sensitive
filename and digest of parameter bytes with format and schema version.
Keep the manifests and corresponding bytes. Use a versioned route such
as `stations/?collection=us-2027&version=2027.1&station=id106388.par`.
Percent-encode each UTF-8 value, decode once, require one exact key per
component and resolve through that immutable manifest. No case folding,
latest fallback, aliases or filesystem lookup. Show a separate upgrade
action. Missing keys, versions, artifacts and digest mismatches must fail.

At project creation resolve Config Builder choices once. Pin the above
identity and manifest digest, executable release, platform, binary hash,
profile, algorithm revision, RNG scheme, seed/state and burn, effective
[RunSpec](SPEC-RUNSPEC.md) bytes and digest, localization recipe and
exact localized station bytes and digest, auxiliary file identities and
digests, and output format/schema. Retain all referenced artifacts.
Recheck hashes before replay even after defaults change. Explicit upgrades
create new records preserving both links. B6 must exercise changed defaults,
missing and altered bytes. B3.1 has no release version or generator authority.

## Sampling and variables

Use B12-1 digest-pinned daily data, native source completeness before
intersection. Each group uses the same dates across all sampled grids
supplying it. P uses precipitation, T requires both extrema, S horizontal
energy, H direct mean dew point (PRISM only). Require every source day
in each month, then drop structural gaps across the union of calendars.
Keep the original date labels. Attribute each consecutive pair to its
second day, including cross-month pairs. Never bridge missing dates.
In fit comparisons additionally require complete linked GHCN months on
the same fields and dates. No point solar proxy. Climate application uses
no point values. Scores may differ from all-year grid estimates.

For each calendar month pool eligible days. Use population SD and third
standardized central moment. Wet means >0 mm, with a separate ≥1 mm
analysis of the entire P tuple. Require ≥30 wet days and ≥30 pairs per
antecedent state and positive wet-depth variance in each contributing
series. With insufficient P support retain the whole historical tuple.
Require ≥24 complete instances of the month to update any group. For
fit diagnostics require ≥10 common instances. These are screening choices
to limit sparse denominators, not guarantees of representative sampling.
Keep rejected inputs visible. Use °C, mm, MJ/m²/day, dimensionless skew
and probability fractions. Convert 2015 inches ×25.4, °F by (F−32)×5/9
(SD ×5/9), Langley ×0.04184. Use fixed columns from [SPEC-PAR](SPEC-PAR.md)
as printed historical quantities. No assumption of matching periods.

## B3a first pass

Compare single products, component median, equal weights, unadjusted
family balance, terrain-adjusted equal weights, the first pass and 2015.
Median is a diagnostic only. B3a assigns half to Daymet and half to
the PRISM and gridMET family, split equally within family. Renormalize
over available families, preserving family balance. This limits double
counting without assuming independence. Apply a conservative sensitivity
of −0.003 °C/m to both daily temperature means using reported minus grid
height capped at ±200 m. This deliberately limits the adjustment to
0.6 °C per grid, with zero change to SD. No extrapolation of rain, dew
point or solar by elevation. Record source and adjusted quantities.

For precipitation mix same-day empirical distributions. Multiply each
source's wet count and first three conditional raw moments by its source
mass (moments also by wet count), then recover conditional mean, SD and
skew from the pooled sums. Pool transition numerators and denominators
with the same source masses. Effective weights for wet moments and each
transition are proportional to weighted denominators. This preserves
mean daily wet depth as wet fraction times conditional mean. Retain the
wet fraction and unconditional wet depth as diagnostics. Other fields
use linear weights on the reported statistics. No value-based trimming.
Keep time-to-peak bins, half-hour intensity, directional wind, calm and
all scalar/header/interpolation fields historical. Preserve original
records, including unread text. No mutation or export.

## B3b prospective decisions

Use only the 298 fit keys. Score each eligible station-month on its own
held-out spatial block. All B3a rules are fixed. Test exactly two changes.

* Reduce gridMET mass within its family from 1/2 to 1/4, keeping total
  family mass fixed. B2 found elevated trace-sensitive wet frequency.
  Test the entire P tuple jointly at both thresholds against the same
  threshold-specific observations.
* Remove half the seasonal T midpoint residual estimated on other fit
  blocks, subtracting the same shift from high and low to preserve range.
  Take the median of block mean errors by DJF, MAM, JJA, SON. Require ten
  training blocks, otherwise zero. Cap the shift at ±0.5 °C to prevent
  large pooled corrections. Refit selected offsets on all fit blocks.

For each correction require ≥10 scored blocks per endpoint, ≥2% lower
mean scaled absolute error and improvement in strictly more than half
the blocks. Average absolute errors within block and endpoint, then
equally across blocks and endpoints. Reject if any endpoint's block-mean
MAE increases >5% or pooled 95th percentile absolute error increases
>10%. Rain endpoints are five parameters, wet fraction and unconditional
wet depth. Require the rain rule to pass separately at both thresholds.
Temperature endpoints are the two means. Freeze both decisions before
catalog application. No post hoc adjustments.

## Descriptive flags

Each scale below is one screening unit, chosen as an interpretable
absolute discrepancy in the declared units. No confidence or acceptance
claim attaches to these choices.

| Fields | Scale |
|---|---:|
| Wet mean, SD, skew | 1.5 mm, 2 mm, 0.75 |
| Both transitions and wet frequency | 0.05 |
| Wet contribution per calendar day | 0.3 mm/day |
| Temperature means, SDs, dew point | 1 °C |
| Solar mean, SD | 1.5, 1 MJ/m²/day |

Flag the maximum of adjusted product range, absolute terrain effect,
absolute first-versus-second 15-year estimate difference and absolute
fit-only matched out-of-block error, each divided by the field scale.
Use half records only with ≥8 instances per half and ≥10 per P denominator.
Mark missing diagnostics, including absent local comparisons. Keep location
uncertainty separate as B1 history spans, effective elevations and NED
rounding-window relief. Never treat missing spread as zero evidence.

* U takes priority for duplicate, identity, header or terrain conflict,
  no epoch, or current NOAA separation ≥10 km. This broad outer screen
  catches gross mismatches beyond multiple grid widths. Preserve originals.
* E records historical-only fields and unsupported updates. No fabricated
  replacement. Preserve source-specific reasons.
* D for score >2 or a reported versus NED point discrepancy ≥100 m.
* C for score >1, fewer than two sources, absent split diagnostic or
  any remaining location warning. B for the remaining estimates.
* A requires B conditions plus score ≤0.5 and ≥24 matched fit instances.
  The local error is a fit-only annotation. Its absence elsewhere conveys
  no agreement. Every grade retains independence status unproven.

Report first and final flags and station counts, worst fields and changes.
Stratify development errors by season, relief (≥100 m versus lower) and
matched support (10–23 versus ≥24). Keep poor results and all regressions.
Independent interval criteria remain a separate prospective decision
before calibration. Neither B3 nor its flags change A4d or generator gates.

### Comparison details fixed before scoring

The historical comparison uses only stored fields at the primary
threshold. Its original threshold and reference dates are unknown.
Neither wet frequency nor contribution per day has a direct 2015
counterpart. Do not infer them. Missing point fields, missing split
diagnostics and single-source ranges remain unavailable. Break pairs at
the half-record boundary. Fit residuals enter flags only on matched
periods, never as catalog predictors. Denominator tests use previous wet
and previous dry counts separately. For a half record also require ten
current wet depths. For uncertainty diagnostics take the absolute change
in the blended estimate including any selected fixed correction. D, C, B,
A precedence applies to eligible estimates. U and E take priority.

## B3.1 evidence layout

Use the exact filename as primary key throughout. The private station
table carries the original digest and records 1–3 and 83 verbatim plus
scope, grade and reason for their fields. The digest resolves the entire
legacy file in B12-1. The historical field table indexes records 4–82
and slots 1–12 by filename, record and slot. Slot is calendar month
except for the time-to-peak CDF, where it is bin. Preserve 2015 values in
declared file units. The original lexemes remain authoritative.

The detailed table uses filename, field, threshold and month. Include the
two P diagnostics and the entire mm1 sensitivity in addition to the 12
candidate parameters. Store comparable history, each source statistic
and adjustment, source and effective weights, first and selected estimates,
complete year bits (bit 0 = 1991), days, denominators, separate scale
components, flags and reasons. Join source cells, roles and location
warnings to the pinned B1/B2 support and station tables by exact key.
Absent estimates and diagnostics are null. Unsupported estimates have no
active weights. E resolves to history via the record map and U has no
usable value. Diagnostic-only rows with inadequate data have no historical
fallback and use U. Suppress catalog estimates at unresolved locations.

Only the primary 79 × 12 slots contribute to each station's grade counts.
Scalar and interpolation metadata have their own station disposition.
Summarize weakest contemporary fields separately from the always retained
historical rows. Keep summaries and checksums public. Keep detailed values,
fit comparisons and original bytes private. This research layout creates
no generator or distribution contract.
