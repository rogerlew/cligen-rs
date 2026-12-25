# US 2027 · Notebook, B3.2 experiment and opt-in distribution

Extension tooling only. The [B3 contract](SPEC-US-2027-B3.md) governs
masks, denominator tests, scales and weighting. [B4](SPEC-US-2027-B4.md)
governs the existing routes. Keep [agreement v1](SPEC-US-2027-AGREEMENT.md).
No production profile or default change.

## Explorer refresh

Keep the explorer and station page URLs stable. In both entry pages
key the script and stylesheet requests by their content hashes. Key
catalog and station JSON requests by the expected digest and continue
verifying the downloaded bytes. Changing the deployment must not mix
a fresh entry page with previously cached code or comparison values.

## Notebook

Serve about.html and guide.htm directly with relative links from every
primary navigation bar. Both pages must be readable without JavaScript.
Keep old explorer #guide bookmarks working by replacing that history
entry with guide.htm. Identify observations.html as part of Guide.
Explain the purpose of the collection on About. Keep selection guidance
in Guide and discuss limitations alongside each relevant comparison.
Use the same outer margins, width and top padding for all main regions,
including the explorer. Keep a readable line length for prose and
allow tables and interactive displays to use the full available width.

The primary Investigations link opens investigations.html. List the
numbered studies in order with a short explanation of each. Give each
study direct links to the index and the other studies, indicate the
current study and preserve existing page URLs and decision links.
These navigation links work without JavaScript.

Publish stable relative daymet.html and chronological decision anchors.
Each scientific change records date, affected version, rationale, evidence,
status and supersession. Preserve earlier entries and negative results.
Include citations, denominators, provenance and limitations. Separate public
grid comparisons from restricted station and observation records.
Annualize B4 monthly mean daily grid depths with mean Gregorian month lengths,
requiring twelve supported months on all three grids. Use the arithmetic
PRISM/gridMET midpoint, equal station weight, strict absolute relative gap
over 20% and pair difference at most 5% of midpoint. For monthly sensitivity
pair eligible months at both thresholds. Never use the midpoint as truth.

Link observations.html from the guide. Describe matched point coverage,
error scales and geographic aggregation, distinguishing the local fit
diagnostic from the agreement grade. Show the source masses by release
and field on releases.html. In the Daymet annual map use five bands.
The two intermediate bands include both endpoints at 5% and 20% in
absolute value. Display counts for the active region and pair filter.
Preserve the original histogram bins and the strict >20% investigation rule.

## Prospective B5b experiment

B3.2 removes Daymet before precipitation eligibility and calculation for
all five fields and both diagnostics. Preserve PRISM:gridMET 3:1,
renormalized over available sources. Recompute masks including Gregorian
leap-year December 31 where eligible. Require B3 support or preserve the
entire historical tuple. U remains excluded. Copy non-rain targets unchanged.
Retain the B3.1 source comparison. Reduced spread after source removal
cannot establish better accuracy.

Use only 298 B3 fit keys. Compare B3.1 and B3.2 on the same complete
station-months and dates by removing Daymet from the pooled counts on
B3.1 support. Also report operational masks separately with their own
matched point targets. Both >0 and ≥1 mm must pass the unchanged B3 rule
for a favorable development result on common dates. No training, selection
or substitution on evaluation, calibration or confirmation. Apply the
frozen revision to the catalog regardless, as an opt-in experiment only.
Report mean errors, tail failures, grade changes, paired discrepancies,
denominators and exclusions. Preserve failures. No new accuracy claim.

## Release and replay

