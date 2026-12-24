# B3.6 · Separate monthly precipitation and expected wet days

Status: SCAFFOLDED · 2026-12-24 · Development experiment

## Operator decision

The operator approved promoting B3.5 and requested a separate estimate
of total precipitation without Daymet. Adopt B3.5 as the provisional
development baseline, including its rain probabilities. This decision
supersedes the development choice in decision 11. It leaves the
[original gate](../20261224-us-2027-b35/artifacts/results.md) intact.
The ≥1 mm improvement was 1.916% against 2% required. B3.1 remains
the reference for released station comparisons and grade cutoffs.
No archive replacement, production default or independent accuracy claim.

## Plan

1. Freeze the [monthly calculation](artifacts/design.md) and fixtures
   on research/us-2027-b36 from 9402cbc. Main 329953b lacks the stack.
2. Reproduce the B3.5 baseline, test the new conditional means, and
   verify expected wet days and depth analytically across months.
3. Add an interactive investigation and chronological decisions. Check
   existing links and snapshots, reproducibility and repository gates.
   Push only the topic branch.

Ran the [B3 calendar check](artifacts/preflight.json) before analysis.
Matched B3.5 byte for byte. The 1991–2020 proleptic Gregorian axis
uses native date labels, 10,958 days. Daymet retains February 29 and
omits eight leap December 31 dates, leaving 10,950 labels and 10,942
adjacent pairs. Leap, gap and window boundary fixtures passed. Require
complete native grid and linked gauge months before intersecting dates,
actual adjacent pairs assigned to the second day, at least ten complete
instances of a calendar month, positive wet variance, ≥30 wet days and
≥30 pairs per antecedent state in every series. Annual summaries require
all twelve monthly estimates. Retain all B3 masks and eligibility.
