# H11 regional humidity validation

At base `bd5e02c`, freeze H11 as H9 on continental stations with or
without PRISM and H6 in Alaska and Hawaii. H9 omits its daily correction
when PRISM is absent. H6 and H9 retain their original settings. Air uses
T14 with the full grids and T13 without. No tuning, external comparator
or production change.

## Design before scoring

The sole new decision versus H10 occurs during a continental PRISM
outage. Primary test is the equal-station difference in hourly RH MAE,
H11 minus H10, when all three PRISM inputs are withheld for the whole
window. Require a negative difference for point improvement and an upper
paired station 95% bootstrap limit below zero for strong support.
Compare H11 to H6 and H9 individually, including hourly Td, daily means,
saturation and original block widths. Repeat with normal coverage.
Require H11 and H10 to match exactly under normal coverage and in Alaska
and Hawaii. Report both the normal and outage combinations with each site
included once. Do not combine the paired experiments as new stations.

Take up to 48 continental national test stations never used in H10,
temperature validation or the regional development roster. Keep the
temperature validation stations retired everywhere. No independent
paired test channels remain in Alaska and Hawaii. Supplement with up to
16 development sites in those states outside the regional roster,
prioritizing sites not targeted in H10. Report new and returning sites
separately. Use SHA-256 of ID within each priority and the same support,
visibility, geographic, donor and alias filters as the
[H10 plan](../20261228-humidity-validation/package.md).
Do not replace sites based on outcomes. Exclude all targets from donors.

Use Gregorian [2011-01-01 08Z, 2014-01-01 08Z), 26,304 UTC hours including
2012-02-29. Use the national artificial blocks. No month or year exclusion.
Respect channel lifetimes and exclude natural gaps from score keys.
Count only complete fixed-standard-time days with hidden truth. Use
10,000 paired station bootstrap replicates and SHA-256 counters seeded
20261228. The secondary comparisons are descriptive. Freeze code,
membership and forecasts in Git before reading the selected RH and
supported Td answers. Keep prediction sandboxed and review independently.
Published ERA5 and PRISM may include observations from a withheld site.

## Inventory and scoring contract

The [inventory](artifacts/pool.csv) identified 120 eligible continental test
sites and 21 supplemental development sites. The 48 selected continental
stations are new targets and have no donor overlap with the earlier
humidity or temperature validation networks. All six new supplemental
targets and eight of the ten returning ones have previous donor exposure.
The [cohorts](artifacts/cohorts.csv) and [site metadata](artifacts/sites.csv)
distinguish these groups. All current targets are excluded from the
446 donor links to 367 distinct development stations.

The [preflight](artifacts/audit.csv) reconciles 89,545 blocked hours with
89,286 expected RH and 81,921 supported Td answers. The primary comparison
has 66,596 RH hours at 48 sites and 59,250 Td hours at 43. Six new
supplemental targets have 10,337 RH and 10,317 Td hours. Ten repeat
targets have 12,353 RH and 12,354 Td hours. The total outside group
includes 11 stations in Alaska and five in Hawaii. These supplemental
sites have no effect on the primary score.

The bound [protocol](artifacts/protocol.sha256) verifies the two
temperature arms, loads PRISM only in HV14 and writes all four humidity
methods. The policies differ only at continental sites
under HV13, where H10 uses H6 and H11 uses H9. The entire H11 state must
match the chosen branch, including flags and vapor pressure. Use the
same 10,000 whole-station draws across controls within each cohort.
Compare against H6, H9 and H10 separately. A synthetic one-point RH
difference must give −1 on the primary contrast, −0.75 in the combined
outage group and zero in all normal coverage groups.

The weather sources follow the [H10 procedure](../../../research/ghcn-rs/README.md#h10-validation).
Use NOAA GHCNh masked data, 2024 3DEP terrain, Open-Meteo's public
Copernicus ERA5 archive and Oregon State University PRISM AN91d 800 m
daily Tmin, Tmax and mean dew point without grid interpolation. Rust
normalizes the 926 hourly series after extraction, aligning rainfall
to the following hour boundary. PRISM supplies 52,656 station-day keys
per field. Use geo-tz 8.1.11 and January UTC offsets checked across all
four calendar years. No answers are needed for these checks.

## Blind checks

The [routes](artifacts/routes.csv) match every H11 state to its selected
branch across 224,342 hourly rows in the two runs. H10 passed the same
checks. The [forecast digests](artifacts/forecasts.sha256) cover all
four methods. The predictor saw no answer files. Synthetic station files
and direct synthetic values yielded identical summaries, including a
−1.0 point primary contrast and a −0.75 point combined outage contrast.
The same scoring path also passed using the actual frozen forecasts and
synthetic answers. The reviewer `humidity_review` checked the design,
station eligibility, all links, bindings and paired bootstrap on base
`bd5e02c`. The replay now regenerates the exposure roster during
selection and verifies it against the published file.
