# SPEC-A11-REGIME-LOADING-TRANSFER

Status: research-only revision 1

Owning package:
`docs/work-packages/20261208-a11e16-regime-loading-transfer/`

## Purpose and role firewall

A11E16 tests whether A11E15's development-fitted 12-month thermal loading can
be replaced by one regime loading fit exclusively from the 1,200 authenticated
`candidate_fit` Daymet objects. The 20 development objects and A11E15 fresh
grid are evaluation-only. Confirmation remains sealed.

This is a new parameter-transfer hypothesis, not a normalization of the
retired IID law and not a reinterpretation of A11E12. No regression, nearest
neighbors, station deletion, target normals, or outcome-tuned fallback enters
fitting.

## Frozen estimator

For each candidate-fit object, compute the sample covariance of its 30 annual
monthly mean-air-temperature vectors. Estimate each month’s independent
monthly-mean sampling variance as the chronological mean of
`daily_temperature_sd² / observed_days`; subtract these twelve values from the
covariance diagonal and symmetrize.

Within each authenticated observed-corpus regime, take the elementwise median
of the 200 residual covariance matrices, symmetrize again, and extract the
unique leading eigenpair. Orient its eigenvector to positive sum using A11E8’s
tie rule and multiply it by the square root of the nonnegative leading
eigenvalue. A nonpositive leading eigenvalue yields the zero loading; an
ambiguous positive eigenpair or nonfinite value fails closed.

## Stability and evaluation

Assign candidate-fit objects to deterministic SHA-256 point-ID halves. For
each regime, refit the loading in each half and require the maximum absolute
monthly difference between half loadings to be at most `0.25 °C`.

Evaluate the frozen regime loadings on all 640 A11E15 fresh identities using
A11E14’s already transferred regime phi, A11E13’s AR(1) recursion, and A11E9’s
exact zero-sum tenths rule. Development target-fitted loadings are used only to
measure loading MAE. Require regime-loading MAE to be strictly below the
zero-loading baseline and apply all unchanged A11E15 overall, station, and
four-cohort gates.

## Disposition

Pass all fit, stability, and downstream gates to close
`REGIME_LOADING_TRANSFER_SUPPORTED`; otherwise close
`LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN`. Support authorizes only a new
fresh-burn validation of the fully transferred phi-plus-loading law. It does
not authorize confirmation, public integration, production, or defaults.

## Calendar, provenance, and replay

Authenticate the SPEC-A10-CORPUS candidate-fit calendar before analysis: 1,200
objects at 10,958 axis / 10,950 observed rows, exactly 200 objects per regime,
mask-based eligibility, and confirmation=false. Evidence, loading fit, and
decision must replay byte-identically from exact published source.
