# B3.6 · Separate monthly precipitation and expected wet days

Status: EXECUTED-COMPLETE · 2026-12-24 · Development experiment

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

## Disposition

Keep B3.5 as the working development baseline. [B3.6](artifacts/results.md)
reduced monthly total MAE by 30.43% above zero and 34.01% at ≥1 mm.
At the latter threshold the mean amount on wet days was 0.98 mm too low
and its MAE rose 14.99%. The gain across all fields was 1.12%, below 2%.
Do not adopt B3.6. The alternate SD and skew diagnostic also failed.
Preserve both outcomes, signed biases and the original release links.

The [monthly breakdown](artifacts/by_month.json) is descriptive and
was added after scoring. Compared with B3.5, total MAE fell in all
twelve calendar months at both thresholds. B3.6 still overestimated
monthly depth on average in each month at both thresholds. At ≥1 mm
it also overestimated wet days and underestimated the conditional mean
in each month. Reused development samples cannot establish independent
accuracy. No implicit adjustment or threshold exception follows.

## Verification

Ran the [replay](artifacts/replay.md) on forest. The operator decision
and freeze 70412c8 preceded analysis b8c09a3 and notebook 240c726.

* Thirteen numerical tests passed across the related packages. Preflight
  and both aggregate reports reproduced byte for byte. Recomputed all
  targets from the two grid summaries. Independent block scoring and
  day-by-day iteration agreed with the primary aggregate and annual checks.
* Two public builds were identical. Public, staged and private checks
  covered 34, 36 and 2,801 assets respectively with 2,765 routes each.
  Both archives and original station comparisons matched the previous
  preview. See [staged hashes](artifacts/staged.sha256) and the
  [tree digest](artifacts/staged-tree.sha256).
* Chromium 147.0.7727.15 passed the two preview suites at 1,366 and 390
  pixels with automated axe checks. Exercised all investigations, both
  thresholds, month selection, signed and absolute errors, alternate
  moments, rounding and the worked example. Checked static links and
  visually inspected the monthly mobile tables.
* Ruff and formatting passed on 15 files. Rust formatting, Clippy with
  warnings denied and cargo test passed with 256 successes and 10
  ignored tests. No production Rust function changed.

Static review found main still lacks the dependency stack. Leave the
topic unmerged. The B6 hosting prerequisites are unchanged.
