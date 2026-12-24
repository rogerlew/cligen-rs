# B5-1 evaluation access

2026-12-24 UTC, after freeze a97a7c4 and independent protocol review.
The operator explicitly approved the [35-candidate scope and exact replay](scope.json)
in the B5 session. Approval covers GHCN precipitation, daily highs and lows,
mean dew point, date and linkage masks and corresponding grid inputs.
Only those projected fields may be decoded from the digest-verified objects.
The private approval receipt is a local record of this decision. A public
scope description alone never authorizes access. No calibration or reserved
confirmation reads. No tuning or future reuse.

## Reconciliation

[Receipt](reads.json) binds the 2,673 legacy files by B1 digest and the
35 GHCN plus 105 grid objects by the B12 normalized manifest. It records
per-pass unique allowlisted counts. For each transfer attempt the same
426 entries describe 143 attempted reads and their verifications (including
the manifest and two archive files), plus 140 field projections. Before
scoring, the first process stopped during an inefficient archive join.
A retry failed an additional equality check on first-day transitions.
Both private attempt logs match the two successful pass logs byte for
byte. The approval applied throughout. No new keys or fields were added.

The final check recomputes the archive from all eligible grid dates and
checks identical matched-month statistics when applicable. Equal current
month masks alone cannot imply equal transition statistics because the
previous month supplies the first antecedent day. A regression fixture
removes January 31 while holding February complete. The frozen transition
rule, denominators and decision criteria did not change.
