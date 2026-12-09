# SPEC-A13-INDEPENDENT-MONTHLY-STATE

Status: research-only revision 1

Owning package:
`docs/work-packages/20261209-a13m1-independent-monthly-state/`

## Purpose

A13M1 tests whether the twelve monthly interannual temperature variances can
be transferred from station-compatible climatology without imposing the common
cross-month factor rejected by A11E16 and A13M0. This is a predictability audit,
not a generation profile.

## Roles, predictors, and target

Use the same role firewall, calendar, and station-compatible predictor vector
as A13M0: fit and select ridge penalty using only 1,200 candidate-fit objects,
then decide on 240 untouched fit-validation objects. Development and
confirmation data remain unopened.

For each object, form the same sampling-noise-corrected positive-semidefinite
12 by 12 monthly-temperature covariance. The target coefficients are its
twelve diagonal variances. Model `log(variance + 0.01 °C²)` with standardized
multi-output ridge regression using candidate penalties `0.1`, `1`, `10`, and
`100` and deterministic five-fold SHA-256 folds. Decode with `exp(value)-0.01`
and clip only negative roundoff to zero.

Zero, global-median, and regime-median monthly variances are comparators. The
oracle representation is the exact target diagonal with zero off-diagonal
covariance.

## Decision

`INDEPENDENT_MONTHLY_STATE_PREDICTABILITY_SUPPORTED` requires:

- oracle diagonal covariance median full-matrix RMSE at most `0.80` of zero;
- ridge median monthly-variance RMSE at most `0.95` of regime median;
- ridge mean monthly-variance RMSE at most `0.98` of regime median;
- ridge improves median monthly-variance RMSE in at least four of six regimes;
- candidate-fit hash-half prediction disagreement is at most `0.75` of the
  full-ridge held-out median monthly-variance error.

Passing authorizes only fresh-generation validation using independent monthly
persistent states. It does not authorize a station schema revision,
coefficient publication, confirmation, production, or defaults. Integrity
requirements are exact published source and dependencies, complete role and
calendar preflight, finite deterministic analysis, byte-identical replay,
confirmation=false, review, and repository gates.
