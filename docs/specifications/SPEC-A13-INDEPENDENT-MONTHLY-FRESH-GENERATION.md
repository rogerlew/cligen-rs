# SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION

Status: research-only revision 1

Owning package:
`docs/work-packages/20261209-a13m3-independent-monthly-fresh-generation/`

## Purpose

Test A13M2's station-available monthly interannual variance model on fresh
faithful CLIGEN sequences before any station schema or coefficient rollout.

## Candidate

Fit the exact A13M2 ridge on candidate-fit objects. For each development
station, derive latitude, longitude, and monthly mean temperature from its
hash-authenticated legacy `.par` file; combine those with its frozen regime to
predict twelve nonnegative interannual variances.

For each month, draw an independent sixteen-year innovation stream from the
frozen SHA-256 seed domain. Apply A11E14's transferred regime AR(1) persistence
to every monthly stream, center and sample-normalize it, scale by the predicted
monthly standard deviation, and render tenths with an exact zero-sum correction
within each month. Add the result only to faithful monthly mean temperature;
precipitation and all faithful daily generation remain the paired control.

## Grid and gates

Use 20 development stations, 32 new burns in four eight-member cohorts, and
new independent-month seeds. Require complete identity and calendar preflight,
exact monthly zero-sum tenths, and the A11E15 metric gates:

- annual-temperature dispersion ratio at most `0.90`;
- every other registered metric ratio at most `1.05`;
- at least one third of pairs improve annual dispersion;
- every station annual-dispersion ratio at most `1.25`;
- every cohort passes.

Additionally every climate regime must pass the same metric noninferiority and
annual-improvement-fraction gates with a `1.25` regime annual-dispersion bound.

A pass authorizes a separate station-model/schema and all-station coefficient
materialization package. It does not itself authorize confirmation,
production, or a default change. Exact source, dependencies, station bytes,
replay, review, repository gates, and confirmation=false are mandatory.
