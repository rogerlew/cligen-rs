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
