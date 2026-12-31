# cligen-rs Roadmap

Status: living — forward-only queue. Completed items move to the
[work-package record](work-packages/README.md).

Ordering principles: **fixtures before port, faithful before native,
port before augmentation** (the port arc, complete) — and now, under
[ADR-0002](decisions/0002-quality-metrics-authority.md):
**instrument before adjudication, adjudication before promotion.**
No generation-behavior change is recommended before the quality
instrument has measured it at both the 30- and 100-year horizons.

The station-file schema version, station-model identifier, generation
profile, and typed-output schema version are independent compatibility
axes. A revision of one does not imply a revision of another.

## Daily climate codec for historical replay

How much timing detail does WEPP-Forest need to reproduce peak flow,
runoff and erosion? Start with the gap-filled GHCN and SNOTEL histories.
Target **20× smaller complete climate files** through lossy compression
of hourly measurements. Compare the whole file with both dense hourly
and equivalent compressed hourly delivery. First retain the wet-hour
clock and quantize amounts. Test one storm start per local day with
carryover and additive overlap against that baseline. Deliver
a standalone Rust decoder that Forest can use directly.

The [synthetic Forest pilot](work-packages/20261231-daily-codec-synthetic/package.md)
found much greater sensitivity to temporal averaging than to eight-bit
rainfall weights. The 20.95× result covers dense synthetic rain alone.
Before choosing the representation, test wetter sequences, variable
weather and more runoff-producing conditions on the distributed branch.

[Study design](work-packages/20261231-daily-codec-design/package.md) ·
[Research plan and decision criteria](exec-plans/20261231-daily-codec.md) ·
[Proposed decoder contract](specifications/SPEC-DAILY-CODEC.md)

| Package | Question | Evidence needed |
|---|---|---|
| DC0 | What resolution and storage do we need? | Distributed synthetic sensitivity study, whole-file budget, preregistered panels, clock and mask fixtures |
| DC1 | How often does one start lose important information? | Storm census, midnight and multiple-start examples, regional arrival lags |
| DC2 | Can we reproduce the reference forcing? | Rust decoder prototype, exact hourly controls, Forest equivalence fixtures |
| DC3 | Which timing and shape fields earn their bytes? | Lossy hourly weights, adaptive precision, D0–D6 and sparse exceptions at matched size |
| DC4 | What other hourly weather matters? | Temperature, humidity, solar and wind comparisons with identical rain |
| DC5 | What was lost before compression? | Native gauges, hourly aggregation and separate subhourly estimation tests |
| DC6 | Do errors matter for hydrology? | Paired hillslope, snow, erosion and routed watershed simulations |
| DC7 | Can the decoder serve real runs efficiently? | Frozen candidate, external crate build, throughput and random-access benchmarks |
| DC8 | Does it transfer? | Locked independent confirmation, all-station accounting and HTML decision report |

## Reproducible climate database builds

Make the GHCN v4 and SNOTEL v3 databases reproducible offline from
a clean checkout and a portable input snapshot. Preserve the current
archives and caches until independent recovery is proven. Follow the
[build specification](specifications/SPEC-CLIGEN-BUILD.md) and
[execution plan](exec-plans/20261230-cligen-build.md).

[B0](work-packages/20261230-cligen-build-b0/package.md) froze the reference signatures and disk budget.
[B1](work-packages/20261230-cligen-build-b1/package.md) verified the Rust engine on synthetic stations.
[B2](work-packages/20261230-cligen-build-b2/package.md) verified the portable snapshot offline.
[B3](work-packages/20261230-cligen-build-b3/package.md) reproduced all GHCN scientific tables and verified the changed source hashes.
[B4](work-packages/20261230-cligen-build-b4/package.md) reproduced all 652 SNOTEL station signatures and verified the six summaries by serial recalculation.
[B5](work-packages/20261230-cligen-build-b5/package.md) rebuilt the pair from relocated inputs and reused all 24 stages. All 1,729 hourly station signatures matched.
[B6](work-packages/20261230-cligen-build-b6/package.md) verified targeted fixture changes and recovery after cleanup of a disposable national store.

Keep the new pair private. The verified GHCN source digests and SNOTEL
serial reductions differ from strict B0. Preserve the historical releases.
For future national input revisions, map station, donor and grid dependencies
to individual partitions before relying on station-level incremental builds.

## Observed U.S. hourly forcing

Use the [SNOTEL climate v3 archive](work-packages/20261230-snotel-porter/package.md) for retrospective station research. Validate timing with more direct hourly gauges. Check PRISM gauge dependence, strong winds, prolonged zero humidity, SWINV energy bias and concurrent outages in Alaska before making transfer claims. Validate the Dsb correction factors against independent subhourly rainfall, particularly outside the warm season. Keep the unmasked data out of validation. The existing holdouts are spent.

Extend the [Rust hourly imputation engine](work-packages/20261228-ghcnh-imputation/package.md)
for 1980–2025. Freeze station and time exclusions and test gauge lags
against the [regional storm controls](work-packages/20261228-ghcnh-imputation/artifacts/regional-development.md).
Evaluate wet-spell recovery, heavy rain, station water balance, auxiliary
forcing and uncertainty before daily delivery.
Keep external comparisons isolated under
the [fresh-agent protocol](work-packages/20261228-ghcnh-imputation/benchmark-dispatch.md).
Interpret the [timed 41-site hourly benchmark](work-packages/20261228-ghcnh-imputation/artifacts/hourly-comparison.md) separately from daily delivery.
Use the [chained imputation results](work-packages/20261228-ghcnh-imputation/artifacts/epistat-results.md) to check wet recall and volume bias in long gaps.
Retain T14 with T13 fallback as the selected candidate. The [64-station validation](work-packages/20261228-temperature-validation/results.md) found mixed hourly evidence for T14. Address midnight continuity on development data. Disclose possible reuse of station observations in PRISM and ERA5 when reporting retrospective accuracy.
Keep partial PRISM switching experimental after the [six-hour taper trial](work-packages/20261228-air-taper/results.md). Any replacement must jointly check changes at the switch, adjoining hours and daily extrema on separate dates.
Freeze independent evaluation before national confirmation. Reserve
1996–2025 for future normals and station parameter generation.
Use the [national climate database](work-packages/20261229-station-national/package.md) for station reads. Evaluate sensitivity to screening, solar anomalies, storm draws and short records before operational use. Keep unmasked station data out of imputation benchmarks.
Use the [rebuilt precipitation archive](work-packages/20261230-ghcn-rain-rebuild/package.md) for expanded retrospective profiles. Investigate weak hourly timing on large daily adjustments before using estimated peaks as event intensities. Use the [precipitation assessment](work-packages/20261230-ghcn-rain-o7/results.md) for performance evidence. Keep monthly evidence and peak grades distinct. Track false wet estimates and wet-spell frequency when adding proportional controls. Investigate selective rain reporting in incomplete blocks and verify the Indian Springs outlier. Keep heavy-storm peak bias separate from monthly depth.
Keep [I0 hourly peak adjustments](work-packages/20261229-hourly-peaks/results.md) external to generation. Check physical recovery against independent subhourly records before extending to unsupported climates.
Keep Fullhart for supported stations after the [I7 station test](work-packages/20261229-hourly-peaks-i7/results.md). Test TimePk and summer peak bias on longer records with fresh confirmation. Evaluate [I6 multiple pulses](work-packages/20261229-hourly-peaks-i6/results.md) separately for WEPP-Forest replay against uniform forcing.
Keep the [R2 rate model frozen](work-packages/20261229-rate-validation/results.md) pending stronger independent evidence on distribution accuracy. Retain I3 for trajectories.
Follow the [campaign plan](exec-plans/20261226-ghcn.md).

## Combined GHCN and SNOTEL explorer

