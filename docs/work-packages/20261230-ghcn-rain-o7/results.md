# How many GHCN stations can we reconstruct?

**The national candidate roster contains 1,077 stations, including all 202 in the published archive.** Both D5 and O7 reconstructed hourly precipitation in every selected test window. We have enough original whole months to grade 746 stations on this test, including 575 outside the published archive. These are rain reconstructions on selected windows. The published climate database still contains 202 stations.

| Station group | Reconstructed | Enough monthly evidence | Limited evidence |
|---|---:|---:|---:|
| Already published | 202 | 171 | 31 |
| Additional hourly candidates | 219 | 153 | 66 |
| Additional daily candidates | 656 | 422 | 234 |
| **Total** | **1,077** | **746** | **331** |

[Station counts](artifacts/national.csv) · [Monthly grades](artifacts/national-grades.csv) · [Previous model comparison](artifacts/national-changes.csv)

The [candidate screen](../20261230-ghcn-eligibility/package.md) looks for qualifying temperature segments in 1996–2025 with either qualifying hourly precipitation or enough same-station daily precipitation. It starts from 5,543 IDs and 2,284 with a qualifying temperature segment. The test selects up to five years inside the record at each candidate. The resulting windows span 1,477 to 1,827 local dates. A full series of predictions cannot establish how accurate a genuinely missing month was.

**The earlier 332 were from a different experiment.** We had deliberately excluded the 1,077 joint candidates when testing the precipitation fallback. Of the remaining 1,496 rain stations in that experiment, 64 received same-date controls and 268 received extra reporting-time controls. Just 27 of the 332 had a qualifying temperature segment. [The station ID check](artifacts/panels.csv) confirms zero overlap between the joint roster and either rain-only experiment. Do not add those totals.

## National test of completed records

We reused the [original national grading masks](../20261230-ghcn-rain-grading/results.md) for one day, one week or an entire calendar month. D5 fills short outages with a locally calibrated ERA5 estimate conditioned on adjacent observations. Longer gaps use nearby gauges and ERA5. D5 enforces qualifying daily totals for aligned local dates. O7 retains these controls. Where they are absent, it uses a screened daily total ending at the recorded reporting time and weights its correction by the fraction of hours missing in that 24-hour window. The estimate preserves observed hours and stays inside station bounds.

D5 found an aligned source at 1,014 candidates. O7 added just one more, USW00013802, and 62 relied on fallback estimates throughout. At that station, average absolute monthly depth error fell from 37.70 to 33.54 mm over 13 whole-month tests. Peak error fell from 6.95 to 6.62 mm/h. This moved [one peak grade](artifacts/national-d5.csv) from comparable to lower error. Most of the difference from the previous storm-based model comes from the underlying reconstruction.

The scorer checked 47,190,216 hours, including 14,297,016 withheld measurements. The new methods filled the 29 stations where the earlier model could not train. None acquired more measured months. The same 10,147 complete whole-month tests remain. We require at least eight, spanning at least three years and all four calendar quarters. Of 331 stations with limited evidence, 49 had no complete month in that test, 244 had one to seven, and 38 had at least eight but lacked the required seasonal or year coverage.

| O7 error against ERA5 on 746 scored stations | Lower | Comparable | Higher |
|---|---:|---:|---:|
| Monthly rainfall | 728 | 9 | 9 |
| Wet days | 744 | 2 | 0 |
| Maximum hourly rate | 571 | 84 | 91 |

The national comparison uses the original definition of wet (positive rainfall) and ±10% bands around ERA5 mean absolute error. These are relative errors on the same months. No composite admission rule was applied. Station daily totals may come from the same gauge as the hourly series. The experiment describes outages when the daily stream survives.

## Independent O7 validation

On 350 fresh IDs with 20–<90% hourly coverage, 26 had aligned sources and 67 received extra controls. We kept 18 higher-coverage stations separate, including four with extra controls. The primary comparison covers **10,041 complete partial outages at those 67 stations**. We include gaps where controls could not apply. O5 enforces the entire extra daily correction. O7 applies a fraction of it.

| Model | Gap depth MAE (mm) | Volume bias | Hourly MAE (mm/h) | Daily peak MAE (mm/h) |
|---|---:|---:|---:|---:|
| D5 | 0.630 | +1.16% | 0.1199 | 0.1817 |
| O5 | 0.393 | +25.28% | 0.1221 | 0.1550 |
| O7 | 0.504 | +6.99% | 0.1157 | 0.1585 |

O7 reduced depth error at 63 of 67 stations and hourly error at 48. Mean station depth error fell by 0.132 mm (paired 95% interval 0.102–0.162, 2,000 station resamples within network). Only one of the 67 was USW. Some sites share weather grid cells. This limits geographic and network generalization. One-hour errors on newly controlled gaps were essentially unchanged at 0.148 mm. The 6-, 12- and 24-hour depth errors fell by 15%, 32% and 45%, respectively.

[Block and day results](artifacts/blocks.csv) · [Paired station differences](artifacts/paired.csv) · [All measured hours](artifacts/hourly.csv) · [Control coverage](artifacts/uptake.csv)

The short-gap benefit has a cost. At 0.1 mm, O7 put rain into 1,146 of 8,127 dry gaps versus 929 for D5. On 13,850 complete local dates touched by partial gaps, O7 estimated 5,537 wet dates versus 5,221 observed and 5,391 with D5. Across 13,706 consecutive date pairs it estimated 2,311 starts of wet spells versus 2,147 observed and 2,288 with D5. This independent test uses a 0.1 mm threshold to check light rain separately from the original national grade.

When incomplete outages are included, the picture changes. Across all 124,608 known hidden hours at these 67 stations, O7 reduced hourly MAE from 0.1594 to 0.1547 mm/h but underestimated total volume by 14.3%. The 2,907 known hours in incomplete blocks accounted for 5,445 mm of measured rain. O7 recovered only 2,190 mm. Avoid inferring the rainfall distribution of missing hours from the observed portions alone.

The [blind WEPPCLIFF-Python MICE benchmark](../20261230-ghcn-rain-obstime/results.md) remains the external comparison on its own 48 stations. This independent experiment tests the specific effect of changing the daily correction. The panels have different stations and no external score is transferred between them.

**Recommendation.** Keep the 1,077 candidates for the next multi-variable reconstruction. Carry the monthly evidence and peak flags separately. Use O7 where the additional reporting window is supported, with a warning about light rain and wet-spell counts. Monthly validation alone cannot establish the quality of a complete climate station. Check shared record bounds and the other reconstructed measures before expanding the published archive.
