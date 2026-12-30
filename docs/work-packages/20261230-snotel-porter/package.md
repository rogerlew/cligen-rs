# Porter Canyon precipitation reconciliation

Status IN PROGRESS · feat/ghcn · predecessor 83a90e7f · large numerical change requiring independent review.

## Target and preflight

Resolve the 997 disagreements between v2 daily forcing and daily PRCP::1 at 2170:NV:SNTL only. Preserve the full archive, grades and input lineage. This is retrospective control reconciliation. There is no new holdout or model selection claim. Keep the existing 652 station roster and all I7 factors.

Run [pre.sql](../../../research/ghcn-rs/snotel/climate/porter/pre.sql) against read-only v2 and the [seven source files](artifacts/awdb.sha256). The station covers 2015–2025 inclusive, fixed UTC−8, 4,018 complete local days including three leap days and 96,432 hours. Reproduce each of the 85,269 v2 direct values and grades under the old clock. Check both raw daily series, 4,016 accepted primary values and 997 disagreements to 1e-7 mm. Use V/C/E for precipitation and V/C for cumulative timing anchors. Never extend station support.

[Clock sweep](artifacts/clock.csv) compares complete days at seven offsets from the AWDB hourly label. At offset zero 744 of 747 wet secondary days agree, versus 679 at −1. Adopt interval starts for this station's PRCP only. This recovers one additional zero at the start. Agreement with PRCP::2 establishes empirical alignment, without identifying hardware. Even at offset zero only 2,529 of 3,520 comparable primary days match. A clock fix alone cannot resolve the source disagreement.

## Decision and gates

Use daily PRCP::1 as the common network control. Keep the original hourly values as evidence of timing. Scale excess down proportionally. Add a shortfall using PRISM and ERA5 on the P8 day boundary, with nondecreasing consistent cumulative gauge brackets where possible. Apply timing across the day since even complete direct records can be short. Preserve complete direct days with missing primary controls and leave days without direct data on the original reconstruction. Require conservation of every available control, intact raw readings, no hidden corrections, rebuilt rain statistics and zero changes outside the station. Publish a separate standalone DuckDB after independent review. Neither stream independently validates true catch or storm timing.

For observed rain months require 24 non-null direct observations per day on every calendar day. For assembled months require all 24 output hours each day. Full years require all 365 or 366 such days. Retain incomplete direct support separately. The normalized local axis [306816,403248) is AWDB period minus 87648 hours. Check the first hour, exclusive end, 72 leap hours, daily label agreement and missingness before running.
