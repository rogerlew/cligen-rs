# B5 · Prospective geographic transfer and generation protocol

Research only. Freeze before opening any point outcome. Use [B1/B2](SPEC-US-2027-EVIDENCE.md),
[B3.1](SPEC-US-2027-B3.md), [agreement v1](SPEC-US-2027-AGREEMENT.md),
[B4](SPEC-US-2027-B4.md) and [ADR-0002](../decisions/0002-quality-metrics-authority.md).
[Receipts and findings](../work-packages/20261224-us-2027-b5/package.md).
No confidence interval, independent validation, tuning, promotion or release decision.

## Access and identity

Use the exact pins in tools/us2027_b5/boundary.py and artifacts/build.json.
Check before decoding. Only read B4-1/archive identity and database read-only.
For simulation use B1 digest-bound us/<par> for every resolved B4 filename.
For transfer require explicit operator approval after the protocol commit,
including replay. Record it privately and bind to the freeze. Without it,
deny even the evaluation manifest call. Never traverse B12-1. Only use
normalized.sha256 as an index, the three sampled grid files and the one
linked GHCN file per evaluation key from pinned B1 partitions and station
tables. Verify whole objects in memory before projecting date, source_day,
p, high, low, plus td for PRISM and GHCN and linked for GHCN. Reject
redirections, unexpected keys, fields, dates, masks or digests. Log attempted
reads before opening and verified digests after. No permission for fit,
calibration, pilot or reserved confirmation point data. Keep detailed
results and logs private. Publish grouped statistics only with ≥3 stations
and ≥10 cells, otherwise counts. Keep sparse results in private tables.

## Geographic estimands

All 35 evaluation candidates in six B1 blocks, no replacements. Reuse
B3 climate.stats and frozen decision. Use the package calendar preflight.
Native complete months first for every supplying grid and linked GHCN,
then intersect native labels. P needs p, T both extrema, H direct dew
point with PRISM. Exclude solar, wind and storm targets without observations.
Require ≥10 complete matched instances of each month. For P require ≥30
wet depths and ≥30 pairs after each state, positive depth variance for each
series. Assign consecutive pairs by second date, including across months,
never across gaps. Pool complete days per calendar month with B3 population
moments. No years inferred from isolated months. Log masks, counts and exclusions.

Compare on one eligible station-month set per threshold and group, requiring
both archived passes to have estimates (B3 ≥24 grid years and its original
support rules). Exclude E/U. Hold the observed statistic fixed. Compare

* archived first and selected targets on their original grid period,
* recomputed first and selected blends on exactly the observed dates,
* historical 2015 printed targets once on those same observations, with
  unknown period and threshold. No historical wet fraction, contribution
  per day or ≥1 mm targets. No period adjustment.

Report each B3 P endpoint (>0 and separately ≥1 mm), T and H in B3 units.
Bias = estimate minus observed. Pool bias, MAE, linear p95 absolute error,
counts and paired absolute-error regressions vs first and history. Average
cell absolute errors within block then weight blocks equally. Stratify
separately by DJF/MAM/JJA/SON, B1 NED relief ≥100 m vs lower and region
(west of 110°W, 110°W to west of 90°W, east including 90°W).
Show blocks and 10–23 vs ≥24 support. Flag <3 blocks as geographically sparse.

Primary transfer test concerns the rain revision. For each threshold and
estimand divide block MAE by the seven B3 P scales and average endpoints
equally within block. Require ≥4 complete blocks, ≥2% lower mean across
blocks, strict improvement in more than half and no individual endpoint
block MAE increase >5% or pooled p95 increase >10%. Compare by multiplication.
Require all four tests for consistent transfer. Otherwise report mixed or
insufficient evidence. Six possible blocks limit inference regardless of result.

For each pass use its fixed B4 station and monthly letters on archived
primary estimates only (exclude both auxiliary P rows at both levels). Tabulate physical error by field and grade. For
each level also compare D/F vs A/B and C on absolute error divided by
B3 field scale, averaging within station then across stations. Require
≥10 cells, ≥3 stations and ≥2 blocks per band to call a descriptive gradient, strictly
increasing means. Show D/F composition by field, season, relief, original
D flags and largest available score component (spread, absolute period
shift, absolute terrain effect in tie order). No fit error at withheld sites.
No regrading or field mix correction. No claim that the associations are causal.

## Paired simulation census

All 2,673 resolved keys including the all-E station. Exclude 92 U with B3
reasons. For each arm (2015, selected) run both 30 and 100 years separately
at burns 0, 10007 and 30011 (32,076 runs). Use unchanged release build,
[SPEC-RUNSPEC](SPEC-RUNSPEC.md) v1, continuous, begin year 1, no interpolation,
faithful_5_32_3 and faithful QC, text and quality enabled. Fixed seeds,
burns on streams 1–9 only. Burns probe variability and can share draws.
Horizons overlap. Neither constitutes independent sampling.

Use temporary private [SPEC-PAR](SPEC-PAR.md) bytes from verified originals
and B4 research documents. Replace only estimated candidate columns, preserve
E and every other byte. Invert B3 conversions (mm / 25.4, °C × 1.8 plus
32 for means only, MJ/m²/day / 0.04184). Round to nearest with greatest
decimal precision fitting six columns including decimal point and leading zero,
at least two decimal places. Reject overflow, nonfinite or invalid probabilities.
Check half-step error, f32 readback and report precision losses. Require
all-E byte parity on inputs, climates and reports at every setting.
Bind private receipts to original, document, transport and generator digests.
No public station export or fabricated modern lineage.

Use [quality report](SPEC-QUALITY-REPORT.md) whole-run group A monthly
generated minus effective target in physical units, including stationary
wet fraction, corrected skew, solar mean in MJ/m²/day and historical wind.
No group A solar SD. Separate rounding and skew adjustments from generation.
For each horizon report mean signed departure, MAE and p95 absolute departure
over complete paired station-month-burn cells, paired MAE change and sample
SD across burns averaged over station-months. Also report MAE of burn means.
Summarize annual precipitation mean and interannual SD, annual 1/3/5-day
maxima and longest wet/dry runs (year means and within-run maxima), by arm,
paired change and replicate SD. No observed extreme or return-period test.
Flag >5% MAE or >10% tail increases as review signals only. Record nonzero
exit, timeout (120 s), invalid output or missing metrics, never impute or
substitute. Exclude incomplete burn sets per endpoint from paired summaries.
Identity, adapter, authorization and parity violations stop the affected
analysis. Repeat transfer from identical inputs and replay all settings
on every hundredth sorted resolved key starting at offset zero plus the
all-E control. Require byte-identical deterministic artifacts and reproduce
full aggregates from retained private measurements.

## Measurement conventions

Keep native generator QC cap give-ups visible as warnings on otherwise
successful runs, with affected-run and event counts. Use report sample
SD and adjusted skew for generated output (B3 target fits use population
moments). Verify text and report digests. Test converted f32 fields
through the CLI's legacy reader on temporary transport only. The converter
describes those specific transient bytes, never the scientific lineage.
Within-horizon paired changes subtract 2015 from selected. Linear quantiles,
sample replicate SD and unweighted complete cells apply. The extra simulation
grade screen is unnecessary. Use grade diagnostics only for transfer.
