# Precipitation support in dry months

EXECUTED-COMPLETE · 25 December 2026 · research/us-2027-positive-events

The operator rejected the event count cutoff across the current US
collection. Build on c994457, the deployed notebook stack absent from
main 329953b. Preserve the 2015 files, the four frozen releases and
the generator. Use the existing B3.8 formulas and weights throughout
the 1996–2025 collection. No station list or geographic exception may
determine eligibility. Check the six reported cases as regression tests.

Use the pinned B3 and B3.10 preflights before reading grids. Use 10,958
Gregorian days, 10,950 Daymet labels including leap days and omitting
leap Dec 31. Require complete native field-months before intersection,
no pairs across gaps and at least 24 complete years. Use only grids,
legacy files and published metadata. No point reads or fitting.

Verify coverage against the previous release, all file differences,
precipitation totals after rounding, six reported cases, regional and
website readback, exact replay, generator sensitivity, browser and repo gates.

## Result

[2027.b6.4](artifacts/releases.json) is the provisional 1996–2025
default on the private preview. The old rule checked three separate
counts for every grid before pooling. It discarded dry months even
where the pooled estimate was defined. [The new rule](../../specifications/SPEC-US-2027-B6.md#positive-precipitation-events--2027b64)
uses the same monthly depth target and odds corrections. It uses
existing outputs for every previously supported month and recomputes
all retained months meeting calendar and source coverage. The pinned
input is the 2027.b6.3 replay with the period penalty removed.

| Current-window result | Previous | New |
|---|---:|---:|
| Months with estimated precipitation | 30,758 | 31,401 |
| Stations with 12 precipitation estimates | 2,409 | 2,614 |
| Exported stations | 2,673 | 2,673 |
| Unresolved records | 92 | 92 |
| Stations paired across periods for regional comparison | 2,397 | 2,416 |

643 months changed at 208 stations in nine states. California contributed
542 months and Arizona 67. Three Julys (ca045118, ca048999, ca049001)
had no wet amounts in any source. Those keep historical values. The
remaining 672 historical precipitation months have no common coverage.
No historical station data were edited. All six flagged months now
use new estimates. Four were already estimated. Applying the rule
globally also changes Imperial in June from 0 to 0.12 mm.

| July monthly precipitation | Previous mm | New mm | Previous wet days | New wet days |
|---|---:|---:|---:|---:|
| Sonoma | 24.07 | 0.13 | 0.352 | 0.056 |
| Trona | 19.01 | 2.64 | 1.069 | 0.865 |
| Rye Patch Dam | 6.22 | 5.13 | 1.632 | 1.291 |

Values use the printed files and the stationary wet fraction. The
median absolute change was 1.07 mm and 0.20 wet days. The 95th
percentile absolute depth change was 4.70 mm. Of the 643 months, 530
now average under 5 mm and 406 averaged under 5 mm in both versions.
Across the same 2,673 files the annual mean fell 0.30 mm and 0.052 wet
days. The [period comparison](artifacts/windows.json) now includes
19 more stations, so changes in its national means also reflect sample
composition. The largest rounding difference from the PRISM and
gridMET depth target on all estimated months was 0.066 mm.

## Limitations and checks

Wet amounts enter the existing weighted moments. Dry days remain in
the denominator. In four months gridMET provided the only wet
predecessors. In five months a single amount gave a zero empirical SD
and we encoded skew as zero. These sets overlap in two months.
[Support counts](artifacts/sparse.json) are per grid. The products
share inputs. Counts cannot be added to infer independent storms.
Neither small counts nor apparent agreement establish tail accuracy.

The agreement scale stays fixed. Compare finite source values only.
37 single-field cells lack two comparable values and display a dash.
The B3 screen marks newly estimated sparse cells C or D, retaining
the elevation override. On the prior agreement scale, 39 station
grades fell one letter, none rose and 2,726 stayed the same. These are
coverage changes. The [coverage](artifacts/coverage.json) movement
counts instead compare against 1991–2020, as in the explorer.

[100-year](artifacts/short.csv) and [1,000-year](artifacts/simulation.csv)
faithful replays cover Sonoma, Trona and the seven exceptional cases.
The latter run brought July mean precipitation from 29.90 to 0.12 mm
at Sonoma and from 29.73 to 2.87 mm at Trona. The largest simulated
July daily amounts changed from 994.6 to 5.1 mm and 968.4 to 19.7 mm
respectively. One continuous sequence per case cannot establish
return periods. Three single-event files had no wet July in 100 years
and two in 1,000. The short runs recorded 4–187 existing generator
QC retry limit warnings across all months per run. Preserve those
warnings. No generator changes or independent validation claim.

[Replay](artifacts/replay.md) passed on forest. Both builds matched
byte for byte. Checked the legacy parameter reader and Rust station
documents, file differences, [all five project versions](artifacts/project.json),
[monthly readback](artifacts/readback.json), [source charts](artifacts/values.json)
and both map palettes. Public builds matched on repeat. Chromium and
axe passed at 1,366 and 390 pixels on all four builds. Page, model,
promotion and project tests, Ruff, Node syntax, Prettier, actionlint,
cargo fmt, Clippy with warnings denied and cargo test (256 passed,
10 ignored) passed. No production crate functions changed.

Saved the old preview, switched only the tailnet site on port 8040,
checked all 2,728 HTTPS assets against the [manifest](artifacts/manifest.sha256)
and tested current and archived routes at 1,440 and 390 pixels.
All four earlier archives are identical. Public hosting and integration
remain pending.
