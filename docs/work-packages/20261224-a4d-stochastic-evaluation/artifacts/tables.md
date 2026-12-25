# A4d score tables

## Station gate

Median paired increase in monthly absolute error, candidate minus
baseline. A positive entry above 0.5 fails. Temperatures use °C,
solar uses MJ/m²/day. Two-run estimates describe incomplete cells.
The final column counts fields with smaller monthly mean errors
against POWER, out of seven. None met the no-increase rule.

| Station | Years | RNG | Pairs | Tmin | Tmax | TD | Solar | POWER |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| New Meadows | 30 | continuous | 3 | 1.054 | 0.457 | 1.432 | 0.384 | 4 |
| New Meadows | 30 | k10 | 3 | 1.178 | 0.363 | 1.352 | 0.384 | 4 |
| New Meadows | 100 | continuous | 3 | 1.317 | 0.433 | 1.312 | 0.333 | 4 |
| New Meadows | 100 | k10 | 3 | 1.276 | 0.398 | 1.317 | 0.355 | 4 |
| Mt Wilson | 30 | continuous | 3 | 0.521 | 0.702 | 4.883 | 2.004 | 4 |
| Mt Wilson | 30 | k10 | 3 | 0.579 | 0.732 | 4.901 | 2.080 | 4 |
| Mt Wilson | 100 | continuous | 2 | 0.544 | 0.764 | 4.957 | 2.021 | 4 |
| Mt Wilson | 100 | k10 | 2 | 0.588 | 0.738 | 4.877 | 2.012 | 4 |
| Fish Springs | 30 | continuous | 3 | 0.429 | 0.483 | 0.475 | 1.630 | 2 |
| Fish Springs | 30 | k10 | 3 | 0.471 | 0.442 | 0.542 | 1.705 | 3 |
| Fish Springs | 100 | continuous | 2 | 0.441 | 0.459 | 0.484 | 1.679 | 3 |
| Fish Springs | 100 | k10 | 2 | 0.409 | 0.403 | 0.475 | 1.657 | 4 |

## Reference comparisons

Each pair shows A4a → A4c. These are descriptive medians across
completed runs at each site. The actual decision uses paired error
changes within each station, horizon and RNG family. POWER and PRISM
columns use monthly mean absolute errors. The lag column gives the
monthly error of lag-one correlation for TD against the named source.

| Station | Source | Tmin °C | Tmax °C | Solar MJ/m²/day | TD °C | VPDmin Pa | VPDmax Pa | TD lag |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| New Meadows | power | 3.209 → 2.425 | 2.628 → 2.983 | 0.563 → 0.593 | 1.595 → 0.707 | 106.570 → 68.350 | 206.226 → 304.260 | 0.745 → 0.189 |
| New Meadows | prism | 1.985 → 0.662 | 0.646 → 0.578 | 0.915 → 0.616 | 1.238 → 0.375 | 59.530 → 11.249 | 142.384 → 81.267 | 0.759 → 0.204 |
| Mt Wilson | power | 3.687 → 3.419 | 4.711 → 4.327 | 2.568 → 0.730 | 1.420 → 6.044 | 118.708 → 187.787 | 665.106 → 345.692 | 0.742 → 0.203 |
| Mt Wilson | prism | 1.096 → 0.745 | 0.905 → 0.456 | 1.516 → 0.699 | 6.028 → 1.181 | 403.025 → 98.263 | 404.113 → 98.154 | 0.773 → 0.234 |
| Fish Springs | power | 2.210 → 2.243 | 1.034 → 1.149 | 2.118 → 0.705 | 0.689 → 0.867 | 99.019 → 91.066 | 163.785 → 160.082 | 0.719 → 0.171 |
| Fish Springs | prism | 0.671 → 0.717 | 0.404 → 0.678 | 1.713 → 0.412 | 0.809 → 0.782 | 64.913 → 24.263 | 120.414 → 99.989 | 0.795 → 0.242 |

Direct GHCN-D monthly temperature errors use eligible daily records
grouped by calendar month. The gridMET comparison uses RH percentage
points and endpoint proxies for A4c, with no repairs.

| Station | GHCN Tmin °C | GHCN Tmax °C | gridMET RHmin | gridMET RHmax |
|---|---:|---:|---:|---:|
| New Meadows | 1.62 → 1.73 | 2.10 → 1.91 | 5.19 → 2.70 | 9.29 → 3.79 |
| Mt Wilson | 1.93 → 1.81 | 1.64 → 2.32 | 22.64 → 11.45 | 31.43 → 9.89 |
| Fish Springs | 0.79 → 1.21 | 0.69 → 0.88 | 2.29 → 2.98 | 4.46 → 2.61 |

## Wet-depth exceptions

Counts include each simulated trajectory. Some trajectories repeat
precipitation. They are not independent storm samples. Maximum excess
is above the fitted monthly maximum in mm. The paired means describe
only the above-range days.

| Station | Wet | Below | Above | Max excess | Range °C | Solar MJ/m²/day | VPDmax Pa |
|---|---:|---:|---:|---:|---:|---:|---:|
| New Meadows | 61042 | 3670 | 630 | 88.308 | 16.50 → 9.77 | 15.82 → 9.32 | 1173.64 → 675.92 |
| Mt Wilson | 25658 | 5620 | 276 | 326.898 | 10.26 → 8.28 | 16.90 → 10.18 | 1389.58 → 668.05 |
| Fish Springs | 30316 | 4788 | 196 | 35.313 | 15.39 → 11.77 | 15.67 → 12.47 | 1983.65 → 1378.66 |
