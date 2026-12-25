# Remove the period difference from updated agreement

In progress · 24 December 2026. Start at 9a58e21 on
research/us-2027-period-fix, the requested notebook before the
selection redesign. The notebook stack is absent from main 329953b.

Check az027716.par October tmax (B instead of F) and nv267192.par
July (E retained). Use the B3.10 preflight before grid reads. The
1996–2025 Gregorian window has 10,958 labels, 10,950 for native Daymet
with leap Dec 31 omitted and leap days retained. Require complete
native months, intersect masks and preserve 24-year and precipitation
sample checks. No point reads or new fitting. Require exact equality of
all parameter values, support, files and comparisons. Use the original
agreement thresholds, elevation override and D ratio. Preserve the older
period as the published comparison.

## Reproduction

Use the [station chart environment](../20261224-us-2027-station-charts/artifacts/replay.md)
and its two pinned preflights. Keep original inputs and outputs separate.
Run from the repository root with the same interpreter and variables.

```bash
set -eo pipefail
f=docs/work-packages/20261224-us-2027-period-fix/artifacts
y=$(mktemp -d "$u/grades.XXXXXXXX")
"$py" "$t/model.py" update "$y/original"
"$py" "$t/model.py" agreement "$y/science"
for run in original science; do "$py" "$t/grades.py" "$y/$run"; done
for file in parameters.parquet grid_reads.json native.npy revision.csv; do
    cmp "$y/original/$file" "$u/run1/science/$file"
done
for file in grid_reads.json native.npy; do
    cmp "$y/original/$file" "$y/science/$file"
done
cmp "$f/revision.csv" "$y/science/revision.csv"
"$py" "$f/check.py" "$y" | cmp - "$f/check.txt"
```

[Paired results](artifacts/check.txt) show 1,266 station grades and
112,733 monthly grades improved, with none worse. All parameter values
and masks match. At Seligman the score fell from 1.125043 to 0.369579.
The B3 screen stays C and the monthly letter becomes B. The station
has 15 severe flags instead of 20. Agreement v1 scales and boundaries
stay fixed. Missing split evidence still triggers the prior screening
caution. With one source, a zero terrain effect alone can give a low
score and cannot demonstrate agreement. Comparisons with earlier scores
include a change of method and cannot establish an accuracy gain.
