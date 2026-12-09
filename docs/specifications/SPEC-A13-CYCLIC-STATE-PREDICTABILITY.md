# SPEC-A13-CYCLIC-STATE-PREDICTABILITY

Status: research-only revision 1

Owning package:
`docs/work-packages/20261209-a13m0-cyclic-state-predictability/`

## Purpose

A13 tests whether a small, transferable cyclic temperature-state covariance
can be inferred from fields already available in a station parameter document.
It is a new lineage after A11E16 retired the station-specific rank-one thermal
loading. It does not reopen that retired loading law.

## Roles and data firewall

Fit models only on the 1,200 authenticated `candidate_fit` Daymet objects from
1980--2009. Choose the ridge penalty only by deterministic five-fold validation
inside that role. Make the scientific decision on the 240 untouched
`fit_validation` objects. Development and confirmation objects are not read.

The calendar and missingness contract is `daymet_official_365_v1` normalized
under SPEC-A10-CORPUS. Every object must have 10,958 axis rows, 10,950 observed
rows, and the registered eight-date mask.

## Cyclic state representation

Use the first two annual Fourier harmonics evaluated at month midpoints. Remove
their day-weighted annual means, then apply deterministic QR orthonormalization.
Project the sampling-noise-corrected 12 by 12 monthly-temperature covariance
into this four-dimensional basis. Retain the largest two nonnegative latent
eigenvalues. The resulting covariance has two cyclic factors and an exact
day-weighted zero-mean monthly loading surface.

## Station-compatible predictors

Predictors are restricted to fields that can be represented by the typed
station model:

- latitude and longitude;
- authenticated climate regime;
- annual level plus four cyclic projections of monthly mean temperature;
- annual level plus four cyclic projections of monthly daily-temperature
  dispersion; and
- annual level plus four cyclic projections of monthly temperature
  persistence.

No observed covariance, target-period annual state, station identifier,
nearest-neighbor outcome, or generated result enters prediction.

Fit one standardized multi-output ridge regression to the ten unique entries
of the symmetric four-dimensional latent covariance. Candidate penalties are
`0.1`, `1`, `10`, and `100`; deterministic SHA-256 folds choose the lowest
candidate-fit covariance RMSE, with the larger penalty winning an exact tie.
Predicted latent covariances are symmetrized, projected to positive
semidefinite rank two, and mapped back to twelve months.

## Comparators and decision

Compare the covariate ridge estimator with zero, global-median, and
regime-median cyclic covariances. All errors are measured against each held-out
object's sampling-noise-corrected positive-semidefinite monthly covariance.

`CYCLIC_STATE_PREDICTABILITY_SUPPORTED` requires all of:

- the held-out oracle rank-two cyclic representation has median covariance
  RMSE at most `0.80` of zero;
- ridge median RMSE is at most `0.95` of regime-median RMSE;
- ridge mean RMSE is at most `0.98` of regime-median RMSE;
- ridge improves the regime-median median RMSE in at least four of six regimes;
- independently fitted candidate-fit hash halves disagree by no more than
  `0.75` of the full-ridge held-out median error.

Failure closes this autonomous cyclic-state transfer strategy. Passing
authorizes only a separate fresh-generation package. It does not authorize a
station schema revision, coefficient publication, confirmation access,
production integration, or a default change.

## Integrity

Published exact source, dependency hashes, role/calendar preflight, complete
1,200/240 objects, finite features and targets, deterministic folds and linear
algebra, byte-identical replay, confirmation=false, review, and repository
gates are mandatory. Integrity failure is a HOLD.