Stage us-2027 versions 2027.b4.1 (B3.1) and 2027.b6.1 (B3.2), database
revisions 1 and 2. Each new directory contains a sorted SQLite stations
catalog with the legacy schema, exact .par keys, CLI-converted
.station.json files and SHA-256 manifest binding sources, version and files.
Exclude U, retain historical slots byte for byte. Do not overwrite versions.
Use the B5 precision adapter. Keep document lineage tied to the transported
bytes. Follow [project pinning](SPEC-US-2027-B3.md#immutable-identities)
and [RunSpec](SPEC-RUNSPEC.md). Replay fails closed before executing on
missing or mismatched identities. Explicit upgrade creates a fresh record.
Verify both consumers and replays. Only approved outputs can cross the
publication boundary. Build and check from source without climate reads.
Only trusted main may deploy. No release upload on a topic branch.

### Local project CLI

Run tools/us2027_b6/project.py create PACKAGES OUT VERSION KEY --years N
--burn N to resolve an explicit continuous faithful CLI run. Output a
SHA-256 pin for project.json. Keep that pin externally. Replay with
project.py replay OUT PIN. Extra caller inputs are optional. Supply
--localized PATH and --recipe PATH together for an already localized
station and a UTF-8 method description. Repeat --aux PATH to retain
ancillary localization files in argument order. Preserve the original
catalog bytes separately, name the effective input localized.par and
pin every byte. Never re-query a changing grid. No localization is
performed by this tool. No shell evaluation of caller-supplied recipes.
Test with a synthetic one-field edit, remove the original ancillary
source and require replay to fail if the retained copy changes.

### Investigation 02 · B3.3

Serve balance.html with the [frozen fit comparison](../work-packages/20261224-us-2027-b33/artifacts/design.md).
Link the investigation from the decision history and the Daymet investigation.
Expose only the aggregate balance.json and diagnosis.json alongside the
existing assets. Report original and consistently transition-implied
diagnostics separately. This does not introduce a station version or
modify the earlier station links, archives or agreement scale.

### Investigation 03 · B3.4

Serve persistence.html and aggregate persistence.json from the
[frozen source diagnostic](../work-packages/20261224-us-2027-b34/artifacts/design.md).
Compare both thresholds for wet after wet and wet after dry. Distinguish
single-grid errors, signed contributions and omissions on fixed dates.
Indicate bounded contributions where shares cannot be recovered.
Preserve decision anchors, station versions and agreement rules.

### Investigation 04 · B3.5

Serve continuation.html with aggregate continuation.json and sensitivity.json
from the [one-transition experiment](../work-packages/20261224-us-2027-b35/artifacts/design.md).
Show both thresholds, the original, transition-derived and rounded bases,
the seven fields and annual expected values on complete sites. Keep
the retrospective block check separate from the frozen decision. Preserve
previous results, release identities, existing routes and earlier anchors.

### Investigation 05 · B3.6

B3.5 is the operator-selected provisional development baseline. Preserve
the earlier gate and B3.1 release and grading reference. Publish monthly.html
with monthly.json and by_month.json from the [monthly experiment](../work-packages/20261224-us-2027-b36/artifacts/design.md).
Distinguish monthly depth, wet-day counts and conditional mean from
daily depth. Include matching grid and gauge summaries by month, annual
estimates at complete sites, signed bias and absolute error. Keep the
alternate spread and skew diagnostic separate from the primary test.

### Investigation 06 · B3.7

Serve frequency.html with frequency.json and onset.json, the aggregate
[frequency comparison](../work-packages/20261224-us-2027-b37/artifacts/design.md)
and separate diagnostic. Show the relationship between wet frequency,
rain persistence, rain after a dry day and mean amount per wet day.
Flag infeasible examples without clipping. Preserve the B3.5 development
baseline, the two release identities and B3.1 grade reference.

### Investigation 07 · B3.8

Serve joint.html with joint.json and contrast.json from the
[joint occurrence test](../work-packages/20261224-us-2027-b38/artifacts/design.md).
Show both wet-day definitions before and after station rounding. Distinguish
the decision against B3.5 from the later comparison with B3.6 holding
monthly depth fixed. Report annual signed bias alongside absolute error,
explain how geographic blocks separate fitting from scoring, and retain
B3.5 as the provisional baseline pending independent qualification.

### Investigation 08 · B3.9

Serve independence.html with the [precipitation evidence screen](../work-packages/20261224-us-2027-b39/artifacts/design.md).
Distinguish PRISM daily lists from each normal period and location checks
from proof of independence. Offer paper and USDA coordinates for the
Riesel comparison. Only publish aggregate counts and the public study
crosswalk in the site payload. Preserve earlier routes and decisions.

## B3.8 promotion

[Package](../work-packages/20261224-us-2027-b38-promotion/package.md).
Assign us-2027 snapshot 2027.b6.2, revision 3, reconciliation B3.8.
Make this the initial explorer selection. Keep 2027.b4.1 and 2027.b6.1
and all explicit URLs immutable. Allow switching versions for the same
station. Show all 2,765 dispositions and stage only 2,673 resolved keys.
Use the existing document adapter, manifest, replay and approval boundary.
Carry credits forward. No generator, historical database or runtime change.

Apply the [B3.8 estimator](../work-packages/20261224-us-2027-b38/artifacts/design.md)
at >0 mm using the two odds multipliers fitted on all 42 eligible
development blocks. Keep ≥1 mm as a separate sensitivity experiment.
For the B3 local error diagnostic use the original out-of-block
predictions. Apply the same fixed full-fit multipliers to both halves
for split discrepancy. Preserve the B3.1 grade scale, location rules,
spread, masks and all non-precipitation fields. Require all three
grids and B3 support (≥24 instances, ≥30 wet days and ≥30 pairs for
each prior state per grid, positive variance). Otherwise retain the
five historical rain fields together. Preserve U. No substitution of
Daymet for depth. Use PRISM and Daymet 3:4 weighted by prior-wet counts
for persistence, B3.1 for onset, SD and skew. Adjust the two odds,
then divide the 3:1 PRISM and gridMET daily depth by the implied wet
fraction. Reject invalid probabilities or unsupported rounding.

Compare precipitation, wet days, daily highs and lows by month and year
in the [nine NOAA climate regions](https://www.epa.gov/system/files/documents/2023-12/epa-454_r-23-007.pdf#page=31).
Use identical sites with twelve estimated months and support on all three
grids, equal site weights, Gregorian mean month lengths, native grid
means and the actual printed station parameters. Use stationary wet
fraction within month for parameter summaries. Legacy periods vary.
Do not label differences trends or validation. Include a separate
descriptive view of the geographically withheld station locations
where supported. Never use reserved observations or infer calibration.
Expose only regional aggregates and derived B3.8 normals for estimated
months. Keep historical station parameters and local errors private.

### B3.8 station summary

Show expected precipitation, wet days (>0 mm), and mean daily highs
and lows for 1991–2020 on the B3.8 station route. Use the published
monthly normals. Sum precipitation and wet days and average temperatures
by calendar day (eight leap days in 30 years). Require all twelve months
separately for each annual value. Mark retained months as gaps in the
chart and table and keep unresolved records distinct.

In builds with the approved 2027.b6.2 download, link the agreement
selector to a monthly curve and numeric table for each of the twelve
fields. Read only the verified snapshot. Show the printed estimates in
the existing display units and mask historical and unresolved slots.
Without that snapshot, provide the four derived normals only. Never
substitute B3.1 diagnostics, raw grids or observed series.

## Updated 30-year normals

For 2027.b6.3 (revision 4), apply B3.8 to 1996-01-01 through
2025-12-31 inclusive. Keep 2027.b6.2 and earlier versions on
1991–2020. Freeze the odds from 2027.b6.2 and all B3.8 methods,
terrain, identity, wet-day definition, support and rounding rules.
Recompute all twelve monthly parameters. Reuse the pinned 1996–2020
grid inputs and append 2021–2025 at the same cells. Keep gridMET's
declared nonpermanent days masked by field. Respect the Daymet profile
and all missing dates before pooling or counting consecutive days.
Preserve the historical tuple on insufficient support.

Use B3 flags and agreement v1 with the new 1996–2010 and 2011–2025
halves. No local fit errors or new point qualification for this window.
Do not reuse earlier scores. Compare the same full-support locations
in both periods with equal station weight in each region. Show the
period on the explorer, station, regional and version views. Preserve
the periods of all previous investigations. Describe the results as
updated 30-year normals, with no independent validation or trend claim.

For the [2027.b6.7 review](../work-packages/20261225-us-2027-handoff/package.md),
describe the paired sample separately from all current stations. Report
each grid's complete months and exceptions to 30-year overlap. Distinguish
generator departures from station targets, errors against gauges and
agreement between sources. Disclose retained storm and wind inputs.

### Private B3.8 chart review and cell references

An explicit private review build with the approved downloads may add
monthly 2015 station parameters and unadjusted Daymet, gridMET and PRISM
summaries beside each B3.8 candidate on the operator's tailnet preview.
Use the selected version's common days and B3.8 eligibility per field
group. Leave missing sources and retained candidate months as gaps.
The 2015 period is unknown. Exclude unresolved stations, daily series,
point observations, errors and private archive documents. Keep these
additional values out of Git, public builds and normal download builds.
The full diagnostics build remains loopback only.

On any version, copy the selected agreement square as
`filename/field/MM@version=grade` with a one-based two-digit month,
the exact field key and agreement letter. Append `#first` to the version
for the earlier pass. Right-click uses the targeted square or chart
table month. Provide a keyboard action and touch control with a manual
copy fallback.

### Paired seasonal controls

Use two tabs on resolved B3.8 summaries. Keep the annual indicators for
both measures on each tab visible. Plot precipitation in mm against
the left axis with wet days on the right. Plot mean daily high and low
temperatures together in °C on a common scale. Require twelve estimates
for each annual indicator. In private review only, show available
retained 2015 months in the seasonal chart and table. Distinguish those
points with open markers, thinner dashed adjoining segments and a table
key. Use the same stationary wet fraction and mean month lengths as the
candidate. Keep true gaps and unresolved records distinct.

On the parameter comparison chart, toggle each line from its label.
Preserve visibility across month and field changes and keep every table
column. Format numeric monthly parameter cells to two decimal places
without changing underlying values, agreement references or grades.
Omit the numeric A–D thresholds from the selected cell note across versions.
Keep its grade, support and exception explanations.

<a id="disagreement-whiskers-on-b38-review-charts"></a>

### Agreement whiskers on B3.8 review charts

For the private station comparison only, allow build.py and check.py
to use an optional `--disagreement` directory of pinned release scores
with `--review`. No raw scores or reference observations enter the
public build. Label the checkbox below Parameter and Month “Show typical
agreement across stations” and leave it unchecked by default.
Place “How to read the whiskers” immediately after the Monthly data table
in an independently collapsible section, closed by default. Explain the
caps, the candidate’s relative position and the limits of interpretation.

Use the same frozen B3.1 reference by field and month as the grades.
For the private review only, store the minimum and maximum observed
reference discrepancy and the display scale K in that order for each
field and month. For candidate value V and discrepancy S, the position
of reference discrepancy Q is V + K × (S − Q). The strongest agreement
is at the top. Use the actual minimum for the upper cap and maximum
for the lower cap. Keep P10, P30, P70 and P90 of discrepancy as grade
ticks in A, B, D and F colors. Exact ties earn A, B, C and D respectively.
Report the share of reference scores strictly above S as the percentage
of stations with weaker agreement. Preserve positions outside the
reference range and outside physical bounds. Explain that these are
display positions rather than weather limits or confidence intervals.

Draw the thin stem in the selected monthly grade color in front of the
series and candidate. Keep green and red end caps. Omit missing,
historical, single-source S, unresolved and ungraded cells. Keep the
original historical grading policy for earlier snapshots. Hide bars with
the candidate. Keep other lines, marker conventions, table values and
grades unchanged.

### Updated period agreement correction

For the 1996–2025 explorer only, omit the difference between the two
15-year halves from the discrepancy score. Keep the absolute grid range
and terrain effect on the existing scale. Use this score in the B3
screen and monthly letters. Keep the original coverage cautions, fixed
B3.1 boundaries, D fraction and reference grades. Preserve the as-built
release and its original grade evidence. Do not change station files.

### Retained months in the private station grid

When the review supplies a retained 2015 month, plot it on the B3.8
candidate with an open marker and thin dashed segments on both sides
where adjacent values exist. Mark that month H in the comparison table.
Keep its E grade and distinguish it from all new estimates. Leave missing
source values blank. With twelve displayed values, the review can show
an annual station-file indicator labeled with the historical contribution.
A period normal still requires twelve estimates.

### Annual precipitation overlay

In each B3.8 index map header, offer Station agreement (default)
and Annual precipitation. Retain filters, pagination, zoom and
station links across tab changes. Use the same twelve monthly values
as the station summary. Include known retained months only in private
review and disclose their use. Keep unavailable totals distinct from
zero. Apply FSWEPP2's PRISM precipitation colors and inclusive lower
limits in inches to unrounded totals using 25.4 mm per inch. Provide
a discrete colorbar and readable values in millimeters.

### Station map navigation

Allow pointer drags and arrow keys to pan from the initial extent.
A drag must not activate a station, even when the pointer returns to
its starting point. Keep marker clicks and taps, keyboard focus
indication and the control to restore the full centered map.

The station page’s All stations link opens the same release in the
explorer. The index consumes a single `center` query value matching an
exact catalog filename and restores the release URL. Show all stations
and center the selected marker at maximum zoom, including inset stations.
For list-only Pacific records show the corresponding list page instead.
At maximum zoom only, label visible markers with small station names on
either explorer overlay. Give the returning station priority in crowds.
Keep marker selection and panning available through the label layer.

### Positive precipitation events · 2027.b6.4

Apply B3.8 to every supported 1996–2025 precipitation month without
a minimum event count per grid. Keep all complete dry days in exposure
and count each positive amount. Pool counts and raw moments with the
existing weights before checking that the five generated parameters
are defined. An undefined individual skew does not veto the pool.
Keep three-grid coverage, 24 complete years and identity rules. Preserve
the five historical fields together only where coverage or the joint
calculation fails. Retain unresolved status. Keep the older release
bytes and station routes intact. Report sparse support and distinguish
an undefined source statistic from zero. Never give a single source
a perfect agreement grade on the strength of missing comparisons.

On complete calendars with no wet days in any product, retain the
historical tuple. With wet days, include dry exposure from all three.
Where the PRISM and Daymet pool has no preceding wet day, use the
observed gridMET continuation ratio if defined, with the same odds
correction. A single pooled wet amount has zero empirical dispersion.
Encode zero SD and a neutral skew placeholder in that case. Label these
cases and do not treat the placeholder as measured skew. Compare only
finite individual estimates and display a dash with fewer than two.
No support change to the original releases or non-rain fields.

In the 2027.b6.4 stationgrid, omit the 2015 comparison for all five
precipitation fields in the 643 station-months newly estimated under
the positive-event rule. Show a dash in the table and selected value,
break the historical line and exclude those values from the scale.
Keep historical values where B3.8 still uses them. Preserve the other
comparisons, earlier versions and source data.

### Reviewed station locations · 2027.b6.5

Use the US 2015 revision 2026.07.1 header and catalog for the 79 reviewed
records. Sample terrain at the stored coordinate. Recompute the existing
100 m elevation check, retaining warnings for large residuals. Recheck
the 1 km offset against the inventory and each linked historical position.
Use fresh native grid cells for all 65 moves and recompute terrain
adjustments at every reviewed site. Keep the 1996–2025 rules, source
weights, positive-event support, grade thresholds and station keys fixed.
The other 2,686 records retain their grade inputs. The prior five releases
must still resolve with their own locations, comparisons and downloads.
The current period comparison includes these location changes.

### Available precipitation sources · 2027.b6.6

Use the reviewed 1996–2025 inputs. For resolved sites lacking full spatial
coverage, use the available precipitation grids over their own complete native
months. Preserve the 24-year rule, positive-event treatment and fitted
odds multipliers. Normalize existing family weights over available sources
for wet-after-dry and wet-day moments. For depth, use PRISM and gridMET
in a 3 to 1 ratio where both exist, either alone if present and Daymet only
where neither exists. For wet-after-wet, pool PRISM and Daymet predecessor
counts with relative weights 3 and 4. Use gridMET if neither supplies
wet predecessors. Derive the mean from depth and stationary wet fraction.
Retain history when the tuple cannot be estimated. Preserve prior estimates,
station headers, previous snapshots and generator behavior.

### Full-series humidity investigation

Independently summarize each source on its native 1996–2025 calendar.
Never discard another estimator's valid dates to align the production
normals. Record incomplete months and years, and use matched dates only
for diagnostic comparisons. Preserve gridMET vintage flags and show
the permanent-only sensitivity. Do not alter B1/B2 raw values or masks.
This investigation derives dew point separately from Daymet daily vapor
pressure and gridMET humidity for comparison with direct PRISM tdmean.
Two gridMET estimates count as one product. Retain valid daily mean dew
points above daily minimum air temperature. Compare only existing fit
identities with dated, QC-passing NOAA ADPT. No substitution for missing
observations, no recalibration and no change to the generator.

### Estimate and compare the full native series · 2027.b6.6

Compute each of the twelve measures from each available product over its
own complete native months in 1996–2025. Include provisional gridMET dates
where otherwise valid. Keep the native exposure when computing rates.
Before pooling precipitation counts and sums, rescale them to the same
exposure of 30 average calendar months for the given month of year.
Keep raw positive counts for the one-event case. Use overlapping year
masks for coverage reporting only.

Blend monthly mean dew point using the existing family rule. Split half
between PRISM and gridMET and assign half to Daymet. Split equally among
present members of a family and give the full share to the remaining
family when the other is absent. Use gridMET specific humidity with
pressure at grid elevation. Keep RH as a diagnostic. Convert before
averaging as specified in the [method](../work-packages/20261225-us-2027-single-source/artifacts/dew.md).
Apply the [single-source rule](SPEC-US-2027-AGREEMENT.md#single-source-disposition-from-2027b66)
to all measures. Keep the historical screen flags separate from agreement.

### Dew-point selection · 2027.b6.7

For the 1996–2025 mean dew point use 75% PRISM and 25% gridMET specific
humidity when both are available. Use either alone with its full weight.
Only use Daymet vapor pressure if neither is present. Keep the same
daily conversion and complete native month rules. Compare the contributing
sources before weighting. Exclude S from both station counts. Preserve
historical and unresolved dispositions, all other fields and earlier routes.

Investigation 09 at dewpoint.html compares Daymet to both grids at
2,617 common stations and the two selected estimators and their blend
to NOAA at the 41 original development sites. Show the paired scatter
distributions, windows, counts, signs and error magnitudes. Use anonymous
binned counts and aggregate summaries. Keep individual observations,
identities, residuals and exact paired values out of the published data.
