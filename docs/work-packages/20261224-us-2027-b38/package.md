# B3.8 · Estimate wet-day frequency and persistence together

Status: SCAFFOLDED · 2026-12-24

The operator requested a joint occurrence test following [B3.7](../20261224-us-2027-b37/artifacts/results.md).
Retain the B3.6 monthly depth methodology and B3.5 development baseline.
Use [B3 safeguards](../../specifications/SPEC-US-2027-B3.md). Work on
research/us-2027-b38 from 84c1bed. Main 329953b lacks the dependency
stack. Push only to the topic. No catalog, release, agreement cutoff,
production behavior or generator change.

1. Freeze the [joint test](artifacts/design.md) after calendar preflight.
2. Validate the equations, separate training and scoring geographically,
   reproduce both thresholds and compare monthly and annual behavior.
3. Publish the results in the notebook and decision log. Check previous
   pages, release identities, site builds, repository gates and roadmap.

Ran the [calendar preflight](artifacts/preflight.json) before fitting.
The receipt matches B3.7. Native date labels on the proleptic Gregorian
1991–2020 axis give 10,958 days. A10 Daymet retains February 29 and
omits eight leap December 31 dates (10,950 labels, 10,942 adjacent
pairs). Leap, gap and boundary fixtures passed. Require complete linked
gauge and native grid months before intersection. Consecutive pairs
belong to their second day. Use the exact B3 masks, ≥10 calendar-month
instances, ≥30 wet days, positive wet variance and ≥30 pairs per
previous state in each series. Require all twelve months for annual
summaries. Use only the two pinned fit summaries.
