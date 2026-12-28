# Hourly solar radiation development results

**Carry S2 into independent testing where a station has measured solar
history.** Correct the ERA5 value using the station's typical error at
the same hour and season under similar grid conditions. Near a gap
boundary, give additional weight to the last and next visible errors.
This retrospective estimator can use observations after the gap. It has
no explicit terrain or shading model. The experiment cannot tell us
what caused a recurring station error.

## Matched errors

Ran all six [prespecified candidates](package.md) on the same 32,161
hidden hours across 29 USCRN stations during 2019–2021. The primary
subset has 15,715 hours with the ERA5 light proxy above 20 W/m².
Each hour has equal weight. The daily comparison uses 1,008 completely
hidden local standard days from 27 stations. Multiply each hourly mean
by 0.0036 to obtain MJ/m² and sum 24 intervals per day.

| Model | Daylight MAE (W/m²) | Bias (W/m²) | RMSE (W/m²) | Daily MAE (MJ/m²) |
|---|---:|---:|---:|---:|
| S0 ERA5 | 77.26 | +49.91 | 122.85 | 2.649 |
| S1 Same-hour history | 61.91 | +0.55 | 101.37 | 1.718 |
| S2 History and adjacent hours | **60.97** | +0.48 | 100.05 | 1.718 |
| S3 MICE with grid predictors | 66.27 | −2.25 | 103.14 | 1.797 |
| S4 MICE with history | 65.52 | −4.34 | 103.17 | 1.793 |
| S5 Equal blend of S2 and S4 | 61.86 | −1.93 | **99.89** | 1.742 |

- S2 lowered daylight MAE by 21.1% relative to S0 and daily energy
  MAE by 35.1%. It beat S0 at 27 stations and led all six at 19.
  Raw ERA5 led at Sioux Falls and Old Town. S5 led at eight sites.
- S1 accounts for most of the gain. S2 further lowered daylight MAE
  at every site. For one-hour gaps it cut MAE from 61.98 to 36.35 W/m².
  For 30-day gaps it changed MAE from 59.14 to 59.11. The daily energy
  MAEs of S1 and S2 differ by just 0.00001 MJ/m².
- Adding station history to MICE reduced MAE at 17 of 29 sites but
  increased the magnitude of pooled bias. Epistat has one incomplete
  target in these fits, so MICE reduces to repeated predictive mean
  matching with complete predictors. This result applies to these
  predictors and settings.
- S2 all-hour MAE was 29.85 W/m². All six methods predicted zero
  for the 14,981 dark-proxy hours, where observed mean was 0.004 W/m².
  Another 1,465 hours had a positive proxy at or below 20 W/m².
  No claim of astronomical night or physical shadow follows.
- Darrington reported 108 accepted readings above 1,250 W/m² and a
  maximum of 1,486. We kept all accepted values. A post-score check
  excluding this station still favors S2 at 58.40 W/m², ahead of
  S5 at 59.27 and S1 at 59.33.

[Hourly, gap and daily metrics](artifacts/summary.csv) ·
[Station results](artifacts/sites.csv) · [Sensitivity](artifacts/sensitivity.csv)

## Reproduction and independent review

All six arms together took a median **0.466 s** on ten Rayon workers
(three trials) and 2.506 s on one worker (one trial) on the M4.
The [Rust timer](artifacts/timing.txt) covers input verification, fits,
predictions and writes. It excludes process launch, staging and scoring.
The release runs produced identical [forecast hashes](artifacts/forecasts.sha256).
Rebuilding from pinned NOAA and Open-Meteo strips reproduced the
[fixture](artifacts/fixture.sha256). The separate Spokane ERA5 archive
API cache matched all 26,304 interval values exactly.

Ran the [offline replay](../../../research/ghcn-rs/README.md#solar-development-experiment),
formatting, all-target Clippy with warnings denied and tests in both
workspaces. Solar tests cover the leap calendar, radiation interval
boundaries, missing predictors, dark hours, visible values and endpoints.
The scorer also verifies mask and observation preservation for every row.

Independent reviewer solar_review checked the solar diff based on
f935a3d and first-run forecasts. They verified source, fixture and output
digests, the clock against ±1-hour alternatives, mask alignment, S1 and
S2 arithmetic, S5 averaging, daily and daylight scores. No blocking
findings. Clarified the visible endpoint requirement, the 365-day
seasonal approximation, one boundary value per side and the extraction
recipe. The author verified worker-count equality by digest and replay.

These development masks reproduce outages in other station channels.
Actual sensor failures could differ. The grid is auxiliary information
and may reflect station inputs. No reserved evidence was opened and no
production defaults changed. Results do not establish performance at
stations that lack solar measurements.
