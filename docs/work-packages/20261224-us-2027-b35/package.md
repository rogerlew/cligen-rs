# B3.5 · Omit gridMET only from rain after rain

Status: SCAFFOLDED · 2026-12-24 · Development experiment

The operator requested the bounded [B3.4 follow-up](../20261224-us-2027-b34/artifacts/results.md).
Use the [frozen design](artifacts/design.md) and [B3 safeguards](../../specifications/SPEC-US-2027-B3.md).
Branch research/us-2027-b35 from 6596b4c. Main 329953b still lacks the
parent packages. Push only the topic branch.

1. Replay calendar and missingness preflight, freeze the one change.
2. Test the algebra. Score both thresholds against fixed development
   gauges, check expected precipitation, replay and document results.
3. Update the notebook and decision log, verify previews and release
   integrity, run repository gates and reconcile roadmap and catalog.

Ran [preflight](artifacts/preflight.json) before scoring. Matched the
B3.4 receipt. Keep native date labels on the proleptic Gregorian axis,
1991-01-01 through 2020-12-31, 10,958 days. The A10 Daymet profile
retains February 29 and omits eight leap December 31 dates, leaving
10,950 labels and 10,942 adjacent pairs. Leap, missing-day and window
boundary fixtures passed. Require complete linked gauge and native grid
months before intersection. Only consecutive pairs count, assigned to
the second day. Keep existing ≥10 complete month instances, ≥30 wet
days, ≥30 pairs per prior state and positive wet-depth variance for
every input. Annual summaries require all twelve monthly estimates.
No raw data, reserved evidence, new station files or generator changes.
