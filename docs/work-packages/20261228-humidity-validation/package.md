# Validate H10, the PRISM-dependent humidity policy

Base `722416d` on `feat/ghcn`. Freeze the operator's choice before
scoring. H10 takes the entire H9 state when a complete PRISM daily
dew-point grid is available for a station window and H6 otherwise. Air
uses T14 with PRISM and T13 without. Use the unchanged D mask and
estimators. Compare against always H6 and always H9 on identical inputs.
Do not tune, change storm or temperature methods, publish production
defaults or use an external comparator.

## Design before selection

No remaining national test site in Alaska or Hawaii has both required
station channels after excluding the 64 retired temperature sites. Use
two tests of fallback behavior and report their different evidence.

1. Take up to 48 new continental national test stations in SHA-256 ID
   order. Run with all grids. Repeat with PRISM entirely removed,
   including the temperature inputs. This paired outage experiment tests
   both decisions on fresh stations.
2. Supplement with up to 16 Alaska and Hawaii development stations in
   the same order. Exclude all prior regional targets. Keep previous
   donor exposure explicit. Their actual lack of PRISM tests geographic
   transfer, with weaker independence. Never use targets as donors.

Use Gregorian hourly UTC [2015-01-01 08Z, 2018-01-01 08Z) with 26,304
hours including 2016-02-29, disjoint from both previous periods. Select
using support, coordinates, masks and visible counts only. Require T and
RH spans over the full window, at least 85% visible in each, a masked
block, a valid state and elevation, no other temperature station within
1 km and at least one eligible masked development neighbor within 300 km.
Exclude all eligible outside targets from the donor pool before ranking.
Retain up to eight distinct neighbors as in the temperature validation.
Use reported Td only when its channel spans the window. No extrapolation.
Score every hidden RH and supported Td truth key. No month or year filter.
Do not replace targets based on outcomes. Reserve all other test answers.

## Analysis rule

The primary metric is equal-station hourly RH MAE. Compare H10 with
the opposite branch in each stratum. A point improvement requires a
negative difference. Require a paired 95% interval entirely below zero
for strong evidence. Report separately the differences in station Td MAE
on supported sites and pooled RH bias, MAE and saturation disagreement.
Report by original mask width and for complete fixed-standard-time days
with at least one hidden hour. Use 10,000 paired station bootstrap draws
with replacement and SHA-256 counters seeded 20261228. Report natural
coverage combined separately from the simulated outage, never double
count a site. The supplemental sites cannot confirm performance on
independent Alaska and Hawaii stations. Expect correlated station errors
from spatial dependence, shared donors and possible target reuse in
ERA5 and PRISM. No individual grid exclusion claim.

Preflight the archive and expected keys using gap metadata, run inference
in the macOS sandbox, check physical bounds and routing, freeze forecasts
and implementation in Git and have an independent reviewer check the
blind design before projecting only the selected humidity answers.

## Pre-score record

The [inventory](artifacts/pool.csv) found two remaining national test
temperature channels and one RH channel outside PRISM, with no overlap.
Select 48 of 184 continental test stations, 15 Alaska and one Hawaii
station from 24 eligible development sites. Fourteen of the latter
16 appeared as donors in the earlier humidity or temperature validation
networks. There are [455 links](artifacts/edges.csv) to 349 unique
development donors, none a current target. Exclude all earlier regional
and retired validation targets. Historical aliases remain possible.

The [audit](artifacts/audit.csv) gives 83,262 hidden RH hours at 64
stations and 78,852 hidden Td hours at 61. Compare the original complete
support window with archive gap metadata before projecting the eligible
answers. [Forecast hashes](artifacts/forecasts.sha256) cover all
station Parquets, sidecars, scopes and manifests. The [route checks](artifacts/routes.csv)
match all 226,174 states across both arms, including natural gaps.
HV14 uses normal coverage. HV13 removes PRISM from both stages. All 16
outside sites match across arms. Count these once. The natural aggregate
compares H10 to the opposite branch at each site and includes the
supplemental stations. No combined claim supersedes either stratum.

Independent reviewer `humidity_review` examined public artifacts and
code on base `722416d`. Added a pre-selection count of remaining
test channels, verified channel roles across the full donor network and
checked for nulls before testing forecast bounds. The reviewer verified
the split corrections, routing, projection and paired bootstrap. No
pre-score blockers. Synthetic testing exposed a null-width grouping
label error. The fix uses null-propagating concatenation. Projecting
synthetic station files gave the same 2,832 diagnostics and 20 summaries
as supplying constant synthetic values directly. No real validation
answers have been projected at this lock.
