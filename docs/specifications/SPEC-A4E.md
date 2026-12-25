# A4e private study v1

Only the [qualification package](../work-packages/20261225-a4e-stochastic-qualification/package.md)
produces these research files. Existing runspec, v2 and Forest contracts
remain strict. Reject changed receipts, unsupported contexts, invalid
weather, gaps in generated calendars or changes to protected columns.

Use the [A4b](SPEC-STOCHASTIC-CALIBRATION.md) companion columns and
[A4c](SPEC-STOCHASTIC-JOINT.md) conditional draws unchanged. Identify
the new fit by source, station, mask, period, logical and file digests.
Store A4c study rows and lineage privately. Bind transformations to
those files, algorithm hash, targets and profile. Keep raw donor values.
Dates, storm and wind fields retain exact bits.

## a4e_center_v1

Use one fixed transform per month from eligible fit days. Translate
midpoint to the station midpoint mean. Scale ranges by target mean
range divided by source mean range. Adjust solar fractions r (after the
A4c limit) to kr/(1−r+kr), choosing positive k so mean realized energy
on source dates equals target by bisection to 1e−9 MJ/m²/day.
For depression D from midpoint to dew point use the positive link
log(1+exp(D)) in units of 1 °C, scaled by target mean depression
divided by mean linked depression. This smooth mapping avoids negative
depression relative to the assumed daily midpoint without flooring
dew at Tmin. Reject infeasible or undefined scales. In the prespecified
a4e_balance_v1 sensitivity calculate those same four coefficients on
the complete sampled trajectory by calendar month. This imposes the
means and depends on horizon. Neither transform affects donor history.

With transformed midpoint M, half-range h and positive depression d,
TD = M−d. At Tmin and Tmax assume respective dew points TD ∓ h²/(h+d).
Their mean is TD and both lie below air. Use E from
[SPEC-STOCHASTIC-PARQUET](SPEC-STOCHASTIC-PARQUET.md) at those dew
points for actual pressure, dividing by saturation for RH (%) and
subtracting from saturation for VPD (Pa). Require positive finite
pressures, ordered 0 < RHmin ≤ RHmax ≤ 100 and 0 ≤ VPDmin ≤ VPDmax.
Store both reconstructed pairs as study diagnostics, with profile,
scalar and donor linkage. They are two assumed states, without hourly
timing. Preserve TD above Tmin. Exclude invalid products from use.

## a4e_text_v1 and a4e_wind_v1

In a private copy label the command echo and update only Tmax, Tmin,
solar and TD (°C to tenths and langleys to nearest integer), or TD
alone for the moisture contrast. Preserve each other daily byte,
bind to exact input hashes, retain full precision and both moisture
pairs alongside. Forest consumes scalar TD only. Never claim a v2
or a native hourly product. Reject malformed or unrepresentable fields.

For failed v2 controls use a diagnostic ledger only. Bind an independently
replayed faithful trace to input, case, day and exact widened f32
direction, retain raw bits and text. Admit an exception to the ledger
only for the predeclared wind signatures and otherwise valid data.
Never pass a rejected file to scoring or Forest.

## a4e_quality_disclosure_v1

The operator changed interpretation after the paired experiment. Every
A4e delivery carries a private quality.json and readable QUALITY.md.
They identify the method, station and parent, seed, text and study
digests, units, scope, evidence and caveats. Report all twelve monthly
targets, signed departures, absolute errors and paired MAE changes
including the effect of printed forcing. Report support, traces, bounds,
humidity behavior, warnings and protected identity. Show the downstream
contrasts by hill and hydrology. For the core, provide a machine-readable
per-case record and group summaries, including rejected cases, replicate
counts, absolute errors and changes, weather structure, seasonal events,
tails and source limitations. Null means unavailable. Label forced means.

No quality cutoff, grade, winner, composite or count of threshold
passes determines use. Describe where accuracy changes and the evidence
each claim lacks. Keep the frozen A4d tolerance calculations as a
separate historical comparison only. An unreadable artifact, mutated
storm, unsupported draw or invalid physical reconstruction still precludes
delivery. Reproducibility, admissibility for a particular consumer and
observational evidence answer different questions.

The a4e_dew_v1 sensitivity uses the a4e_center_v1 depression on parent
temperatures, recomputing both endpoint states. Its only altered text
weather field is TD. All study Parquet files are private. The daily text
projection cannot deliver a time-varying humidity pair.
