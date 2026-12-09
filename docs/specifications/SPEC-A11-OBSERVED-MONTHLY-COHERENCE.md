# SPEC-A11-OBSERVED-MONTHLY-COHERENCE

Status: research-only revision 1

## Purpose

This specification characterizes the distribution and sampling uncertainty of
observed monthly-temperature coherence before treating A11E16's cross-month
correlation regression as a physical failure. The development target is a
16-year Daymet single-pixel history located at each station, not a direct or
noise-free observation of a stationary station climate.

This is a diagnostic specification. It does not relax an existing gate,
authorize a new loading estimator, reopen confirmation, or authorize a public
generation profile or production change.

## Data roles and calendar

The analysis uses only the authenticated A10/A11E observed roles:

- 1,200 `candidate_fit` objects and 240 `fit_validation` objects, each covering
  1980--2009 on the `daymet_official_365_v1` calendar; and
- 20 `development` objects covering 2010--2025 on that same calendar.

Fit objects must contain 10,958 civil-axis dates, 10,950 observed rows, and the
eight masked leap-day-profile dates already frozen by A11E1. Development
objects must contain 5,844 civil-axis dates, 5,840 observed rows, and the four
corresponding masked dates. Month and year eligibility remains mask-based.
Confirmation access is false.

## Coherence estimands

For each year-by-12-month mean-temperature matrix, subtracting a separate
monthly mean is implicit in Pearson correlation. Monthly coherence is the
vector of 66 off-diagonal Pearson correlations. Constant inputs use the
inherited safe-correlation value zero.

The distribution report includes:

1. pooled coefficient quantiles;
2. per-object mean and median off-diagonal correlation;
3. the leading eigenvalue fraction of the 12-by-12 correlation matrix;
4. mean correlation by circular calendar separation, one through six months;
5. deterministic early/late split RMSE between correlation vectors; and
6. development-station percentiles and distances relative to the matching
   candidate-fit regime distribution.

Fit objects use 1980--1994 versus 1995--2009 for the split. Development
objects use 2010--2017 versus 2018--2025. Split disagreement combines sampling
uncertainty and real historical nonstationarity; it is not labeled pure noise.
Development percentiles and regime distances use the 2,400 candidate-fit
15-year half histories as the primary record-length-matched reference. The
30-year fit distribution remains separately reported and is not used to call a
16-year development history an outlier.

## Development-proxy sensitivity

Each 16-year development history receives 1,000 deterministic circular
moving-block resamples with five-year blocks. A station's resampled target is
shared by every generated stream for that station. The analysis reconstructs
the frozen A11E15 target-fitted candidate and A11E16 transferred-loading
candidate and compares both with faithful over all 640 paired streams.

For each resample, aggregate cross-month correlation RMSE is the median over
the 640 streams. Candidate-to-faithful ratios form a sensitivity distribution,
not an asymptotic confidence interval. A11E16 is classified as:

- `COHERENCE_PENALTY_RESAMPLING_ROBUST` when the 2.5th ratio percentile is
  greater than 1;
- `COHERENCE_GAIN_RESAMPLING_ROBUST` when the 97.5th percentile is less than
  1; or
- `COHERENCE_RANKING_PROXY_SENSITIVE` otherwise.

The target-fitted A11E15 reconstruction is reported as an overfit-aware
reference, not an out-of-sample loading result.

## Tradeoff diagnostic

For every A11E16 stream, annual-dispersion gain is faithful error minus
candidate error, while coherence penalty is candidate error minus faithful
error. Report their association across all streams, after within-station
centering, and across the 20 station medians. A station bootstrap supplies a
2.5--97.5% sensitivity envelope for the station-median Spearman correlation.
An envelope wholly above or below zero is called a resolved positive or
negative association; otherwise the association is unresolved. Association
does not establish a causal or unavoidable model tradeoff.

## Integrity and disposition

The authenticated object counts and calendars, finite 66-element vectors,
complete 640-stream reconstruction, agreement with frozen A11E15/A11E16
unresampled metrics, deterministic resampling, exact published source,
byte-identical replay, and confirmation=false are mandatory.

The package closes with the resampling classification and tradeoff diagnostic.
No result alone authorizes a successor model, relaxed coherence gate,
confirmation, production integration, or default change.
