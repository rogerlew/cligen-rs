# B5 · Geographic transfer and paired climate simulations

Status: SCAFFOLDED · 2026-12-24 · Research only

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
Freeze and review before scoring. Require separate operator approval for
evaluation and keep all other withheld records sealed.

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

Verify selectors, digests, receipts, synthetic fixtures, unchanged-input
parity, exact replay and independent review. Run cargo fmt --check,
cargo clippy --all-targets -- -D warnings and cargo test. Report unsupported
cells and failed runs. Missing authority leaves transfer pending.
