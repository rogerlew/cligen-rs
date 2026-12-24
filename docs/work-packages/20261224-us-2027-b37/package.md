# B3.7 · Estimate wet-day frequency separately from persistence

Status: SCAFFOLDED · 2026-12-24

The operator requested an independent estimate of wet-day frequency
with B3.6 monthly totals and B3.5 persistence. Use the [design](artifacts/design.md)
and the [B3 safeguards](../../specifications/SPEC-US-2027-B3.md). Compare
against the operator-selected B3.5 development baseline. Keep the B3.1
release comparison, grade boundaries and existing snapshots unchanged.
Branch research/us-2027-b37 from 52db550. Main 329953b lacks the
required stack. Push only the topic branch.

1. Freeze the frequency source and equations before calculating the new
   transitions. Verify synthetic feasibility and identity fixtures.
2. Score both thresholds on the fixed fit support. Verify probabilities,
   wet-day counts and depth before and after rounding and across months.
3. Record the result and decision in the notebook. Verify the previews,
   release identity and repository gates. Update the catalog and roadmap.

Ran the [calendar and missingness preflight](artifacts/preflight.json)
before scoring. Matched B3.6 byte for byte. Use native date labels on
the 1991–2020 proleptic Gregorian axis of 10,958 days. A10 Daymet has
10,950 labels and 10,942 adjacent pairs. Retain leap February 29 and
omit eight leap December 31 dates. Leap, boundary and gap tests passed.
Require complete native grid and linked gauge months before intersecting
dates. Assign consecutive pairs to the second day. Require ≥10 eligible
instances per calendar month, ≥30 wet days, ≥30 pairs per prior state
and positive wet variance per series. Retain every B3 mask. Only sites
with all twelve estimates enter annual diagnostics.
