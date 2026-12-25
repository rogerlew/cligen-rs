# B5 · Geographic transfer and paired climate simulations

Status: EXECUTED-COMPLETE · 2026-12-24 · Ran · Research only

## Objective and scope

Separate geographic station errors, generator departures from its own
inputs and variation across runs. Compare the existing US 2015 collection
with the private B4 archive. Keep B3.1, agreement v1 and generator behavior
fixed. No release, deployment, tuning, independent calibration, confirmation
access or change to A4d-STOCH.

## Authority and execution

Operator B5 dispatch in rogerlew/cligen-rs. Base 6f9f355 pending B4.
Push only research/us-2027-b5. Follow [protocol](../../specifications/SPEC-US-2027-B5.md)
and [living plan](../../exec-plans/20261224-us-2027-b5.md).
The [operator approved](artifacts/access.md) the 35 evaluation candidates
and exact replay after freeze a97a7c4. All calibration and reserved
confirmation records stayed sealed.

## Calendar and missingness preflight

Use [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md) and
[receipt](artifacts/preflight.json). Native label identity on Gregorian
[1991-01-01, 2021-01-01) gives 10,958 labels. Daymet official 365 v1
retains leap day, masks eight December 31 labels and expects 10,950
observations. Require every native date for a complete month or year.
Use linked finite GHCN masks and group-specific grid masks before joining.
No implied observation on a populated axis. Test both edges, leap removal,
lost transitions and provisional gridMET slices.

## Gates and exit

The [geographic test](artifacts/transfer.md) was mixed. B3.1 exceeded
the wet-day skew safeguard on all four comparisons. The [paired runs](artifacts/results.md)
and [review](artifacts/review.md) support B6 engineering only. Preserve
independent calibration and A4d-STOCH holds.

* Passed the preflight, 11 synthetic tests, Ruff, [access audit](artifacts/reads.json)
  and [replay](artifacts/replay.md). All 32,076 runs completed. All 336
  repeated runs matched, including the unchanged station control.
* Passed `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test` (256 passed, 10 ignored, zero failed). No production
  functions changed. The GitHub check awaits a B5-only PR after B4 lands.
