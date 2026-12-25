# Single-source climate estimates

In progress · fix/us-2027-single-source · 25 December 2026

Audit precipitation eligibility and correct the agreement display of the current
1996–2025 B3.8 estimate. Preserve the published snapshots, source values,
fixed thresholds, original screening evidence and generator behavior.
Keep reserved point observations sealed. Validate the 10,958 Gregorian
days and 10,950 native Daymet dates, keeping leap days and omitting
eight leap-year December 31 dates. Require complete native months and
24 years of support. Run calendar, leap, edge and gap tests before reads.

## Dew-point investigation before grading

Recover the complete native 1996–2025 series for each estimator. Expect
10,958 Gregorian gridMET and PRISM dates per field and 10,950 Daymet
labels per sampled location. Record valid counts separately. Preserve
early and provisional gridMET dates with their status for the full-series
investigation and compare with the permanent-only mask. Calculate each
estimator on its own complete months and compare with a matched-date
sensitivity. Keep valid dew points above daily minimum temperature.
GHCN comparisons use only linked, QC-passing measurements in the original
development partition, limited to documented dates. No reserved data reads.

The [dew-point results](artifacts/dew.md) cover all three products and
two gridMET methods. The [acquisition and replay](artifacts/acquisition.md)
reproduced all daily input digests and station summaries on the second
analysis. All 30 years of gridMET specific humidity and Daymet vapor
pressure are available in their respective domains. Use specific humidity
for the gridMET estimate. This choice reflects the development comparison,
without independent calibration.