Build [one research explorer](specifications/SPEC-STATION-EXPLORER.md) for
the two station climate archives. Follow the [execution plan](exec-plans/20261230-station-explorer.md)
and [package acceptance tests](specifications/SPEC-STATION-EXPLORER.md#work-packages).

1. **E2** adds a calendar and hourly inspection to the [station profiles](work-packages/20261230-station-explorer-e1/package.md).
   **E3** compares stations across networks over common periods.
2. In parallel, **Q3** evaluates whether the [validation evidence](work-packages/20261230-station-explorer-q2/package.md)
   supports grades. Obtain independent review and keep the evidence visible
   even if grades are withheld.
3. **E4** verifies the static build, downloads, version history and methods
   against both archives. Keep public hosting separate.

## 2027 US station database and stochastic forcing

**Prioritize WEPP-Forest Harder–Pomeroy sensitivity studies with the
[six Tahoe test climates](work-packages/20261225-a4e-stochastic-qualification/artifacts/replay.md).**
Use the two [v2 controls](work-packages/20261225-us-2027-handoff/package.md)
as anchors. Read the paired quality disclosures for each application.
Use 2027.b6.7 provisionally. The operator accepts the measured 30-year
precipitation departure and regional sample for this stage. Document
coverage limits and revisit NOAA partial duration series for storm
intensity later. B6 hosting and A4d physical qualification remain separate.

Estimate contemporary station climate and quantify how well each monthly
target is known. Keep the 2015 collection, production defaults and existing
Parquet v2 interfaces unchanged. The 2027 designation identifies the release.
Use 1996–2025 for [updated 30-year normals](work-packages/20261224-us-2027-b310/package.md).
Keep 1991–2020 as the comparison window. The [B1 and B2 audit](work-packages/20261224-us-2027-b1-b2/package.md)
supports development on explicitly eligible fields and dates. Independent
uncertainty calibration remains on hold. All 111 geographically withheld
candidates have potential PRISM exposure in the historical predictor
inventories or sampled daily inputs. Before calibration obtain
field-specific exclusion evidence or an independent point network with
documented location histories. Preserve the split and restrict evaluation
records to the authorized B5 comparison and exact replay. Do not infer independence from product agreement.

[B3a and B3b](work-packages/20261224-us-2027-b3a-b3b/package.md) supply
a complete provisional inventory and [two sets of flags](work-packages/20261224-us-2027-b3a-b3b/artifacts/flags.csv).
The selected rain correction improved fit-block averages but worsened
1,156 monthly B3 flags. B4 exposes both passes, 92 unresolved stations,
retentions and missing diagnostics. Follow the [B4 handoff](work-packages/20261224-us-2027-b3a-b3b/artifacts/replay.md).

The [B4 archive and explorer](work-packages/20261224-us-2027-b4/package.md)
are ready for local inspection. [Preview and replay](work-packages/20261224-us-2027-b4/artifacts/replay.md)
preserve the provisional 2027.b4.1 station links. The [paired comparison](work-packages/20261224-us-2027-b4/artifacts/results.md)
shows 55 station promotions and 75 demotions on unchanged support.
Agreement does not qualify the withheld gauges for independent testing.

The [B5 evidence](work-packages/20261224-us-2027-b5/artifacts/results.md)
supports B6 engineering and rights review only. The selected rain blend
improved average transfer but exceeded the wet-day skew safeguard.
Preserve both passes, retain unresolved exclusions and show the generator
diagnostics separately from observed errors. Keep the 2027 collection
provisional and opt-in. No default change or accuracy claim follows.

The [B5a–B6 notebook and release package](work-packages/20261224-us-2027-b5a-b6/package.md)
preserves B3.1 and the opt-in B3.2 experiment. Excluding Daymet from
precipitation worsened scaled error by 15.6% above 0 mm and improved it
by 12.0% at ≥1 mm. [Both tests failed](work-packages/20261224-us-2027-b5a-b6/artifacts/results.md).
Keep the threshold and safeguards fixed. Update the chronological decision
log with evidence and limitations for every future station revision.

The [B3.3 investigation](work-packages/20261224-us-2027-b33/artifacts/results.md)
found that matching monthly depth still left excessive wet-day mean errors.
[B3.4](work-packages/20261224-us-2027-b34/artifacts/results.md)
found opposite effects of removing Daymet at the two thresholds. Leaving
gridMET out improved rain after wet days at both thresholds but worsened
rain after dry days above zero. [B3.5](work-packages/20261224-us-2027-b35/artifacts/results.md)
then omitted gridMET only from P(W/W). Combined error fell 4.88% above
zero and 1.92% at ≥1 mm. The second gain missed the required 2%.
The [operator decision](work-packages/20261224-us-2027-b36/package.md)
promoted B3.5 for development with the original failure on record.
Retain B3.1 for release comparisons and agreement cutoffs.

[B3.6](work-packages/20261224-us-2027-b36/artifacts/results.md) divided
monthly PRISM and gridMET depth by the B3.5 wet-day count. Total errors
fell at both thresholds. At ≥1 mm the count still exceeded observations
and wet-day mean error rose 14.99%. [B3.7](work-packages/20261224-us-2027-b37/artifacts/results.md)
then used PRISM wet frequency with B3.5 persistence. Error in rain after
dry days increased at both thresholds.

[B3.8](work-packages/20261224-us-2027-b38/artifacts/results.md) adjusted
wet-day frequency and persistence together while preserving B3.6 monthly
targets. Combined error fell 5.80% above zero and 28.05% at ≥1 mm against
B3.5. All four development comparisons passed. Above zero, the wet-day
mean error at the 95th percentile grew 6.76% and annual precipitation
remained high by 12.21 mm on average. The [operator promotion](work-packages/20261224-us-2027-b38-promotion/package.md)
now makes B3.8 the provisional explorer model. The [station summary](work-packages/20261224-us-2027-b38-summary/package.md)
shows monthly normals and the staged release parameters. Preserve all
reserved partitions.

[B3.9](work-packages/20261224-us-2027-b39/artifacts/results.md) found 103
of 111 withheld candidates on sampled PRISM daily precipitation rosters.
All eight others matched 1981–2010 predictor inventories. The operator accepts shared inputs
for provisional analysis. Retain the [qualification protocol](work-packages/20261224-us-2027-b39/artifacts/design.md)
for future independent claims. No additional gauge work is required
for regional comparisons.

The [regional comparison](work-packages/20261224-us-2027-b38-promotion/artifacts/results.md)
uses 2,416 matched locations, including a separate view of 93 withheld
locations without their observations. Prioritize the seasonal and regional
patterns in totals, wet days and temperature. Examine differences where
PRISM moves in the opposite direction to the other grids relative to 2015.
Historical periods are unknown. No time trend follows from this contrast.
Keep B3.1 for agreement cutoffs. The [new snapshot and replay](work-packages/20261224-us-2027-b38-promotion/artifacts/replay.md)
preserve both earlier versions.

The [updated normals](work-packages/20261224-us-2027-b310/artifacts/results.md)
move B3.8 to 1996–2025 in 2027.b6.3. The [positive-event revision](work-packages/20261225-us-2027-positive-events/package.md)
in 2027.b6.4 removes the event count cutoff in the current window.
The [location review](work-packages/20261225-us-2027-elevations/package.md)
in 2027.b6.5 recalculates 79 stations using the reviewed US 2015 catalog.
The [full-series revision](work-packages/20261225-us-2027-single-source/package.md)
in 2027.b6.6 uses the available grids for precipitation, blends three
dew-point estimates and marks single-source estimates S. Only comparable
months enter the warning rate. Agreement thresholds remain fixed.
The [dew-point investigation](work-packages/20261225-us-2027-dew-point/package.md)
in 2027.b6.7 replaces the three-grid dew-point blend with 75% PRISM and
25% gridMET. Either source can stand alone. Daymet supplies dew point
where both are absent. Earlier snapshots remain available.
Use the 2,416 common stations for the updated period comparison. Keep original 1991–2020 investigations separate.
The Southeast withheld locations show small precipitation increases
in PRISM and gridMET and a decrease in Daymet. Keep the [station source charts](work-packages/20261224-us-2027-station-charts/package.md)
in private review builds only.

| Stage | Work | Exit evidence |
|---|---|---|
| **B6 · Hosted publication** | Provision an isolated runner, stage all eight reviewed bundles and [deploy from main](work-packages/20261225-us-2027-handoff/artifacts/publication.md). | Verify hosted downloads against pinned digests, all eight station links and project replay. Keep the provisional snapshots opt-in. |

### Complete coverage and visible quality

Use only the 298 fit candidates for development, including comparisons
across held-out blocks within fit. Freeze each method before applying it
catalog-wide. Use eligible grid predictors and metadata for that application.
Keep the 76 calibration point records sealed. B5 used 35 evaluation
candidates with separate approval. Never tune on their results. Preserve [B1/B2 masks and roles](specifications/SPEC-US-2027-EVIDENCE.md).
Catalog coverage confers no permission to fill missing observations.

Record source support, raw and adjusted values, terrain offsets, exclusions
and effective weights. For weighted estimates require nonnegative weights
summing to one over eligible inputs. Flag suspect outliers and require
corroboration before excluding plausible extremes. Reconcile wet-day
transitions and conditional depth together, including sensitivity to the
wet threshold. Retain historical storm and wind fields where necessary.

Use [agreement v1](specifications/SPEC-US-2027-AGREEMENT.md) for the map
and the 12-parameter by 12-month station heatmap. C is typical for B3.1.
Keep its exact station boundaries and all 144 field-month boundaries fixed
throughout the 2027 series. The [1996–2025 correction](work-packages/20261224-us-2027-period-fix/package.md)
excludes the period difference from the score. Never refit the curve to a new version, region
or map selection. Show S (single source), E (historical only) and U
(unresolved) separately.
Retain the [original B3 flags](specifications/SPEC-US-2027-B3.md#descriptive-flags),
reasons, raw and adjusted values and discrepancy measurements for inspection.

Report grade distributions and paired promotions and demotions alongside
changes in coverage, absolute discrepancies and the responsible algorithm
revision. Distinguish gains on common evidence from a change in available
inputs. An improved method can raise the share of A and B stations.

Track independence separately from grade. Report product spread, terrain
sensitivity, record variability and location uncertainty separately where
estimable. Show missing diagnostics explicitly. Allow large discrepancies
to remain visible with flags. These diagnostics cannot establish confidence
intervals or justify relaxing a generator acceptance limit. Before any
independent calibration, freeze coverage, maximum interval width and
absolute error criteria by field. Test them only on qualified evidence.

### Versioned replay and station links

Follow the [B3 identity contract](specifications/SPEC-US-2027-B3.md#immutable-identities). Preserve the B4 routes and
use the [pinned project adapter](specifications/SPEC-US-2027-B6.md#local-project-cli). Each release binds the collection, database revision
and digest, exact station filename, parameter digest, reconciliation revision
and source manifest. Preserve old releases. WEPPcloud links must resolve
the project's original station view even after a newer revision ships.
For example, a static route could use
`stations/?collection=us-2027&version=2027.1&station=id106388.par`.
Offer comparison with a newer revision as an explicit action.

At project creation, resolve Config Builder selections once and persist the
executable release, platform and digest, generation profile and algorithm
revision, station identity, exact effective station bytes after localization,
RNG scheme and burn, [effective runspec](specifications/SPEC-RUNSPEC.md),
auxiliary input identities and output schema. Retain the referenced artifacts.
Verify hashes on replay and fail clearly on missing or mismatched inputs.
An explicit upgrade creates a new record and preserves the old one.
Test replay after defaults change, including missing and mismatched artifacts.

## Active queue

**Stochastic weather follow-up.** Use [quality disclosures](specifications/SPEC-A4E.md)
for research choices. Preserve the [A4d HOLD and original criteria](work-packages/20261224-a4d-stochastic-evaluation/artifacts/results.md).
Before testing time-varying humidity, agree with WEPP-Forest on vapor
pressure units, bounds and timing across receiving hours and day changes.
For independent skill estimates, identify colocated observations of
temperature, moisture, precipitation, radiation and phase with documented
lineage.

[WEPPpy K10 and release 6.0.1](work-packages/20261224-k10-release/package.md) — qualify, publish and verify.

**Dedicated CLIGEN runners.** Keep activation off until the host owner
demonstrates disposable VM isolation and single-job cleanup on the shared
machines. Follow the [routing plan](exec-plans/20261223-ci-zenodo-governance.md#2-protect-main-and-qualify-trusted-execution).
The [consumer review](work-packages/20261223-ci-zenodo-governance/artifacts/sidecars.md)
leaves wepppy integration and production selection deferred.

**Operator direction 2026-07-15: continue stochastic climate-generator
development, retire the stopped A8c runtime first, and replace incremental
candidate rescue with a calibration-first successor family.** Further file I/O,
openWEPP, WEPPcloud, PyO3, and other consumer integration remain deferred;
it is not a prerequisite for this research sequence.

**Operator direction 2026-07-16: execute A10 as one cohesive package per
planned milestone, `A10M0` through `A10M9`.** Ordinary iteration remains inside
its owning milestone package; a failed gate does not automatically create an
ad hoc suffixed rescue package. This supersedes the reviewed plan's original
single-package topology without changing milestone order, scientific rules,
or confirmation access.

The required A10M0 predecessor freeze completed on 2026-07-16 with
`A10M0-PREDECESSORS-FROZEN`. It hashed 20 governing authorities, hydrated and
replayed the A9d LFS evidence without changing its hold, preserved the
confirmation firewall, and froze A10M2's one-GPU-hour ceiling. Its accepted
record is the
[A10M0 work package](work-packages/20260716-a10m0-dispatch-predecessor-freeze/package.md).

A10M1 completed on 2026-07-17 with `A10M1-CORPUS-READY`. Its accepted v2
surface freezes 1,200 Daymet fit plus 240 tile-held validation locations across
six regimes and 351 nonleaking tiles, 24 eligible USCRN daily plus 14 event
stations, 32 inherited development objects, exact calendar/missingness and
fit-only normalization surfaces, and a 98-object / 223,799,545-byte offline
transfer manifest. The first Daymet selection remains explicit failed evidence:
its leakage audit found cross-frame role disagreement in boundary tiles, so v2
excluded all four ambiguous tiles and restored quotas from prepublished,
role-labeled surplus without reading values or reacquiring data. Confirmation
target access remained false. The accepted record and downstream restrictions
are in the
[A10M1 work package](work-packages/20260717-a10m1-corpus-role-freeze/package.md).
A10M1 and the later A10M2 completion now satisfy both A10M3 entry conditions.

The
[A10M2 Lemhi GPU integration and restartability readiness](work-packages/20260716-a10m2-lemhi-gpu-integration/package.md)
executed on 2026-07-16 and closed at `EXECUTED-HOLD-CUDA-ENVIRONMENT`.
It proved the supervised SSH path, I-CREWS-priority `gpu-icrews`
authorization, typed L40 allocation, driver/toolkit identity, and Ceph/XFS
storage split. Its first J1 exposed a login/compute module-registry mismatch;
after a published amendment, CUDA 12.8 `nvcc` reached but crashed its host
`gcc` by `SIGILL` and reported an unsupported host OS. The two attempts used
20 requested GPU-minutes and one second of actual allocation. The fail-closed
ladder correctly left J2--J4b unsubmitted and cleaned the exact remote run.

At that terminal, A10M3 was not authorized. The operator explicitly
authorized the
[A10M2D1 Lemhi CUDA drift diagnostic](work-packages/20260716-a10m2d1-lemhi-cuda-drift-diagnostic/package.md)
on 2026-07-16; it completed at `A10M2D1-ROOT-CAUSE-LOCALIZED`. One six-second
L40 job proved that `node03` is AMD EPYC without the tested AVX-512 features,
while the Intel login host defaults to a `linux-skylake_avx512` Spack GCC and
runtime. That ambient compiler and its login-built RPATH-bearing binary die by
`SIGILL` on `node03`; explicit OS GCC 8.5 and advertised GCC 11.2 both compile
and pass the unchanged CUDA 12.8 smoke from either build side. Compute-node
Lmod also still cannot resolve the login-visible CUDA module. The simplest
observed correction is direct CUDA 12.8 plus explicit `/usr/bin/g++`, pending
administrator support. A10M2 remains immutable; its corrective continuation
is recorded separately.

The operator authorized the
[A10M2D2 rmm-to-Lemhi SCP characterization](work-packages/20260716-a10m2d2-rmm-lemhi-scp-characterization/package.md),
which completed on 2026-07-16 at `A10M2D2-SCP-EXPECTATIONS-FROZEN`. All 27
registered integrity verdicts passed across 4.849 GiB of logical traffic with
exact cleanup and no Slurm/GPU use. Sustained warm-path rates were 10.054
MiB/s upload and 4.727 MiB/s download. A 1,024-file tree was 40.16 times slower
to upload and 14.14 times slower to download than its tar archive; A10 should
bundle small immutable objects. Interrupted SCP exposed an incomplete object
at its requested name, while the installed rsync pair resumed and verified it.
Routine single archives up to about 10 GiB are reasonable in the observed
window; about 50 GiB or larger warrants resumable or administrator-supported
managed transport investigation. The Globus CLI was absent and per-account
quota remained unproven, so neither finding may be inferred from shared Ceph
capacity. Later time-window replication and real artifact sizes remain
explicit follow-up rather than assumptions.

Stage 2 was the required forward M2 readiness gate: verify Ceph-to-job-local
staging, representative shard layout, bounded local read, durable-class
checkpoint copy-back, cache fallback, and exact local cleanup. The A10M2
completion satisfied it inside C1-02 using A10M1's full accepted manifest.
Every staged and copied-back object was hash verified. Its measured rates are
warm-cache diagnostics because the required durable hash pass preceded timed
copies; they are not cold-path or training-throughput claims.

The operator scaffolded and executed the bounded
[A10M2 completion package](work-packages/20260717-a10m2-completion/package.md)
on 2026-07-17. It closed at `A10M2-COMPUTE-READY` while preserving the
original A10M2 hold and D1/D2 evidence. It proved direct CUDA 12.8 with OS
GCC, hashed offline Python 3.8.11 / PyTorch 2.4.1+cu124 reconstruction,
one-L40 framework behavior, the full 98-object stage-2 path, two-L40
NCCL/DDP, and Slurm signal/checkpoint/manual-resume equivalence. Seven
allocations used 53 requested and 2.0167 actual GPU-minutes; the exact remote
run was removed after verified evidence retrieval. With A10M1 already ready,
the original A10M3 entry conditions were satisfied; the later operator
direction below adds two operational prerequisites. Confirmation access
remains prohibited.

**Operator direction 2026-07-17: insert an extensible Lemhi workflow toolkit
and a CPython 3.11 smoke gate before A10M3.** The required forward sequence is
now:

1. **Complete (2026-07-17):** execute the
   [A10 Lemhi toolkit foundation](work-packages/20260717-a10-lemhi-toolkit-foundation/package.md)
   against the authoritative
   [toolkit specification](specifications/SPEC-LEMHI-AGENT-TOOLKIT.md);
2. **Complete (2026-07-17):** the
   [CPython 3.11 Lemhi smoke package](work-packages/20260717-a10-lemhi-python311-smoke/package.md)
   uses the toolkit, a pinned Linux x86-64 runtime, offline dependency
   reconstruction including NumPy, and a bounded one-L40 validation, and
   reached `A10-LEMHI-PY311-SMOKE-READY`; and
3. **Complete (2026-07-17):** A10M3 reached `A10M3-DESIGN-FROZEN` after
   binding
   canonical configuration `lemhi-a10-py311-l40-v1` and semantic SHA-256
   `0b1115a6801259c62d9550c877a3c49a897319348ba1c2027be0d9c4f77c1179`
   under
   [SPEC-LEMHI-CANONICAL-CONFIGURATION](specifications/SPEC-LEMHI-CANONICAL-CONFIGURATION.md).

This ordering does not revoke `A10M1-CORPUS-READY` or
`A10M2-COMPUTE-READY`; it adds operational prerequisites before the scientific
milestone. Foundation execution reached `LEMHI-TOOLKIT-FOUNDATION-READY` using
deterministic local fixtures and a recording command adapter; it performed no
remote write or allocation. The smoke package subsequently authenticated 19
CPython, standard-library, native-linkage, NumPy, PyTorch, CUDA, one-L40,
offline-install, and cleanup gates under the toolkit. Its three single-attempt
runs used 60 requested and 4.75 actual GPU-minutes; the first two are retained
harness failures, and the final run passed in 100 seconds. All exact remote
roots were removed. A10M3 subsequently froze the research model, fit,
generation, benchmark, selector, and 560-L40-GPU-hour ceiling without a cluster
allocation or candidate/confirmation access. The accepted stack is the current
canonical A10 Lemhi single-L40 Python configuration; A10M2's Python 3.8 stack
is legacy explicit-only and cannot be selected automatically.

**Complete (2026-07-17):** A10M4 reached
`A10M4-QUALIFICATION-READY` after a bounded one-L40 qualification of the real
A10M1 loader, the smallest frozen N0 configuration, exact checkpoint/restart,
stateless nested generation, portable CPU export, the full 12-row benchmark,
and cleanup. The successful job passed all 20 structured gates in 628 seconds.
Ten qualification allocations plus one recovery allocation used 1,205
requested GPU-minutes and 48.62 elapsed single-GPU minutes, within the
40-GPU-hour ceiling. All failed implementation hypotheses and prospective
amendments remain in the
[A10M4 package](work-packages/20260717-a10m4-one-l40-qualification/package.md).
No development or confirmation target series was read, no fitted weights were
retained, and the diagnostic timing ratios received no selector classification.

**Complete (2026-07-17):**
[A10M4O1 operational hardening](work-packages/20260717-a10m4o1-lemhi-operational-hardening/package.md)
reached `A10M4O1-TOOLKIT-HARDENED` through local injected fixtures with no
remote action or allocation. Toolkit revision 2 now freezes an all-v2
provider/record stack, complete native toolchain closure, `--export=NONE`
deterministic environments, toolkit-recoverable job-local supervision and
reserved recovery, raw-before-projection evidence, immutable authority
revisions with ledger checkpoints and pre-spend accounting reconciliation,
integer transfer telemetry, and append-only within-run asset manifests. All 23
historical foundation tests and 21 hardening tests pass. Canonical v1 remains
byte-immutable status-at-issuance history.

The package published immutable successor semantics
`lemhi-a10-py311-l40-v2-candidate` at SHA-256
`5addee9c5db3592ee247eab2b5266ed5567fd9aaf24ed78dcb321ecbb001e22d`.
It created no smoke attestation or designation. The frozen 5x/10x runtime
criteria remain unchanged and require a separate prospective scientific
decision.

**Hold (2026-07-17):** the bounded
[canonical-v2 smoke package](work-packages/20260717-a10-lemhi-canonical-v2-smoke/package.md)
reached `HOLD-A10-CANONICAL-V2-SMOKE-ENVIRONMENT-CLOSURE`. Its one authorized
primary allocation failed before job-local root creation or Python import:
Slurm `--export=NONE` still presented at least one prohibited ambient
Python/loader variable, so the entry guard failed closed. A separately
reserved exact-node recovery allocation proved `JOB_LOCAL_ABSENT`; both jobs
settled and the marker-bound durable root was removed. The candidate remained
immutable and no smoke attestation or designation was created.

**Hold (2026-07-17):** the
[environment-closure successor smoke](work-packages/20260717-a10-lemhi-canonical-v2-environment-closure-smoke/package.md)
proved the environment remedy and passed all 27 compute/operational gates, but
final candidate audit found a regenerated Cargo-vendor gzip timestamp and
therefore a hash mismatch. It emitted no attestation.

**Complete (2026-07-17):** the
[exact-asset successor smoke](work-packages/20260717-a10-lemhi-canonical-v2-exact-asset-smoke/package.md)
reached `A10-LEMHI-CANONICAL-V2-SMOKE-READY`. Both candidate-level asset
firewalls and all 27 compute/operational gates passed; job `1013866` completed
in 236 seconds on one L40, exact cleanup passed, and immutable attestation
`5caf106...` binds the candidate semantic hash. The candidate is attested but
not current.

**Complete (2026-07-17):** the local-only
[canonical v2 designation](work-packages/20260717-a10-lemhi-canonical-v2-designation/package.md)
reached `A10-LEMHI-CANONICAL-V2-DESIGNATED`. Designation revision 1 points to
the smoke-attested v2 candidate and records v1 as superseded without editing
either immutable configuration or the attestation.

**Complete (2026-07-17):**
[A10M4O2 Lemhi toolkit operational acceptance](work-packages/20260717-a10m4o2-lemhi-toolkit-acceptance/package.md)
reached `A10M4O2-LEMHI-TOOLKIT-ACCEPTED`. A live no-allocation abort, one
successful L40 job, one authenticated controlled failure, and the first-class
exact-node recovery lifecycle passed. Jobs `1013867`–`1013869` used 6
requested GPU-minutes, 8 elapsed GPU-seconds, and 3 per-job ceiling-rounded
GPU-minutes; scheduler identities, the ledger, evidence, job-local absence,
both durable roots, and final cleanup reconcile.

**Authorized operational expansion (2026-07-19):** one living
[ExecPlan](exec-plans/20260719-a10-multi-l40-qualification.md) governs local
[A10M5O1 multi-L40 toolkit hardening](work-packages/20260719-a10m5o1-multi-l40-toolkit-hardening/package.md)
followed by bounded live
[A10M5O2 canonical multi-L40 qualification](work-packages/20260719-a10m5o2-canonical-multi-l40-qualification/package.md).
This additive track validates exact typed-GRES accounting and single-node
one/two/four-L40 correctness, failure handling, scaling, and cleanup. It does
not replace the single-L40 canonical default, reopen the held scientific
trajectory, or authorize A10M6.

**Complete corrective successor (2026-07-19):**
[A10M5O1R1 evidence-token projection hardening](work-packages/20260719-a10m5o1r1-evidence-token-projection-hardening/package.md)
reached `A10M5O1R1-EVIDENCE-PROJECTION-READY` after PyTorch `torchrun` emitted a
reserved-looking diagnostic placeholder during A10M5O2 collection. Projection
revision 4 escapes and counts raw placeholders before typed sanitization. No
job retry or new allocation was needed; A10M5O2 resumes from retained raw
evidence.

**Complete operational expansion (2026-07-19):**
[A10M5O2 canonical multi-L40 qualification](work-packages/20260719-a10m5o2-canonical-multi-l40-qualification/package.md)
reached `A10M5O2-MULTI-L40-OPS-READY` with jobs `1014018`–`1014021`.
Canonical one-, two-, and four-L40 NCCL/DDP/checkpoint operation, controlled
rank failure, accounting, evidence, and cleanup passed on node03. The separate
performance result is `SINGLE-GPU-PREFERRED`. Under ADR-0008, one and two L40s
are the normal Lemhi capacities; three/four-L40 work requires a frozen,
measured concurrency justification before authority or reservation.

**Completed diagnostic successor (2026-07-19):**
[A10M5O2D1 L40 interconnect diagnostic](work-packages/20260719-a10m5o2d1-l40-interconnect-diagnostic/package.md)
reached `A10M5O2D1-L40-INTERCONNECT-CHARACTERIZED`. All pairs support and use
NCCL P2P at two ranks (14.5–20.1 GB/s at 128 MiB), but NCCL disables P2P for
the full four-rank group and selects host shared memory (~1.15 GB/s), matching
the explicit P2P-disabled control. Four-L40 operational correctness remains
available, while performance use is held pending a supported remedy.

**Hold (2026-07-17):**
[A10M5 bounded GPU screen](work-packages/20260717-a10m5-bounded-gpu-screen/package.md)
reached `HOLD-A10-NO-VALID-NEURAL-FIT`. All twelve frozen seed-147031 rows
completed. Eleven passed every gate except the unchanged 2 GiB CPU-export RSS
safeguard; one also failed timing dispersion. All worst runtime ratios passed
at 3.7073--4.2595, but isolated export RSS was 3.09--3.13 GiB. Zero N0 and zero
N1 configurations promoted. Protected development and confirmation roles
remain unread; A10M6 is not authorized.

**Complete (2026-07-18):**
[A10M5R1 canonical CPU export memory remedy](work-packages/20260717-a10m5r1-cpu-export-memory-remedy/package.md)
reached `A10M5R1-EXPORT-REMEDY-READY`. A10M5's 3.09--3.13 GiB result inherited
the training parent's historical `ru_maxrss` across fork/exec; clean one-core
workers measured 521--525 MB steady RSS and 628--635 MB external maximum. R4
reproduced all twelve retained candidate hashes, cold load, dispersion, and
runtime gates, then closed canonical toolkit v2 with exact cleanup. No model,
dependency, threshold, or protected-role access changed.

**Complete (2026-07-18):**
[A10M5R2 corrected CPU export development screen retry](work-packages/20260718-a10m5r2-corrected-cpu-export-screen/package.md)
reached `A10M5R2-PROMOTIONS-READY`. All twelve single-attempt rows passed the
unchanged screen and exact A10M5 identity replay. Fresh CPU workers measured
559--569 MB `VmHWM` and 645--677 MB external maximum RSS; all runtime ratios
passed at 3.6725--4.2221. The frozen selector retained L64 lognormal depth-2
and depth-3 anchors for both N0 and N1. Jobs used 6,107 elapsed GPU-seconds and
108 rounded GPU-minutes; recovery was not invoked, protected roles remained
sealed, and exact cleanup/close passed. These anchors are operational inputs,
not final scientific selections.

**Operator direction 2026-07-18: refine candidate family and capacity on the
accepted corpus before spatial expansion, and require realized temporal plus
spatial evidence before promotion.**
[ADR-0005](decisions/0005-a10-refinement-before-spatial-promotion.md) and
[SPEC-A10-REFINEMENT-TRAJECTORY](specifications/SPEC-A10-REFINEMENT-TRAJECTORY.md)
freeze the successor sequence:

1. **Complete:** execute A10M5R2 without changing its twelve-row correction
   boundary;
2. **Complete through corrective reconciliation:**
   [A10M5R3](work-packages/20260718-a10m5r3-candidate-family-capacity-knee/package.md)
   produced a valid 18-row lognormal P1/P2 matrix but honestly held on fresh-
   authority attempt-count overflow; zero-allocation
   [A10M5R3R1](work-packages/20260718-a10m5r3r1-evidence-reconciliation/package.md)
   authenticated and accepted only the corrected evidence, recovered typed
   projection and exact cleanup, and issued `A10M5R3R1-CAPACITY-PAIR-READY`;
3. **Corrective prerequisite complete; fresh adjudication frozen:**
   [A10M5R4](work-packages/20260718-a10m5r4-realized-temporal-adjudication/package.md)
   held before generated-output access because the required independently
   versioned stochastic-plus-PRISM comparator was not yet an accepted asset;
   [A10M5R4R1](work-packages/20260718-a10m5r4r1-stochastic-prism-comparator/package.md)
   published and validated the independently versioned, Cargo-distributed
   stochastic-plus-PRISM comparator; resume realized calendar-month and
   interannual adjudication under fresh
   [A10M5R4R2](work-packages/20260718-a10m5r4r2-realized-temporal-adjudication/package.md)
   reproduced the accepted checkpoint and metrics exactly but held because
   outer TorchScript archive bytes were not a reproducible reconstruction
   identity. Resume the unchanged value-blind six-regime temporal hypothesis
   under corrective A10M5R4R2R1 with checkpoint-payload and semantic-record
   identity gates; the corrective package is scaffolded as
   [A10M5R4R2R1](work-packages/20260718-a10m5r4r2r1-reconstruction-identity-remedy/package.md)
   and reconstructed all six models exactly under a package-scoped authority,
   but held on an out-of-range local bootstrap year label after clean toolkit
   closure. Zero-allocation
   [A10M5R4R2R1R1](work-packages/20260718-a10m5r4r2r1r1-evaluation-year-axis-remedy/package.md)
   exposed year 2600 as a nonleap century before score publication; zero-
   allocation
   [A10M5R4R2R1R2](work-packages/20260718-a10m5r4r2r1r2-leap-century-remedy/package.md)
   completed the unchanged score from the exact retained matrix. Two full
   scoring runs were byte-identical, but neither P1 nor P2 passed temporal
   noninferiority: their 90% upper bootstrap median-ratio bounds were 2.595
   and 2.565 and their maximum regime ratios were 3.783 and 3.950. It issued
   `HOLD-A10-NO-TEMPORALLY-ELIGIBLE-CAPACITY` with an empty retained set;
4. **Not authorized:** A10M5R5 spatial corpus acquisition, because its entry
   condition requires at least one temporally eligible capacity;
5. **Not authorized:** A10M5R6 spatial comparison, because no capacity was
   retained; and
6. **Not authorized:** A10M6 architecture/runtime promotion.

The N3/elevation expansion remains deliberately downstream of the broad
capacity knee and temporal gate. The temporal gate's empty retained set stops
that sequence; a new model-family or architecture search would require a new
operator scientific direction and package rather than post-result rescue. The
existing auxiliary terms named monthly precipitation and annual dispersion are
training regularizers, not realized ensemble evidence, and cannot satisfy
A10M5R4.

**Operator direction 2026-07-18: identify a new model architecture through a
prospective structural diagnostic.** A10M5R7 froze a same-weight comparison of
accepted open-loop, observation-conditioned, and generated-feedback inference,
component residual attribution, a least-complex deterministic architecture
decision, and conditional unchanged temporal adjudication. Its R0 allocation
held on an observation-shard path defect after 172 seconds; no scientific
result was read. Corrective
[A10M5R7R1](work-packages/20260718-a10m5r7r1-observation-shard-path-remedy/package.md)
verified the six corrected paths and completed the derived pre-submission
lifecycle, but the original hash-chained authority conservatively retains all
60 requested primary minutes plus its five-minute recovery reserve. R1's
submission was therefore refused at `RESOURCE_CEILING` before allocation and
closed at `HOLD-A10M5R7R1-NEW-RESOURCE-AUTHORITY-REQUIRED`. The diagnostic is
still the frozen next scientific step; resuming it requires explicit operator
authorization for a new package-scoped resource authority, not a budget reset
inside the failed lineage.

**Authorized continuation (2026-07-18):** the operator authorized
[A10M5R7R2](work-packages/20260718-a10m5r7r2-authorized-architecture-execution/package.md)
as the new package-scoped authority required by the R1 hold. R2 preserves the
corrected source and unchanged structural/temporal decision and is capped at
52 primary plus five recovery GPU-minutes.

R2 completed on 2026-07-18 at
`HOLD-A10-ARCHITECTURE-HYPOTHESIS-MIXED`. Generated feedback was supported but
worsened family-balanced error by 17.26%; observation conditioning improved it
by only 9.84%. Temperature carried the largest accepted residual share at
31.61%, but no registered group met a single-mechanism dominance threshold, so
the full temporal candidate was not reached. The evidence recommends a new
prospective climate-normal-conditioned residual state-space family, with an
explicit baseline-only versus latent-dynamics ablation, rather than raw
autoregressive feedback. That combined architecture changes the scientific
contract and requires separate operator direction and resource authorization.

**Authorized objective-repair continuation (2026-07-19):** the operator
directed
[A10M5R8](work-packages/20260719-a10m5r8-climate-statistics-objective/package.md)
to test the accepted P1 architecture before changing model structure. Its
[living ExecPlan](exec-plans/20260719-a10-climate-statistics-training.md) and
[research specification](specifications/SPEC-A10-CLIMATE-STATISTICS-TRAINING.md)
freeze an exact reconstructed control against a same-architecture treatment
trained and selected primarily on stochastic calendar-month and calendar-year
precipitation/Tmax/Tmin locations and dispersions. Solar radiation remains the
first gated generalization after the core objective is supported; it is not
part of this bounded attribution experiment.

A10M5R8 held before remote action at
`HOLD-A10M5R8-AUTHORITY-SOURCE-IDENTITY` because its private genesis recorded
a nonexistent manually expanded source SHA rather than the published full Git
object. The zero-reservation ledger is preserved and will not be reset.
Corrective
[A10M5R8R1](work-packages/20260719-a10m5r8r1-authority-source-identity-remedy/package.md)
retained the exact scientific/resource contract and took its source identity
directly from Git.

A10M5R8R1 job `1014023` exactly reconstructed the accepted control and passed
the synthetic dispersion test, then held before treatment fitting because an
all-day-complete predicate rejected A10M1's intentional leap-day missingness.
Its five charged GPU-minutes, failure evidence, role firewall, and exact
cleanup are closed. Corrective
[A10M5R8R2](work-packages/20260719-a10m5r8r2-calendar-missingness-remedy/package.md)
keeps exact Gregorian years, masks only accepted missing core rows, requires
28 observed days per year-month, and preserves the unchanged experiment. Its
job `1014024` then exposed an inclusive target-end label slice before treatment
training. Corrective
[A10M5R8R3](work-packages/20260719-a10m5r8r3-calendar-end-exclusion-remedy/package.md)
makes that boundary exclusive and adds a 2,922-day construction test; it is the
completed in job `1014025` at
`HOLD-A10M5R8-CORE-OBJECTIVE-NOT-SUPPORTED`. The treatment improved the
all-240 fit-validation climate score by 14.35%, below the frozen 15% gate, and
failed annual-location, monthly-location, monthly-dispersion, and daily proper-
NLL guards. It substantially improved within-month dispersion, demonstrating
that the objective carries the intended stochastic signal, but the unchanged
absolute-weather P1 architecture cannot preserve location/proper fit while
using it. Solar radiation is therefore not opened. The recommended next
prospective family is climate-normal-conditioned residual state space, first
ablating explicit baseline-only against baseline plus a small latent residual
state; it requires its own scientific/resource dispatch.

**Residual-architecture ablation complete (2026-07-19):** the operator directed
[A10M5R9](work-packages/20260719-a10m5r9-climate-normal-residual-architecture/package.md)
to execute the bounded ablation. Its
[living ExecPlan](exec-plans/20260719-a10-climate-normal-residual.md) and
[research specification](specifications/SPEC-A10-CLIMATE-NORMAL-RESIDUAL.md)
froze exact P1 context, a candidate-fit-only regime/month baseline, and the
same frozen baseline plus a six-dimensional monthly stochastic residual state.
Job `1014027` completed at
`HOLD-A10M5R9-RESIDUAL-ARCHITECTURE-NOT-SUPPORTED`. The residual met the frozen
dispersion target (15.15% improvement), improved overall climate error by
4.41%, and preserved every baseline block, but missed the 5% overall threshold
and remained worse than accepted P1 on climate score and daily proper NLL. The
result supports the monthly residual mechanism but not replacing P1 with the
smaller explicit-normal baseline. The least-complex next prospective family is
therefore exact frozen P1 plus a centered, mean-preserving monthly residual
adapter, compared directly with frozen P1. Solar radiation and broader
latitude/day-of-year/precipitation coupling remain closed pending a passing
core adapter.

**Parallel architecture portfolio complete (2026-07-19):** the operator
replaced the serial one-candidate cadence with
[A10M5R10](work-packages/20260719-a10m5r10-parallel-architecture-portfolio/package.md),
a prospectively frozen comparison of five stochastic architecture families at
matched P1/P2 capacities and three seeds. Its
[research specification](specifications/SPEC-A10-ARCHITECTURE-PORTFOLIO.md)
and [living ExecPlan](exec-plans/20260719-a10-parallel-architecture-portfolio.md)
put monthly and annual dispersion directly in the common objective, include a
physics-conditioned solar/latitude/day-of-year/precipitation arm without
observed-weather input, dispatch independent one-L40 jobs concurrently, and
retain up to three eligible Pareto configurations. Confirmation remains
sealed; this development package optimizes scientific wall time rather than
GPU-minute economy. The first run closed at
`HOLD-A10M5R10-JOB-LOCAL-CAPACITY`: exact control materialization and both
physics roles passed, but two batches of four simultaneous environment
bootstraps exhausted shared node-local temporary storage before the other
eight roles published science. The incomplete matrix was not selected and
supports no architecture conclusion. Corrective
[A10M5R10R1](work-packages/20260719-a10m5r10r1-candidate-job-local-capacity-remedy/package.md)
preserves the complete scientific contract and reruns all roles under five
two-job waves, one authenticated bootstrap at a time, durable setup receipts,
and verified wheel/cache deletion before science. Its control job `1014042`
then failed before setup because the pre-runtime wrapper used the host default
Python 3.6 for Python 3.11 diagnostics. No runtime, corpus, or science opened;
the ten dependents also failed closed before admission, all eleven job-local
cleanups passed, and the exact remote root was manually removed under the
toolkit owner-marker contract. The run closed at
`HOLD-A10M5R10R1-PYTHON311-CONTROL-PLANE` with no architecture conclusion.
Operational follow-up
[A10M5O1R2](work-packages/20260719-a10m5o1r2-terminal-failure-closure-hardening/package.md)
is complete at `A10M5O1R2-TERMINAL-FAILURE-CLOSURE-READY`: a future failed
upstream role can atomically stop never-submitted dependents, collect the exact
sparse evidence surface, and close without fabricated records. The next fresh
portfolio run must explicitly pin `/usr/bin/python3.11` for every pre-runtime
control-plane invocation while preserving the unchanged science and wave
contract. That fresh run is
[A10M5R10R1R1](work-packages/20260719-a10m5r10r1r1-python311-control-plane-remedy/package.md),
which binds both predecessor dispositions and the reviewed hardened toolkit
before opening a new 935 GPU-minute authority. Its login check passed, but
control job `1014053` proved node03 has no `/usr/bin/python3.11`; the job failed
before runtime extraction and could not author its registered gate. No
candidate was submitted, the supervisor removed job-local state, and the exact
durable root was manually removed. The package closes at
`HOLD-A10M5R10R1R1-COMPUTE-PYTHON311-ABSENT` without a science conclusion. The
active bounded remedy is
[A10M5R10R1R2](work-packages/20260719-a10m5r10r1r2-portable-bootstrap-control-plane-remedy/package.md).
It extracts the already verified portable runtime with POSIX tools and uses it
for Python 3.11 diagnostics, while retaining a host-compatible minimal failure
gate so toolkit observation and matrix stop remain available. Its unchanged
science, five two-role waves, exact predecessor bindings, bounded pre-runtime
log, and fail-closed admission policy passed independent scaffold review. Job
`1014054` then proved that portable setup end to end on node03, but control
materialization exposed a separate inherited wrapper defect: `corpus.tar`
already has a `corpus/` top level, and extraction into `$job_local/corpus`
created `$job_local/corpus/corpus`. The run closed cleanly at
`HOLD-A10M5R10R1R2-CORPUS-ROOT-NESTING` after two GPU-minutes; all ten
candidates were atomically classified `NOT_EXECUTED_UPSTREAM_FAILURE`, no
architecture result was interpreted, sparse collection passed, recovery was
released, and the exact remote root is absent. Active successor
[A10M5R10R1R3](work-packages/20260719-a10m5r10r1r3-corpus-extraction-root-remedy/package.md)
restores only the original A10M5R10 parent-directory extraction destination in
both wrappers while preserving the archive and all science. Its prospective
archive-layout evidence is itself byte/SHA pinned, rejects coordinated drift,
and passed independent review before authority creation. Job `1014056` proved
that correction by opening the canonical manifests and completing calendar
preflight, then deterministic PyTorch failed at the first batch's output-head
linear operation before loss: `CUBLAS_WORKSPACE_CONFIG=:4096:8` was exported
only in the child bootstrap and
could not propagate to the Slurm `--export=NONE` parent science launcher. The
run closed at `HOLD-A10M5R10R1R3-CUBLAS-ENVIRONMENT-SCOPE` after five
GPU-minutes; no control row or candidate exists, all ten candidates were
stopped, and cleanup/closure passed. The next bounded successor restores the
frozen science environment explicitly in both parent wrappers without
weakening deterministic execution or changing the portfolio:
[A10M5R10R1R4](work-packages/20260719-a10m5r10r1r4-science-environment-closure-remedy/package.md).
Its exact seven-variable reconstruction, prohibited-variable clearing,
parent-process execution proof, per-assignment mutation guards, and unchanged
science/resource freeze passed independent review before authority creation.
The fresh run then completed all six controls and all ten candidate roles in
five ordered two-role waves. All 30 seed rows passed their execution gates and
the frozen selector issued `A10M5R10-PORTFOLIO-READY`. Four configurations were
eligible and nondominated; the retained set is annual/monthly residual K1,
monthly residual K2, and annual/monthly residual K2. Hierarchical joint-factor
K2 was eligible but lost the frozen equivalence/parsimony tie-break. Both
climate-normal state-space capacities failed combined-dispersion and daily-NLL
guards. Both physics-conditioned capacities failed the per-block solar guard
and core combined-dispersion gate despite improved solar dependence
aggregates. The run settled at 396 GPU-minutes, authenticated all 153
allowlisted evidence files, released recovery, removed the exact remote root,
and closed normally. Confirmation remained sealed. The next defensible science
stage is the separately authorized prospective
[A10M5R11 retained-adapter temporal comparison](work-packages/20260719-a10m5r11-retained-adapter-temporal-generalization/package.md).
It inherits the ratified six-regime, 100-year A10 temporal estimand and
leap-century correction exactly, carries every passing configuration forward,
and introduces no new parsimony selector. Solar remains closed during this
stage; its downstream constraint is a procedural latitude/day-of-year
astronomical envelope plus a stochastic clearness/cloud residual coupled to
generated precipitation and temperature. Its first authority failed closed
before submission because the inherited admission checker retained the old
11-role literal; zero GPU-minutes were consumed and the exact root was
removed. A10M5R11R1 then derived the four-role total from the frozen contract
and completed all distributed work, producing 432 authenticated streams in
133 GPU-minutes with exact collection and cleanup. Local scoring failed before
comparator generation because its contract omitted the already-ratified
eight-member burn list. The zero-allocation
[A10M5R11R2](work-packages/20260719-a10m5r11r2-comparator-burn-contract-remedy/package.md)
restored only that field and adjudicated the immutable collected evidence in
two byte-identical local passes. None of the three candidates qualified: the
best bootstrap upper-90 median ratio was 2.507 against 1.25, and the best
maximum point ratio was 3.591 against 1.50. All candidate-site ratios exceeded
1.50, while non-gating pairwise differences among adapters stayed below 0.6%.
This closes the residual-adapter portfolio without a temporal candidate and
keeps confirmation sealed.
[A10M5R12](work-packages/20260719-a10m5r12-continuous-latent-temporal-process/package.md)
closed before science because the controller did not materialize its required
admission receipt before submitting the control.
[A10M5R12R1](work-packages/20260719-a10m5r12r1-admission-materialization-remedy/package.md)
repaired that operational sequence and completed the control plus both matched
continuous candidates in 99 GPU-minutes. All jobs and retained streams passed,
but controller collection failed closed because the two intentional ~45.7 MB
stream archives exceeded both the frozen 10 MB per-file and 50 MB aggregate
generic profile ceilings. The active zero-allocation
[A10M5R12R2](work-packages/20260720-a10m5r12r2-collection-ceiling-reconciliation/package.md)
recovered the exact safe 96.4 MB archive, reproduced the unchanged selector
twice byte-identically, and completed marker-bound cleanup with zero additional
GPU use. Neither candidate was eligible: the hierarchy scored 2.498 / 3.632
and medium-only 2.517 / 3.677 against the 1.25 / 1.5 bootstrap/max-ratio gates.
The slow hierarchy improved annual dispersion and lag but not enough overall;
annual cross-field dependence remains the dominant error. Both candidates
evolve daily through month/year boundaries, so calendar periods remain
aggregation bins rather than process resets. Solar remains deferred until that
core passes. The next scientific stage was
[A10M5R13](work-packages/20260720-a10m5r13-selector-aligned-continuous-hierarchy/package.md):
it compares the same four-factor continuous hierarchy under 16-year,
selector-aligned training with a matched arm that dedicates one existing slow
factor to an explicit rank-one joint climate decoder. Both arms retain daily
continuous evolution, use 5,844-row Gregorian windows with the exact 5,840-row
Daymet observed mask, and change neither the temporal selector nor its gates.
R13 reached remote verification but aborted before submission and allocation:
the transformed cache-local admission controller could not authenticate itself
as a repository path, and its initialized authority could not admit the later
controller correction. The active bounded operational successor is
[A10M5R13R1](work-packages/20260720-a10m5r13r1-admission-controller-materialization-remedy/package.md).
It preserves the R13 roles, science, 515-minute ceiling, selector, evidence
profile, and scientific terminals exactly while publishing and authenticating
a committed R13R1 admission controller before import. R13R1 completed its
control and two concurrent candidate jobs in 185 charged GPU-minutes and
collected all 51 allowlisted evidence paths before cleanup. A pre-cleanup
audit then found that its frozen replay surface could not authenticate the
semantic evidence allowlist from the separate toolkit plan receipt. The
zero-allocation
[A10M5R13R2](work-packages/20260720-a10m5r13r2-semantic-plan-replay-authentication-remedy/package.md)
bound those two records exactly, reproduced the unchanged selector twice
byte-identically, and permitted exact cleanup and toolkit closure. Neither arm
was eligible: flexible hierarchy scored 2.482 / 3.610 and rank-one shared state
2.489 / 3.636 against 1.25 / 1.5 gates. Annual cross-field error improved
71.2% from R12, but 74.4% of the remaining composite error is monthly
temperature mean plus precipitation location/quantiles. The continuous time
scales remained stable; the structural bottlenecks are instead the
member-centered decoder's inability to correct climatological means and its
inability to reach scale heads. The active bounded stage is
[A10M5R14](work-packages/20260720-a10m5r14-continuous-distribution-head-factorial/package.md),
a matched 2x2 that crosses a smooth day-of-year/geography climatology head
with continuous OU scale-head modulation while retaining the flexible daily
OU core. Months and years remain selector aggregation domains, not model
features, parameter cells, or state-reset boundaries. Its common prospective
objective covers all 188 selector components, including monthly and annual
dispersion, while the smooth correction is harmonic across calendar seams.
R14 passed remote verification but aborted before its first submission: its
slim job-local capacity contract omitted the inherited admission checker's
exact candidate-wave and role-count fields. The active operational successor
is
[A10M5R14R1](work-packages/20260720-a10m5r14r1-admission-role-matrix-remedy/package.md),
which preserved the four science arms and repaired that
contract/materialization boundary under fresh identities. Its control passed,
but the candidate wave exposed two further operational prerequisites. A and B
failed after first-seed training because R14's wrapper reported a total model
count where its inherited caller expected an adapter-only count and therefore
double-counted the frozen control. C exhausted job-local storage while
installing a third duplicate environment; D remained unopened. R14R1 closed
cleanly after collecting the partial evidence and charging 88 GPU-minutes. The
active bounded successor is
[A10M5R14R2](work-packages/20260720-a10m5r14r2-shared-environment-four-l40-portfolio/package.md):
one source-authenticated shared read-only environment and corpus, four
independent one-GPU children in one four-L40 allocation, and corrected
adapter-only versus total parameter accounting. It reruns all four arms as one
matched portfolio and changes no scientific hypothesis. R14R2 reached
`VERIFIED` but aborted before submission with zero attempts and zero charged
GPU minutes because its inherited checker resolved its own bytes through the
outer wrapper's logical plan name. The one-off R14R2R1 compatibility package
was deferred while
[A10M5O1R3](work-packages/20260720-a10m5o1r3-composed-admission-identity-hardening/package.md),
added and ratified an ordered composed-checker identity contract in the
toolkit. The R14R2R1 science successor now has an independently accepted
executable scaffold that consumes its assigned outer and inherited chain slots
under fresh identities. Its exact-real composition and control execution
passed, but the four-L40 portfolio admission held because another allocation
occupied one device on the only qualified node. The operator chose R14R2R2:
retain the four frozen candidates and single-GPU isolation, but execute them as
two deterministic concurrent pairs when at least two L40s are idle.
R14R2R2 `r0` held before portfolio submission on duplicate identical scheduler
rows. Run `r1` deduplicated those rows, passed control and portfolio admission,
and received exactly two L40s, but an untransformed four-unique-token launcher
predicate stopped before any candidate began. Run `r2` corrected that gate,
launched both wave-0 children on separate L40s, and exposed a pre-training
R14R2 wrapper collision: exporting the public name `inherited` overwrote the
wrapper's own module reference. Run `r3` made those bindings private and
completed both control and the two-L40 portfolio. Its authenticated,
byte-identical two-pass replay returned
`HOLD-A10M5R14-NO-TEMPORALLY-ELIGIBLE-CANDIDATE`: all four frozen candidates
failed temporal eligibility, so none is selected. This closes R14R2R2 as a
scientific HOLD; it does not authorize solar work or open the confirmation
firewall.
Solar remains deferred; after a core candidate passes, its design remains a
procedural latitude/day-of-year
astronomical envelope plus a learned stochastic residual coupled to generated
weather.

**Operator direction 2026-07-21: ADR-0006 and ADR-0007 accepted.** With
seven candidate families closed against the frozen temporal gate, the
operator (1) expanded the warm-generation runtime failure boundary from 10×
to 30× ([ADR-0006](decisions/0006-a10-runtime-boundary-expansion.md)),
prospectively re-admitting the P3/P4 capacities the A10M5R3 knee excluded,
and (2) admitted externally measured monthly climate normals — initially
the hash-pinned PRISM Norm91m ppt/Tmax/Tmin bundle already versioned under
SPEC-A10-STOCHASTIC-PRISM-COMPARATOR — as transferable site conditioning
([ADR-0007](decisions/0007-a10-external-normal-conditioning.md)). The
rationale is recorded in both ADRs: the diagnosed dominant failure is site
climatological location, and the temporal reference itself consumes PRISM
normals that candidates were denied. The scaffolded successor is
[A10M5R15](work-packages/20260721-a10m5r15-external-normal-conditioning/package.md)
under the ratified revision 1
[SPEC-A10-EXTERNAL-NORMAL-CONDITIONING](specifications/SPEC-A10-EXTERNAL-NORMAL-CONDITIONING.md):
the matched R14 arm-B E0/E1 adapter pair and the matched E2C/E2
backbone-free replacement pair, all under the unchanged temporal protocol.
E0/E1 use the corrected R14 340,000-parameter ceiling; E2C/E2 remain below
the 330,000 replacement-family ceiling. Each normals treatment must improve
its own no-normals control by the shared strictly positive margin calibrated
from candidate-blind null/control evidence, and every arm uses ADR-0006's 30×
runtime failure boundary. Replacement counts are frozen at 2,040/2,760; the
package must freeze the exact calibrated margin, source, asset hashes, and
preflight receipts before candidate output. If no normals-conditioned arm reaches temporal
eligibility, ADR-0007 supports adjudicating closure of the neural line rather
than another family. Confirmation, solar, spatial, and promotion roles remain
sealed.

A10M5R15 stopped at its published-source pre-reservation gate with
`HOLD-A10M5R15-ENGINEERING-INCOMPLETE`. All 1,440 Daymet calendar surfaces and
all six temporal-site PRISM cells passed, but 74 corpus coordinates resolve to
masked or out-of-coverage PRISM cells: 60 candidate-fit and 14 fit-validation,
confined to the cold and hot-arid regimes. The frozen containing-cell contract
prohibited fallback or interpolation, so no normalizer, toolkit authority,
candidate output, or GPU reservation was created. Continuing now requires a
new prospective cohort, valid-cell fallback, or complete-normals-source
decision; silently dropping the 74 points would change regime balance and is
not authorized by this package.

**Authorized successor 2026-07-21:**
[A10M5R15R1](work-packages/20260721-a10m5r15r1-prism-eligible-cohort/package.md)
prospectively preserves the 1,366 valid A10M1 v2 points and replaces exactly
the 74 invalid cells while restoring 200 candidate-fit and 40 fit-validation
points per regime. The frozen candidate-blind lattice supplies 38 already
accepted local replacements; the remaining deficit is eight cold and 28
hot-arid candidate-fit points. A published queue permits at most 72 new
Daymet requests. Exact PRISM containing-cell eligibility is the only new
inclusion predicate; no climate value or protected-role evidence enters the
ordering, and all model science remains at specification revision 2.
The queue filled with 36 accepted requests, and the complete successor passed
all 1,440 calendar/PRISM cells, all six temporal cells, transfer identity, and
candidate-fit-only normalization gates. A10M5R15R1 therefore closed at
`A10M5R15R1-COHORT-READY`; model execution continues under a separately
published A10M5R15R2 authority identity.
The execution-ready [A10M5R15R2 execution package](work-packages/20260721-a10m5r15r2-external-normal-conditioning-execution/package.md)
uses the authorized 515 L40-minute-equivalent two-wave topology and keeps
fresh toolkit authority, control, occupancy, admission, replay, benchmark, and
cleanup gates mandatory. Its first live control reached an authenticated
ready-for-science environment but rejected the inherited R14 checkpoint hash
after the A10M5R15R1 corpus replacement changed the deterministic fitted
control. The run closed at `EXECUTED-HOLD-SUCCESSOR-CONTROL-IDENTITY` after
eight L40-minutes; the portfolio was never submitted. The bounded
[A10M5R15R2R1 control calibration](work-packages/20260722-a10m5r15r2r1-successor-control-identity-calibration/package.md)
now captures all six successor-corpus control identities without candidate
output. A later execution identity must pin and independently reconstruct
those bytes before releasing the unchanged R15 science portfolio.
The calibration completed all six rows in 20 billed L40-minutes, released its
recovery reserve after authenticated cleanup, and closed at
`A10M5R15R2R1-SUCCESSOR-CONTROL-IDENTITY-READY`. The R2R2 successor then
reconstructed all six rows exactly in 19 billed L40-minutes, but its portfolio
launcher failed both wave-0 children in three billed L40-minutes. The inherited
evidence allowlist omitted the new-role stderr paths, so no scientific
interpretation is permitted. The fresh
[A10M5R15R2R3 evidence remedy](work-packages/20260722-a10m5r15r2r3-portfolio-evidence-remedy/package.md)
changes only that collection-path mapping. Realized use is 60 and the bounded
maximum is now 575 L40-minutes including its still-unrun 515-minute study.
R2R3 subsequently passed the six-row control, then collected identical wave-0
startup exceptions proving E2's descriptor initialization wrote through an
advanced-indexing temporary rather than the module weight. It closed at
`EXECUTED-HOLD-E2-INITIALIZATION-IMPLEMENTATION` after 22 billed L40-minutes
with cleanup and reserve release authenticated. R2R4 then completed its
control in 19 L40-minutes but held before portfolio admission on a valid
`%b=N/A` occupancy sentinel. Realized use is 101; the fresh R2R5 queued
admission successor retains the exact 515-minute study under the operator's
new 616-minute outer ceiling.
R2R4 is scaffolded with exactly one scientific-code delta: an indexed
assignment that makes the already-ratified E2 descriptor initialization write
effective while preserving the startup equality and zero-normal-column gates.
R2R4's control job `1060885` subsequently passed, but its portfolio receipt
failed closed when Slurm emitted `%b=N/A` for an active CPU-only row. The fresh
R2R5 successor corrects that sentinel handling and introduces scheduler-pending
two-L40 submission with allocation-start GPU revalidation. Its resource ledger
must reconcile the 19-minute R2R4 control before a new reservation.
R2R5-r3 subsequently passed control job `1242185`, then portfolio job
`1242218` completed E0 but failed closed on E1's non-finite training state
before E2C/E2 or the runtime benchmark. Authenticated collection and exact
cleanup passed. At that terminal, campaign use was 321/616 L40-minutes and the
proposed next step was a bounded E1 numerical corrective; the remaining 295
minutes did not authorize a repeat of the unchanged 515-minute full-study
bound. That proposed corrective was superseded by the direction below.

**Operator direction 2026-08-25: close the A10/R15 neural-candidate line at
the recorded R2R5 HOLD and begin a fresh A11 forcing-driven lineage.** No E1
numerical corrective successor or unchanged R15 rerun is authorized. Prior A10
packages, terminals, confirmation firewalls, and evidence remain unchanged;
unused campaign capacity is not transferred to A11.

The A11 package executed on 2026-08-25:
[A11 — Forced Monthly/Annual Stochastic Generator with Conditional Daily Oracle](work-packages/20260825-a11-forced-monthly-annual-stochastic-generator/package.md),
governed by the attempted revision-1 research
[SPEC-A11-FORCED-STOCHASTIC-GENERATOR](specifications/SPEC-A11-FORCED-STOCHASTIC-GENERATOR.md)
and its [living ExecPlan](exec-plans/20260825-a11-forced-stochastic-generator.md).
Independent review rejected the execution before scientific adjudication: the
attempt was not bound to a source commit containing its implementation, omitted
the annual transition and mandatory oracle/evaluation surfaces, did not
reconcile covariance after PRISM scaling, changed wet-count targets outside the
registered law, and did not compute the frozen bootstrap estimator. The 48
stream records are non-authoritative diagnostics. Both attempt slots are spent,
so the terminal is `HOLD-A11-CONTRACT-NONCONFORMANCE` with science status
`NOT_EVALUATED`; no confirmation target access was observed, the claimed seal
was unauthenticated, and no profile was promoted.

**A11 observed stage complete (2026-08-25):**
[A11E1 observed exploratory strategy comparison](work-packages/20260825-a11e1-observed-strategy-comparison/package.md)
executed from published source `105c29b`. Its corrected prospective
contract uses the canonical A10 calendar/missingness preflight, candidate-fit
parameters only, 20 role-correct development objects, two newly registered
integrated strategy IDs, a two-part dry/positive precipitation law, and a
mask-normalized Daymet estimator. All 40 streams completed with zero invariant
failures and no confirmation access. Both arms remain numerically valid; the
circular block arm was descriptively better at 18/20 sites and in conditional-CV
covariance, but one member and the uncalibrated score prohibit selection.

**A11 nearest-forcing stage complete (2026-08-25):**
[A11E2 nearest candidate-fit forcing](work-packages/20260825-a11e2-nearest-candidate-forcing/package.md)
executed as the bounded development-only successor. It froze the
circular-block law, daily core, calendar, roles, evaluator, and A11E1 common
random numbers and changes only region-median location to a prospectively
selected nearest candidate-fit climatology based on non-target coordinates.
Both predeclared median level metrics improved with zero invariants, so the
result is `SUPPORTED_FOR_EXPLORATION`. Only 8/20 stations improved on both
primary metrics and the descriptive composite bootstrap crossed zero; this is
not selection or promotion. Confirmation remained sealed.

**A11 multi-member stability stage complete (2026-08-25):**
[A11E3 multi-member forcing stability](work-packages/20260825-a11e3-multi-member-forcing-stability/package.md)
executed from published source `ac254ee` with the region-median and nearest
adapters, circular-block law, selector, evaluator, calendars, and roles fixed.
All 320 cells completed with zero invariants, exact member-0 replay, and no
confirmation access. Both primary across-site median improvements persisted in
every member 0–7, yielding `STABLE_FOR_EXPLORATION`. This is not stationwise
dominance: both metrics improved in 66/160 site-member cells, only 4/20 stations
did so in all members, and 6/20 never did. Scientific outputs replayed
byte-identically and independent evidence review reproduced the result.

**A11 campaign boundary:** stop automatic development succession. A11E3
supports location conditioning as an exploratory across-site-median mechanism,
not nomination or promotion. Confirmation remains sealed. Any nomination,
confirmation, selector refinement, or new model surface requires a separately
authorized prospective scientific decision.

**A11E4 attribution separately authorized (2026-08-25):**
[A11E4 forcing heterogeneity attribution](work-packages/20260825-a11e4-heterogeneity-attribution/package.md)
completed from published source `dfef66c` using only closed A11E3 metric
evidence and A11E2 selector metadata. Neither ranked candidate distance
(adjusted `p=0.9291`, station-omission sign unstable) nor regime mismatch
(adjusted `p=0.9982`, member- and station-omission sign unstable) passed the
frozen exact max-|t| and stability gates. The terminal disposition is
`NO_STABLE_METADATA_ASSOCIATION`: no distance/regime selector refinement is
supported, confirmation remains sealed, and there is no automatic successor.

**A11E5 full-family evaluation complete (2026-08-27):**
[A11E5 full interannual family stability](work-packages/20260827-a11e5-interannual-family-stability/package.md)
executed 320 streams from published source `2eb5748`. Circular block materially
improved 142/160 station/member family scores and strongly improved monthly and
annual precipitation dispersion, but 9 pairs materially worsened. Annual
temperature dispersion was 46.4% worse at the aggregate median and annual
precipitation lag-one error was 5.7% worse, so the result is
`NOT_VIABLE_ON_FROZEN_CRITERION`. Member 0's favorable temperature result did
not persist across members 1--7. A future bounded field-wise or dependence
successor must preserve cross-variable coherence and repeat noninferiority;
confirmation and production remain unauthorized.

**A11E5D directional diagnostic complete (2026-08-27):**
[A11E5D directional error attribution](work-packages/20260827-a11e5d-directional-error-attribution/package.md)
replayed all 320 closed streams exactly and established systematic annual
temperature underdispersion: circular block has 0.802 times observed variance
geometrically (median 0.780), versus Gaussian at 0.912 (median 0.936), and has
0.878 times Gaussian variance directly. Monthly temperature variance is nearly
unchanged between arms, localizing the regression to annual/cross-month
aggregation. Both precipitation arms are overdispersed, but circular block
reduces the geometric annual variance ratio from 167 to 5.80 and the monthly
ratio from 7.58 to 1.23. A bounded covariance-decomposition successor should
precede hybrid design; confirmation and production remain unauthorized.

**A11E6 faithful-baseline comparison complete (2026-08-27):**
[A11E6 faithful baseline comparison](work-packages/20260827-a11e6-faithful-baseline-comparison/package.md)
uses observations as the target, faithful/legacy CLIGEN as the operational
control, and circular block as the treatment. The 160-stream authenticated
comparison closed `MIXED_VS_FAITHFUL`: circular improves five temporal metrics
but materially worsens precipitation dispersion and monthly precipitation,
temperature, and range preservation. Successors must retain faithful as the
operational control and isolate temporal gains without those regressions.

**A11E6S faithful-temperature static review complete (2026-08-27):**
[A11E6S static review](work-packages/20260827-a11e6s-faithful-temperature-static-review/package.md)
found the Rust path conformant to the source-authority design. Fixed monthly
daily distributions contain no year-level state, while cumulative `RANSET`
conditioning rejects atypical temperature batches and can deepen low-frequency
underdispersion. A temperature-specific faithful-QC/on versus QC/off ablation
is the recommended bounded successor before an annual-state overlay.

**A11E7 faithful-temperature QC attribution complete (2026-08-28):**
[A11E7 QC attribution](work-packages/20260828-a11e7-faithful-temperature-qc-attribution/package.md)
executed and byte-replayed a 20-station by 32-burn conditioned/off comparison.
QC-off raises median annual-temperature variance by 29.4%, reduces median
absolute-log variance error by 10.3%, and is monthly-mean noninferior, so the
conditioner materially contributes to underdispersion. The deficit remains
structural: QC-off retains only 10.2% of observed median annual variance. The
terminal disposition is `QC_MATERIAL_AND_STRUCTURAL_DEFICIT_REMAINS`; QC-off
is not promoted. The bounded successor keeps faithful as both control and base,
then adds one explicitly declared temperature-only annual-state overlay;
QC-off remains attribution evidence rather than a development foundation.

**A11E14 AR(1) parameter transfer complete (2026-09-10):**
[A11E14](work-packages/20260910-a11e14-ar1-parameter-transfer/package.md)
fit only the 1,200 candidate-role objects and evaluated 20 development stations.
Both global and regime medians improved phi MAE and passed every downstream
cohort; global failed exclusion stability while regime medians passed their
hash-half gate. The disposition is `REGIME_PHI_TRANSFER_SUPPORTED`, authorizing
only a fresh-burn transferred-law validation with confirmation still sealed.

**A11E15 transferred AR(1) fresh-burn validation complete (2026-12-08):**
[A11E15](work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/package.md)
tested 32 identities disjoint from A11E8/A11E10. The fixed regime medians
passed overall and in all four cohorts; 639/640 pairs improved annual
dispersion. The disposition is `TRANSFERRED_AR1_FRESH_BURN_VALIDATED`. The
development-fitted station loading remains explicit, so the result validates
persistence transfer only and authorizes no confirmation or production.

**A11E16 regime loading transfer complete (2026-12-08):**
[A11E16](work-packages/20261208-a11e16-regime-loading-transfer/package.md)
tested one candidate-fit-only residual-covariance loading per regime against
the A11E15 fresh grid. Loading stability failed in two regimes, and all four
cohorts worsened cross-month correlation beyond the frozen bound. The terminal
disposition is `LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN`: transferred
persistence remains supported research evidence, but the thermal overlay is
not deployable and no confirmation or production stage is authorized.

**A11E17 observed monthly-coherence diagnostic complete (2026-12-08):**
[A11E17](work-packages/20261208-a11e17-observed-monthly-coherence/package.md)
found that the 16-year Daymet station target is a noisy proxy but that A11E16's
coherence penalty remains robust under 1,000 shared-target moving-block
resamples. The candidate-fit and held-out observed distributions agree closely;
development histories have comparable aggregate coherence strength but a
different seasonal month-pair arrangement that a regime median does not
represent. No positive annual-dispersion/coherence tradeoff was resolved.
Disposition: `COHERENCE_PENALTY_RESAMPLING_ROBUST`; A11E16 remains terminal and
no successor, confirmation, or production change is authorized.

**Operator direction 2026-12-09: open a new A13 transferable cyclic-state
lineage.** [A13M0](work-packages/20261209-a13m0-cyclic-state-predictability/package.md)
tests whether a rank-two cyclic monthly-temperature covariance is predictable
on the 240 held-out fit-validation objects from fields compatible with the
typed station model. This does not reopen A11's retired rank-one loading. If
predictability and a later fresh-generation stage pass, the intended product
follow-through is a versioned station schema and deterministic coefficients for
all U.S. climate stations. No schema, station collection, confirmation access,
production profile, or default change is authorized by the scaffold.

**A13M0 cyclic-state predictability complete (2026-12-09):** the rank-two
Fourier representation failed its held-out representation gate, and the stable
covariate ridge improved the regime median by only 1.6% rather than the frozen
5%. [A13M0](work-packages/20261209-a13m0-cyclic-state-predictability/package.md)
closed `CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED`; no generation or station
schema work follows from it. The bounded
[A13M1 independent-month state](work-packages/20261209-a13m1-independent-monthly-state/package.md)
removes the unsupported common cross-month factor and tests whether monthly
interannual variances alone are predictably transferable.

**A13M1 independent-month predictability supported (2026-12-09):** the
independent diagonal representation and covariate transfer passed all held-out
gates and improved all six regimes. Deployment review found that the diagnostic
surface included two Daymet texture predictors unavailable in legacy `.par`
files. [A13M2](work-packages/20261209-a13m2-station-available-predictors/package.md)
therefore repeats the exact decision with only station location, regime, and
monthly temperature normals. Fresh generation and schema work remain closed
until that correction passes.

**A13M2 station-available transfer supported (2026-12-09):** the reduced
location/regime/monthly-normal model passed all held-out gates, improving five
of six regimes with strong hash-half stability. Cold validation remained the
weak regime. [A13M3](work-packages/20261209-a13m3-independent-monthly-fresh-generation/package.md)
therefore performs a fresh 20-station × 32-burn CLIGEN comparison with overall,
station, cohort, and regime guards before any schema revision.

**A13M3 fresh generation rejected (2026-12-09):** the independent-month
candidate improved annual dispersion in 639 of 640 pairs and passed aggregate,
station, and cohort guards, but arid-boundary and cold low-frequency errors
were `1.36015` and `1.08773` of faithful against a `1.05` limit. Station-schema
revision and all-U.S.-station coefficient materialization remain blocked.

**Public comparator follow-through complete (2026-07-18):** the independent
[PRISM mode bundle and pedigree package](work-packages/20260718-prism-mode-bundle-pedigree/package.md)
closed with `PRISM-MODE-BUNDLE-PEDIGREE-READY`. The Cargo mode now emits a
manifest-bound method record that separates FSWEPP/Rock:Clime origin,
WEPPcloud/`wepppy` implementation lineage, and cligen-rs behavior, and states
nine explicit limitations. The already-published runtime and exact-source
normal bundles were reverified by size and SHA-256, an air-gap query passed,
and before/after climate artifacts were byte-identical. This operational
closure does not alter the empty A10 temporal retained set or authorize the
downstream spatial and promotion stages.

Confirmation roles remain sealed. A cleanroom ClimateNA-like daily terrain
spatializer and downstream subdaily storm disaggregation remain post-A10.

A9d completed on 2026-07-15 with
`HOLD-A9D-NO-SELECTABLE-CANDIDATE` in one successor-development/conditional-
confirmation package. Eighteen fresh configurations entered an 18/4/2 staged
development funnel on the prospectively accepted 92-cell surface. Both model
classes fit and remained structurally distinct; all 720 strict short-prefix
context audits passed. The renewal and latent replay finalists nevertheless
retained three and 17 material-degradation rows, respectively, so the unchanged
selector sealed no candidate. No confirmation target series was accessed and
the conditional confirmation was not run. The accepted record is in the
[A9d work package](work-packages/20260715-a9d-successor-development-confirmation/package.md)
and [public report](reports/a9d-successor-development-confirmation-report.md).

A9a completed on 2026-07-15 with `FOUNDATION-READY-A9B`. It froze a joint
occurrence/amount/event/context family envelope, two structurally distinct
research class slots, optimizer-neutral fit and tuning contracts, a
31-objective registry, six-regime applicability, an exact metadata-only
18-site USCRN confirmation roster, a development/confirmation firewall, and 20
synthetic/adverse fixture groups. It selected no candidate, accessed no
confirmation target, and changed no production runtime. The accepted record is
in the [A9a work package](work-packages/20260715-a9a-successor-family-foundation/package.md).

A9c completed on 2026-07-15 with
`HOLD-A9C-GATE-CALIBRATION`. It materialized 64 normalized observed role
objects, 180 exact USCRN station-year identities, and 7,000 candidate-blind
null replicates without confirmation access. Its hot-arid development sites
had 136 and 97 events, leaving 0/2 available stations for mandatory storm
time-to-peak, peak-ratio, and joint-dependence objectives. Five fits completed,
but no development score or candidate ranking was accessed. The accepted
record is in the
[A9c work package](work-packages/20260715-a9c-observed-development/package.md).

Post-acceptance operator disposition retains that terminal and arithmetic but
corrects the follow-on interpretation: the 150/200 station floors were
prospective design choices, not empirically calibrated minimum sample sizes
for sparse hot-arid sites. The A9c report is revised to revision 2. This does
not retroactively pass a cell, rank a candidate, or alter A9a/A9b history.

A9b completed on 2026-07-15 with
`HARNESS-READY-A9C`. Its
[accepted package](work-packages/20260715-a9b-calibration-harness/package.md)
implements and independently replays the synthetic-only research harness:
strict schemas/canonical hashes, immutable fits, the data-role firewall,
hash-chained one-shot access, Philox random fields, two structurally distinct
mock plugins, monthly/objective/null/Pareto machinery, bounded append-only
optimization, and FX-001--FX-020. It accessed no observed target, ranked no
candidate, and changed no production runtime.

Its context-complete boundary is frozen in the
[A9c handoff](work-packages/20260715-a9b-calibration-harness/artifacts/a9c-handoff.md).

The [A9c2 grouped hot-arid re-entry](work-packages/20260715-a9c2-grouped-hot-arid-reentry/package.md)
completed on 2026-07-15 with `HOLD-A9C2-HOT-ARID-ROSTER`. Its prospectively
frozen metadata census reduced 255 station-listing rows to 113 active,
operational, cutoff-eligible USCRN sites. Only Yuma, Stovepipe Wells, and
Mercury matched the exact A8a hot-arid descriptor screen; Mercury is a locked
confirmation station, leaving two accepted development sites against five
required. No station series, candidate output, or confirmation target series
was accessed, so grouped calibration and the fresh model comparison were not
reached. The accepted result is also documented in the
[A9c2 public report](reports/a9c2-hot-arid-roster-feasibility-report.md).

The predecessor completeness package is the
[A9c4 completeness correction](work-packages/20260715-a9c4-context-support-completeness/package.md)
completed on 2026-07-15 with `HOLD-A9C4-COMPLETENESS-SURFACE`. Its pre-output
audit retained 92 of 111 originally applicable mandatory 30-year cells: 68
non-storm cells through observed/faithful common support and 24 storm cells
through the inherited grouped policy. The other 19 lacked the required two
observed contributors. Wet amount and compound context consequently failed
the frozen breadth guard in arid-boundary, hot-arid, and monsoonal-transition
regimes. No corrected fit, output, evaluation, or candidate freeze occurred.
The accepted result is documented in the
[A9c4 public report](reports/a9c4-context-support-completeness-report.md).

A9d prospectively chose to accept A9c4's 92-cell surface with its explicit
limits and tested the already specified bounded context laws without adding a
selector or model class. This preserves A9c4's terminal and H1 while resolving
its successor choice. The earlier prerequisite-only A9d draft was an
uncommitted administrative detour and was superseded by the operator's direct
one-package dispatch; it is not an immutable package record or catalog item.

A9c3 completed on 2026-07-15 with
`HOLD-A9C3-NO-SELECTABLE-CANDIDATE`. Its equal-weight Yuma/Stovepipe estimator
was finite at the actual 136/97 event frequencies, and four renewal plus two
latent configurations entered the short screen. Every one of 240 candidate
site/burn prefixes violated physical support, so zero configurations advanced
to full development or Pareto replay and no candidate was sealed. The accepted
record is in the
[A9c3 work package](work-packages/20260715-a9c3-two-site-grouped-observed-comparison/package.md)
and [public report](reports/a9c3-two-site-grouped-observed-comparison-report.md).

A9e Rust runtime work remains unscaffolded because no successor candidate was
selected or sealed. A9 does
not inherit an A8c candidate, coefficient, threshold, station classification,
or confirmation claim. ADR-0002 requires separately roadmapped downstream
evidence for any future extension-quality or production decision. ADR-0004
continues to prohibit promotion or post-hoc rescue of the evaluated A5b
candidates; it does not govern every successor. The present sequence neither
performs nor waives openWEPP/WEPPcloud integration.

**Operator correction 2026-07-14: stop the selector/count-construction
escalation and return to the model question left open by A5c.** The A5d0-A5d1b
complete-year selector branch is closed as exploratory evidence rather than a
production prerequisite. A5d1c and the unscaffolded A5d2-A5d5 roadmap items are
cancelled, and their identifiers will not be reused. Useful evaluation and
corpus concepts may be proposed afresh only after a development candidate earns
continuation. The immutable A5d0-A5d1b records retain their evidence and
outcome-time recommendations, but this operator direction supersedes those
recommendations.

There is no active A7 item. A7b completed the prospective analytic comparison
and returned `STOP-PRECIPITATION-LINE`. Review showed that its second-order and
two-phase semi-Markov candidates are two parameterizations of the same
four-state binary process, not independent model classes. Both registered
parameterizations cleared the 184-cell corpus-breadth floor with 192/204
feasible cells, but each reached only 31/36 mandatory dry/cold/wet development
cells rather than the required 36/36. Death Valley supplied all five
development failures: its JJA season lacked the registered adjacent-wet-pair
and long-wet-state exposure, and its April and December cells exceeded the
frozen normalized-tail-error bound. No mechanism was selected.

The conditional A7c integrated pilot and A7d corpus confirmation are removed
from the queue, remain unscaffolded, and are not authorized. Relaxing A7b's
prospective gates or choosing the higher-ranked near miss would convert a stop
rule into outcome-time selection, so this roadmap does neither. Any future
precipitation proposal requires a new operator roadmap and package identifier;
it must explain how the arid-station identifiability boundary is handled
without post-generation repair, fixed-count search, or unregistered data
pooling. The accepted A7 record is retained in the
[A7a work package](work-packages/20260714-a7a-daily-precipitation-structure-baseline/package.md),
[A7a public report](reports/a7a-daily-precipitation-structure-report.md), and
[A7b work package](work-packages/20260714-a7b-analytic-precipitation-feasibility/package.md).

The scientific A8 generation line remains closed: A8c completed with
`STOP-A8-ROUTED-DAILY`, A7b's whole-domain stop remains final, and no A8d
confirmation is authorized.

A8c1 completed the unshipped-runtime retirement on 2026-07-15. It removed the
`a8c_routed_daily_v1` profile, revision-2 routed station input, model-specific
generation, provenance, quality, schema, and test surfaces while restoring the
shared runtime to its pre-A8c shape. The exact A7/A8 scientific record, A8c LFS
archive, and historical implementation commit remain verifiable. This was
retirement hygiene, not scientific continuation or reinterpretation of the A8c
stop.

A8a completed on 2026-07-15 with `CONTINUE-A8B-DRY-PARTITION`. Its prospective
20-station confirmation found 15 `integrated_daily` and five
`legacy_daily_fallback` classifications, reproduced all eight development
dispositions, integrated all four negative controls, reached 0.850
shortened-window agreement, and passed all analytic and terminal guards.
Monsoonal and other-dry instability were both 0.1875, so A8a does not justify a
separate monsoonal campaign. The accepted record is retained in the
[A8a work package](work-packages/20260715-a8a-dry-regime-applicability/package.md).

A8b completed on 2026-07-15 with `USE-LEGACY-DAILY-FALLBACK`. Its exact pooled
two-EOF/AR(1) candidate failed before coefficients because the frozen
1980--2009 El Centro June-total scale is exactly zero; A8b did not drop or
repair the cell and opened no replacement search. The explicit null certified,
so boundary stations retain legacy daily behavior with no secondary year state
or additional RNG. The accepted record is retained in the
[A8b work package](work-packages/20260715-a8b-secondary-year-fallback/package.md).

A8c's explicit six-station routed pilot completed on 2026-07-15. All replay,
nested-horizon, fallback, provenance, and faithful-regression checks passed,
and both registered daily target families improved at both horizons. The
candidate stopped because wet-amount means missed the monthly budget broadly,
integrated time-to-peak medians collapsed to zero, and changing precipitation
occurrence propagated through CLIGEN's wet/dry-conditioned Boise dew-point and
Alamosa wind-speed paths. These are model-structure results, not a fallback or
runtime hold. The exact record is retained in the
[A8c work package](work-packages/20260715-a8c-routed-daily-pilot/package.md).

No A8d confirmation, WEPP response study, threshold relaxation, coefficient
retuning, or public-default change follows. A9 is the separately roadmapped
new family: before implementation it must jointly specify wet-amount
calibration, precipitation-conditioned downstream variables, and storm
time-to-peak semantics rather than treating them as post-generation guards.

Monsoonal climates were a mandatory stratum in A8c. Their
annual precipitation alone is not a safe routing variable: seasonal
concentration can leave dry-season occurrence states weakly identified even
when annual totals appear adequate. A8a found no excess monsoonal instability,
so a separate sequence would duplicate corpus, routing, and fallback work and
is not roadmapped.

A5f0 supplied the pivot into this queue. Its derived-only attribution returned
`RETIRE-SCALAR-IID-MECHANISM` for the exact
`a5e0_direct_annual_state_v1` mechanism and
`a5e0_direct_monthly_loading_fit_v1` recipe. Cross-month dependence supplied
70.6% and 67.9% of positive H1-family degradation at 30 and 100 years, one
component represented only 11.9–16.5% of fit-period annual-feature variance,
and all 96 active loadings responded with the expected sign (global median
realized/expected slope ratio 0.994). No one parameter seam met the frozen
five-of-six localization rule. The disposition is descriptive on the exposed
three-station development surface; it is not causal proof and does not reject
annual-state models generally.

A5f1 then retired the unshipped A5e0 runtime from current `main`: crates.io has
no `cligen` crate, repository releases predate A5e0, and the exact historical
implementation remains reachable at `1ca40bb`. The closed specification,
schemas, report, and work-package evidence remain in place; no accepted public
interface or faithful behavior changed.

A5e0 remains immutably retained with status
`EXECUTED-HOLD-PROSPECTIVE-BOUNDARY`: its specification, implementation, and
analyzer were not bound at the claimed prospective boundary, so A5f0 does not
retroactively ratify its climate decision. No default or public interface
changed.

The conditional A5e1 expansion is removed from the queue and remains
unscaffolded and unauthorized. A5f0 found no basis for a bounded seam ablation,
so no repair or clean-reproduction chain follows. A7a measured the published
competing explanation that daily precipitation structure contributes to the
aggregate deficit; A7b then found no registered mechanism feasible across the
complete development surface. A7 was not an A5 repair and did not inherit an
A5 candidate.

Exact per-output gates are limited to engineering invariants: faithful-mode
identity, deterministic replay and provenance, fail-closed inputs, valid
calendars and values, and the same-seed 30-year output being the prefix of its
100-year output. Climate moments, dependence, storm descriptors, and winter
behavior are ensemble evaluation targets. Exact finite-path marginal replay,
nested optimized counts, path annealing, and all-station/all-seed climate gates
are not production requirements.

A7c and A7d are closed, unscaffolded conditional concepts rather than active
roadmap items because A7b did not select a mechanism. Wet/dry-conditioned
radiation, full subdaily forcing, external storm benchmarking, and
multisite/spatial generation remain later studies.
Single-storm generation remains deprecated.

The closed selector exploration remains in the work-package catalog:
[A5d0](work-packages/20260714-a5d0-successor-feasibility-calibration/package.md),
[A5d1](work-packages/20260714-a5d1-selector-feasibility/package.md), and
[A5d1b](work-packages/20260714-a5d1b-finite-path-realization/package.md), and
[A5e0](work-packages/20260714-a5e0-direct-annual-state-pilot/package.md), with
the derived disposition in
[A5f0](work-packages/20260714-a5f0-annual-state-failure-attribution/package.md).
The selector branch's stationary-weight result and finite-path failures remain
useful evidence, but its count-search holds do not govern the A5e0
evidence-boundary disposition or A5f0's mechanism-specific retirement.

The A5a–A5c sequence is complete. **A5c executed** (2026-07-14,
[`20260714-a5c-interannual-profile-adjudication`](work-packages/20260714-a5c-interannual-profile-adjudication/package.md))
and accepted [ADR-0004](decisions/0004-a5b-interannual-no-promotion.md): none
of the seven independently versioned A5b candidates passed all climate gates
at both horizons, so no public station model or generation profile was
promoted. The evidence is exploratory for model selection and may support the
conservative rejection only. `faithful_5_32_3` remains the default; station
schema, station model, generation profile, provenance, and output versions
remain independent and unchanged. Any successor considered for promotion
requires a new prospective study with analytic feasibility, monthly variance
reallocation, integrated daily precipitation structure, prospectively
calibrated guards, and complete downstream evidence.

The preceding quality arc (ADR-0002, Q1-Q4) is complete. Both closing
adjudications were ratified by the operator on 2026-07-10 on the R1-amended
record: **ADR-0003 Accepted** (`qc_filter` user-facing, default `faithful`,
`off` a considered opt-in for 100-year variance-priority runs) and **the
fast-batch line retired** (SPEC-FAST-BATCH-V1 → RETIRED; reopening condition
pinned).

The closed arc:

- **Q3 executed** (2026-07-10,
  [`20260710-q3-qc-filter-dissection`](work-packages/20260710-q3-qc-filter-dissection/package.md)):
  `qc_filter: faithful | off` implemented (SPEC-RUNSPEC rev 5;
  metrics_version 2 counterfactuals); the ratified 102-run dissection
  quantified the frontier — ~52% of unconditioned batches fail the
  QC verdicts in every regime (faithful's actual discard cost is far
  larger where it retries), the convergence buy is real with an
  estimator-sensitive horizon profile (R1-corrected), the
  interannual-variability cost is material at both horizons and
  farther from observed climate on 15/17 stations (single-burn Daymet;
  detrended 14/17, GHCN 6/8), and conditioning is the dominant
  generation cost (1.70× median / 8.8× corpus total).
  **ADR-0003 Accepted** (operator, 2026-07-10, on the R1-amended
  draft: user-facing, default `faithful`, `off` a considered opt-in
  for 100-yr variance-priority runs).
- **Q4 executed** (2026-07-10,
  [`20260710-q4-fast-batch-adjudication`](work-packages/20260710-q4-fast-batch-adjudication/package.md)):
  same-instrument comparison against the qc_off re-baseline: quality
  legs pass (the batch line is equivalent, not better); the
  performance leg was not evaluable as pre-registered (R1 finding 2;
  observed end-to-end gain 1.32× on this host). **Retirement
  ratified** (operator, 2026-07-10) as a portfolio decision with a
  pinned reopening condition.

Dependencies are real, not ceremonial: Q1 (complete) is the
instrument every later item reports through; Q2 (complete) supplies
the regime corpus (and the packaging substrate) Q3/Q4 adjudicate
over; Q3's qc_off re-baseline is the denominator of Q4's performance
case.

**Q2 (station databases + deployability) is complete** (2026-07-10,
[`20260710-q2-station-db`](work-packages/20260710-q2-station-db/package.md)):
the five production collections (us-legacy, us-2015, ghcn-intl, au,
chile) ship as hash-pinned GitHub-release payloads outside the crate
(SPEC-STATION-DB rev 1); `cligen stations sync` is the only
network-touching operation; `nearest` reproduces an independent
oracle across all collections; a fresh install → sync → run
round-trip reproduces the goldens byte-identically through the
cache; `cargo publish --dry-run` is clean at 163.5 KiB. The repo went
public same-day: tokenless `sync` verified for all five collections
(`CLIGEN_SYNC_TOKEN` remains supported but is no longer required).
Addendum: au payload revised to 2026.07.1 — longitudes corrected to
east-positive at the source (pars + catalog, jimf-cligen532
`ddfa671d`), operator-directed
([addendum](work-packages/20260710-q2-station-db/artifacts/au-longitude-correction.md)).

**Q1 (quality-report instrument) is complete** (2026-07-10,
[`20260710-q1-quality-report`](work-packages/20260710-q1-quality-report/package.md)):
every `cligen run` emits a `*.cli.quality.json` sidecar (groups A-D +
group P process metrics, per-decade blocks, byte-deterministic;
SPEC-QUALITY-REPORT active rev 4 with published JSON Schema), and
`cligen quality <file.cli> --par <file.par>` measures any WEPP-format
`.cli` post hoc — legacy-Fortran output included. Faithful golden
byte identity was untouched throughout.

## Other deferred augmentations

These remain outside the active A7 precipitation sequence and may reorder on
operator direction. Each lands behind a versioned profile or specification.

| # | Item | Mechanism | Acceptance |
|---|---|---|---|
| A2 | **Native f64 mode** | Uniform-f64 engine; measured faithful↔native divergence characterization; the idiomatic destination architecture (faithful modules graduate to executable spec) | Divergence documented per variable; profile `native-f64-v1`; quality report ≥ faithful on groups A/B |
| A3 follow-up | **General observed calendar imputation** | Separate explicit fill policies from producer-supplied dates | Preserve source masks and disclose every generated value |
| A4b | **Station mutation and localization utilities** | Provenance-stamped PRISM localization, future-climate deltas, and mean/CV scaling against the modern station schema; no mutation operation selects generation behavior. | Every mutation is explicit and deterministic, carries complete lineage into output provenance, and produces a schema-valid declared station model. |
| A6 | **PyO3 surface** (SPEC-PYO3) | Python bindings, Arrow zero-copy hand-off | wepppy consumes without flatfiles |

**The faithful-mode port (items 1-8) is complete** (2026-07-09,
`20260709-output-cli-port`): `cligen run` on the 12 golden runspecs
reproduces the golden `.cli` files byte-identically. Faithful mode is
now ADR-0002 scaffolding: frozen, gated, carrying the ablation
platform for Q3 and the compatibility bridge — with its retirement
condition on record.
