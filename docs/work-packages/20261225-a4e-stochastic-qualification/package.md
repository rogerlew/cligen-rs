# A4e-STOCH · Station qualification and Blackwood sensitivity

ACTIVE · 2026-12-25 · A4e-X1 · Mixed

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
inputs.json reproduced. No other point reads.

## Independent review before simulation

science, numerics and consumer reviewed a85f515. No numerics or
consumer blocker. science required explicit KMWS authority in the
protocol, cleared at e16e629 after checking identity and exposure.
science prepared metadata and hourly scripts. Author reviewed, executed
and pinned the inventory deviation. Added Tahoe retained-field checks.
