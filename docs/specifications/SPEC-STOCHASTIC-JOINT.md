# SPEC-STOCHASTIC-JOINT — A4c development experiment

**Study v1 · [A4c-STOCH](../work-packages/20261224-a4c-stochastic-joint/package.md)**

## Boundary

Use the four frozen [A4a New Meadows controls](../work-packages/20261224-a4a-stochastic-parquet/artifacts/verification.md).
Complete one unmodified A4a run before any sampling, require its exact
Parquet hash, process digest and daily control. The offline generator
consumes only that finished stream and the sealed [A4b companion](SPEC-STOCHASTIC-CALIBRATION.md).
It cannot feed back into storms, retries, quality conditioning or
K10. Keep dates, precipitation depth including traces, storm duration,
peak fraction, intensity ratio and both wind fields bit-identical.
Use the 31-year original case for the primary comparison. The shorter
K10 and century cases exercise deterministic replay and calendars.

## Frozen conditional sampler

1. For each generated day restrict donors to the same month and wet
   state (depth strictly positive). For days after the first, require
   a valid donor lag. No cross-gap links. Stop on unsupported requests.
2. Use fit-only wet depths for the full month. For a tie use the A4b
   mean rank divided by count. Otherwise use the fraction strictly
   below the query. Flag strictly below and above the training bounds.
   Use ranks 0 and 1 respectively and retain every generated depth.
   Dry days have no rank term.
3. Distance is 12 times squared wet rank difference plus the mean
   squared standardized difference between yesterday's generated
   residual vector and the candidate predecessor's residual vector.
   Use all six A4b components and their fit-wide population standard
   deviations. Each predecessor uses its own month/state center.
   The factor 12 normalizes the unit-uniform rank variance. The first
   day omits history. Break ties by earlier donor date.
4. Draw uniformly from the nearest ceil(sqrt(N)) rows of the eligible
   pool. For the first day if dry use all tied donors. Use independent
   NumPy 1.26.0 PCG64 seeded by 20261224 plus the zero-based A4a case
   index. Consume exactly one raw word per day. Index by the high 64
   bits of its product with pool size. No retries.
5. Add the chosen intact vector to its center. Return midpoint ± half
   range, solar ratio times the generated Gregorian day's frozen CLIGEN
   maximum, scalar dew point, VPDmin and VPDmax. Limit only solar ratio
   above one, record the original ratio and use the realized residual
   in the next lag. Reject nonfinite, unordered or negative energies,
   ranges or deficits. Preserve TD above Tmin. No dew-point floor.
   Report implied nonpositive vapor pressures separately. Hold any
   affected output from downstream use. No hourly claim.

## Private research output

The explicit profile is `a4c_prism_joint_v1`. Each study Parquet
file carries separate parent identity and profile metadata, a unique
run ID bound to control, companion, algorithm and seed, generated dates,
weather in A4a units, native VPD in Pa under `linear_vpd_v1`, no RH,
source_observed false, donor index, raw solar ratio and depth category.
Store under the study archive only. Do not emit a production .cli,
use A4a provenance for modified rows or change the executable.
Retain a machine-readable quality comparison and identity receipts.
Require matching outputs on two clean runs and a readback check of
all protected bits, candidate membership and reconstructed values.

## Evaluation freeze

Use the [A4b input hashes](../work-packages/20261224-a4c-stochastic-joint/artifacts/inputs.json).
No tuning on validation. Compare distributions in common units by
month, wet/dry status, and pooled by case. Compare mean, standard
deviation and 5th/50th/95th percentiles of Tmin, Tmax, range, solar,
TD and both deficits. For A4a label scalar-implied deficits explicitly,
max(0, E(T) − E(TD)), with A3 pressure. Use native paired deficits for
A4c and PRISM. Report monthly absolute errors of means, wet/dry contrasts,
wet depth correlations, lag-one correlations and paired endpoint
dependence. Use Pearson correlation, null for undefined cases, and
equal weights on months with common support. Count strict saturation
and equality separately, TD below Tmin, zero deficits and endpoint
pressure failures. Track departures from donor station monthly means.
Report fit-range exceptions by direction, month, severity and resulting
weather for both simulations and validation. Keep tails descriptive.
No composite score or claim of independent skill. A4d owns promotion.
