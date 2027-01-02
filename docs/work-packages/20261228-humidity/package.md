# Joint humidity and dew point reconstruction

Status `EXECUTED-COMPLETE` · [Results and review](results.md) · [Replay](../../../research/ghcn-rs/README.md#joint-humidity-and-dew-point)

Development package on `feat/ghcn`, based on `155b498`. Use only the
50-site development window, UTC hours [341888,368192) since 1980.
Require temperature and RH support throughout. Score direct dew point
only on eligible channels with complete period support. Retain observed
values and flags, never extend station channels. Weather inputs may contain
target observations. No confirmation, production defaults, storms or
external comparisons change. The 64 validation sites remain retired.

## Plan before scoring

Use the original development masks, frozen T14/T13 forecasts, fixed
local standard offsets, same eight-neighbor graph and existing terrain.
Preflight date alignment, support, availability, artificial and natural
gaps before inference. Use Gregorian UTC 2019-01-01 08 through
2022-01-01 08 exclusive, 26,304 hours including 2020-02-29.
Score every eligible hidden hour. Require complete 24-hour reference
days with at least one hidden hour for daily metrics. No month or year
filter. Distinguish actual dew point from an RH-derived state.

A and B are conversion checks where the companion measurements are
present. C masks both moisture fields with observed temperature where
available. D masks all three and uses the original reconstructed temperature.
Run A/B outside training, never route the revealed companion to C/D.
Compare H0 monthly hourly RH, H1 linear Td, H2 corrected ERA5 Td,
H3 spatial Td residuals, H4 spatial vapor pressure residuals,
H5 spatial depression residuals, H6 Epistat chained imputation, H7
coupled temperature and moisture, H8 H7 with PRISM daily mean dew point
on covered sites. Keep H7 elsewhere. Use physically consistent estimates.
Select by equal-station RH MAE in D while checking observed Td, VPD,
temperature, extremes, wet periods, saturation, gap width and timing.
Report C separately. Repeat with one and ten workers. Do not tune on
the scores. This package produces a research routine and aggregate
evidence. It does not publish a national reconstruction.

## Locked implementation choices

Use the Bolton liquid-water saturation approximation at all temperatures
including below freezing. Use direct visible Td where physically consistent,
otherwise T and positive RH. Preserve zero RH but omit it from logarithmic
inversion. Preserve inconsistent observed pairs and flag them. Masked inputs
and predictions have separate origins. Latent moisture at RH-only sites
does not extend a measured Td record.

Fit UTC month-hour departures from each site's own ERA5 variable. Transfer
same-hour departures from visible masked development donors, weighted by
inverse squared distance and elevation similarity. Use vapor pressure in
kPa, depression in °C. For H6 fit five-donor predictive mean matching with
16 chains and three sweeps using T, ERA5, neighboring moisture, seasonal
and diurnal harmonics and ERA5 precipitation occurrence. H7 combines a
six-hour boundary adjustment of H3 and H5 with the frozen air estimate
by least squares on T, Td and T−Td. Fix visible components. H8 corrects
half the residual toward station-adjusted PRISM on complete UTC-noon days.
Use station precipitation only in diagnostics. Score saturation at RH
at least 99%, VPD using measured T and Td, and hourly RH and Td separately.

## Follow-up after H0–H8

H8 led the planned RH comparison, but H7/H8 increased temperature and
daily-extreme error. For one exploratory comparison, H9, hold the
original T14/T13 air estimate fixed in the moisture fit and retain H8's
PRISM step. Keep conversion of an observed RH and Td pair when T alone
is missing and enforce the visible Td lower bound. This is a post-hoc
development question. Require the original H0–H8 score rows to reproduce.
