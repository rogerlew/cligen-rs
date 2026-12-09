# SPEC-A11-TRANSFERRED-AR1-FRESH-BURN-VALIDATION

Status: research-only revision 1

Owning package:
`docs/work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/`

## Purpose and boundary

A11E15 prospectively tests A11E14's selected regime-median AR(1) persistence
law on fresh faithful burns and fresh thermal innovations. It retains the
A11E10 development-only station-loading procedure, so a passing result
validates persistence transfer only. It does not establish a transferable
loading law or a deployable model. Confirmation and production remain sealed.

## Fresh identities

Use the frozen 20 development stations and sixteen-year Daymet target with
four ordered cohorts of eight faithful burn identifiers. All 32 identifiers
must be unique and disjoint from A11E8 and A11E10. Thermal innovations use the
A11E8 SplitMix64/Box-Muller algorithm with the new domain, including terminal
NUL, `cligen-rs/a11e15/transferred-ar1-state-v1\0`, station ID, candidate
model ID, cohort root seed, and candidate index.

## Candidate law

Authenticate A11E14's `REGIME_PHI_TRANSFER_SUPPORTED` decision and exact
regime medians. Load development regimes from the SPEC-A10-CORPUS authority;
target annual observations must not enter persistence fitting. For each
station, fit the A11E10 rank-one loading from observed monthly temperature
covariance minus the mean covariance of all 32 fresh faithful streams before
constructing or scoring candidates.

Transform each independent innovation sequence with A11E13's AR(1) recursion
using its station regime median, center and sample-normalize the 16 states,
then apply A11E9 exact zero-sum tenths balancing. Add each monthly delta to
Tmax, Tmin, and dewpoint; the monthly-mean representation is scoring-exact.

## Data preflight

Use `daymet_official_365_v1` and `daymet_mask_normalized_month_v1` under
SPEC-A10-CORPUS. Require 20 development objects, 5,844 axis rows, 5,840
observed rows, four expected masked dates, mask-based eligibility, and no
confirmation access before generation.

## Decision

Apply A11E13's six-metric component gates to all 640 pairs: annual-temperature
dispersion error ratio at most `0.90`; every other registered temperature
ratio at most `1.05`; at least one third of pairs improve annual dispersion;
and no station median annual-error ratio above `1.25`.

Each 160-pair cohort must independently satisfy the annual, noninferiority,
and improvement gates. A full pass yields
`TRANSFERRED_AR1_FRESH_BURN_VALIDATED`; otherwise
`TRANSFERRED_AR1_FRESH_BURN_REJECTED`. Validation authorizes only a separately
specified loading-parameterization decision. It does not authorize
confirmation, public integration, production, or a default change.

## Replay and provenance

Exact-source execution publishes an authenticated compact bundle containing
fresh faithful monthly matrices, observations, fresh loading fits, regime
assignments, transferred phi values, and state identities. Replay must
reconstruct preflight, loading, evidence, and decision artifacts
byte-identically.
