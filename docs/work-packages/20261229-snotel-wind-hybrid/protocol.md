# N2/N4 limited-history experiment

Start at `7f92ee6`. This is a development experiment on the original 77 paired sites. Leave the [independent validation](../20261229-snotel-wind-validation/package.md) targets retired. Test the following fixed alternatives on fresh gaps through 2018, outside the original pilot. Rebuild and retain the prior development masks. Keep the archive read-only.

## Paired questions

For each selected gap use the same withheld wind, the same peers, and the nearest observed vector immediately either side. Simulate 0, 6, 24, 72, 168, 720, 2160 and 8760 usable prior hours for N2 regression. Count visible vectors strictly before the left endpoint, in time order, skipping missing and masked readings. Require enough history for all eight tests. Zero means the regression uses only ERA5. Endpoints remain visible. This simulates limited calibration history on established sites, separate from genuinely uninstrumented sites, where N4 remains the only applicable candidate.

Use the original seeded calendar sampler with complete paired local days, visible anchors and gaps of 1, 2, 5, 12, 23, 24 and one of 72, 168 or 720 hours per station-year where possible. Mask both channels and grades everywhere before fitting. Peers may supply only visible contemporaneous winds. Keep development sites with no eligible new targets available as donors. Exclude self. No direction-only evaluation. Treat the last third of sites by deterministic hash within Alaska and the contiguous states as a separate check. Use all eligible peers in both groups, with both groups' answers hidden.

## Candidates

Use the [development N2 and N4](../20261229-snotel-wind/package.md) as controls. Keep N2 regression and endpoint weights and N4 peer rules fixed.

- N5 uses N2 throughout gaps up to 24 hours and N4 throughout longer gaps.
- N6 uses N2 within 12 hours of an endpoint and N4 for the remainder.
- N7 blends the N2 regression background with N4 before applying the N2 residual bridge. Weight N4 by 72 / (72 + prior hours), reusing the station regression penalty. Blend scalar speed and each component, then derive the bearing. Use the same background rule at the two endpoints.

## Selection and replication

Freeze labels separately, with only prediction, input and mask digests tracked. Commit the forecast code, receipts, scoring rules and this protocol before any score. First open only the selection group. Use verified pairs including calm and require complete predictions. Average speed MAE and horizontal vector RMSE equally by station. At a given history level a hybrid must strictly improve both metrics over **both** controls before rounding.

For each candidate take the consecutive passing levels beginning at zero. Choose the longest such sequence. Break ties by the lowest mean sum of the two error ratios to the better control for each metric across those levels, then lower candidate number. If none qualifies, retain the controls. Commit the selection before opening the check group. Evaluate the same comparisons there. Require every selected level to pass for the full recommendation. Report the zero-history result separately even if a longer sequence fails. Do not search the check scores for a different rule. No interpolation of the cutoff between measured history levels.

Also report hour-weighted speed and vector error, bias, moving-wind angle and coverage, errors over 5 m/s, duration, peer availability, regional differences, station wins, strong winds at or above 8 m/s and sensitivity to the existing wind warnings. Review flags may be joined after forecasting for diagnostics only. No quality exclusions in the primary result. No production policy change.
