# SPEC-A13-STATION-AVAILABLE-PREDICTORS

Status: research-only revision 1

Owning package:
`docs/work-packages/20261209-a13m2-station-available-predictors/`

## Purpose

A13M2 determines whether A13M1's independent monthly interannual temperature
variances remain transferable using only predictors that can be populated for
every legacy U.S. CLIGEN station.

## Frozen correction

Retain A13M1's roles, targets, log-variance transform, ridge penalties, folds,
comparators, metrics, and gates exactly. Change only the predictor surface.
Use:

- latitude and longitude;
- the day-weighted annual level and first two cyclic-harmonic projections of
  monthly mean temperature; and
- the six authenticated climate-regime indicators.

For research objects, monthly mean temperature is the 1980--2009 Daymet
climatology already used in A13M1. For later station materialization, it maps
to `(maximum_mean + minimum_mean) / 2` after Fahrenheit-to-Celsius conversion,
or to an explicitly registered localized normal. Daily dispersion,
persistence, target covariance, station ID, and generated outcomes are not
predictors.

## Decision and integrity

Apply A13M1's exact five gates and thresholds. A pass authorizes a separate
fresh-generation package using the reduced predictor model. It does not
authorize schema revision, coefficient publication, confirmation, production,
or defaults.

Require exact published source and dependencies, complete fit-only calendar
preflight, deterministic finite analysis, byte-identical replay,
development=false, confirmation=false, review, and repository gates.
