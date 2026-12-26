# A4e-STOCH · Climate quality disclosures and Blackwood sensitivity

EXECUTED-COMPLETE · research use only · 2026-12-25 · A4e-X1 · Mixed

## Objective and authority

Can contemporary conditional climates retain storms and station normals
and supply usable moisture to WEPP-Forest? Follow ADRs 1 and 2,
[SPEC-A4E](../../specifications/SPEC-A4E.md) and the [freeze](artifacts/freeze.md).
Keep the historical A4d hold, fixed provisional B3.8 files, grades,
public interfaces, preview, Forest repository and defaults unchanged.

## Plan and gates

The [living plan](../../exec-plans/20261225-a4e.md) coordinates private
preflight, replay, attribution, conditioning, Forest and verification.
Codex executes locally in cligen-rs on integration/us-2027-research,
base 81544d3fa254eb64a5feda97e6d7d37abc0c81a8. No push target.
Large numerical and stochastic research changes require independent
design and final review. Run fmt, Clippy with warnings denied, tests,
synthetic rejection, provenance, two executions, independent scoring and
readback. No production changes. A failure retains the affected hold.

## Data calendar and missingness preflight

See [protocol](artifacts/freeze.md) for expected counts and eligibility.
Seal actual counts before fit. Keep all weather and run decks private.

[PRISM](artifacts/admission.json) and [KMWS](artifacts/hourly.json)
preflight complete. The [screen](artifacts/screen.json) supports one
exposed comparison. Inventory exceeded the pinned S3 object by 24
reports in April 2008. Mask by actual available observations. Preserve
the mismatch and require that exact discrepancy on replay. Both passes
agree, with 585 complete UTC days and no complete month. No infill.
PRISM has 10958 supplied values per field and 4/10/0/1 reversed VPD
pairs excluded per X1. A4b fixtures, solar/pressure vectors and A4d
inputs.json reproduced. Point weather reads were limited to the archived
A4d GHCN-D windows and the amended KMWS comparison.

## Independent review before simulation

science, numerics and consumer reviewed a85f515. No numerics or
consumer blocker. science required explicit KMWS authority in the
protocol, cleared at e16e629 after checking identity and exposure.
science prepared metadata and hourly scripts. Author reviewed, executed
and pinned the inventory deviation. Added Tahoe retained-field checks.

## Disposition

[Results](artifacts/results.md) · [Run and verify](artifacts/replay.md) ·
[Independent review and gates](artifacts/review.md)

The operator directed quality disclosure after simulation. Each climate
carries monthly errors, changes from its control, support and limitations.
Retain the prospective tolerance calculations only for historical context.
The original A4d HOLD stands. No profile promotion.

| Question | Decision for researchers |
|---|---|
| Station fidelity | Report departures on each forcing. Center improved 11 of 12 site–field medians over refit. The current controls tracked station means more closely. Balance imposed means by construction. |
| Wind domain | Inherited legacy CLIGEN rounding near north. The operator considers the modeling risk negligible. Strict v2 rejected four of 36 core parents and a separate Tahoe burn-zero case. Preserve those counts and traces. No wind change planned. |
| Physical humidity | Withhold native deficit reconstructions with nonpositive endpoint pressure. Center provides ordered assumed states. It misses exact saturation and leaves hourly timing unknown. |
| Empirical support | Describe the pilot and exposed reference comparisons. Grid persistence improved and humidity results varied. Sparse KMWS coverage cannot establish independent phase skill. |
| WEPP-Forest | Six Tahoe files are runnable for sensitivity studies. Only the controls have v2 companions. Forest reads printed scalar dew for partition and melt. No validation of hourly forcing or watershed performance. |

Next, define the receiving-hour vapor pressure contract with the Forest
owner before using variable humidity. Independent local phase evaluation
needs coincident weather and direct phase measurements with documented
exposure. These decisions are outside this private experiment.
