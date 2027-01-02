# Interface Specifications

Specifications for every surface another party depends on: file formats,
API seams, producer/consumer boundaries. The rule this directory enforces
(ADR-0001 §5): **no interface whose semantics live only in a binary.**

## Model

One document per surface, `SPEC-<NAME>.md`. Each spec states:

- **Surface** — what is being specified (format, API seam, CLI behavior).
- **Producers / consumers** — who writes it, who reads it, on which side
  of the boundary authority sits.
- **Authority basis** — for ported behavior, the `reference/cligen532/`
  source locations that define it (source-code authority per ADR-0001);
  for extensions, the generation profile that introduces it.
- **Semantics** — fields, units, invariants, failure behavior. Fail-closed
  is the default posture for malformed input.
- **Provenance obligations** — what lineage the surface must carry
  (profile, seed, par lineage, program version) where applicable.

Specs are authored with or before the code that implements them, inside
the owning work package. Keep them as short as correctness allows; this is
not the openWEPP science-contract apparatus and should not grow its
machinery without an ADR.

## Registry

| Spec | Surface | Status |
|---|---|---|
| [SPEC-QUANTIZED-PARQUET](SPEC-QUANTIZED-PARQUET.md) | Portable hourly weather, daily projections, field encodings and standalone Rust decoder | Private v1 verified through [QP4](../work-packages/20261231-quantized-parquet-qp4/package.md) |
| [SPEC-DAILY-CODEC](SPEC-DAILY-CODEC.md) | Historical daily weather, timed storms, source identity and standalone Rust decoder for WEPP-Forest | deferred after DC0-S |
| [SPEC-GHCNH-IMPUTATION](SPEC-GHCNH-IMPUTATION.md) | Hourly reconstruction, [solar development](SPEC-GHCNH-IMPUTATION.md#solar-development-experiment), [validation](SPEC-GHCNH-IMPUTATION.md#solar-validation) and [comparison](SPEC-GHCNH-IMPUTATION.md#daily-solar-comparison), [solar forcing](SPEC-GHCNH-IMPUTATION.md#solar-forcing-experiment), daily projection and [daily](ghcnh-comparison-v1.schema.json), [daily temperature and dew point](ghcnh-thermo-v1.schema.json), [daily wind](ghcnh-wind-v1.schema.json) and [hourly rain](ghcnh-precip-comparison-v1.schema.json) receipts | proposed research interface |
| [SPEC-GHCNH-NATIONAL](SPEC-GHCNH-NATIONAL.md) | Rust station screening and holdout | research only |
| [SPEC-GHCNH-STATION-ARCHIVE](SPEC-GHCNH-STATION-ARCHIVE.md) | Observed station parameters, humidity extrema and masks | research only |
| [SPEC-SNOTEL](SPEC-SNOTEL.md) | NRCS SNTL archive and screening, P0–P10 precipitation, S0–S8 temperature, joint humidity, N0–N7 wind, L0–L5 solar, P8, S7–S8, R5–R6, N2/N4 and L3/L5 validation | research only |
| [SPEC-STATION-EXPLORER](SPEC-STATION-EXPLORER.md) | Combined GHCN and SNOTEL map, station profiles, monthly evidence, comparisons and static releases | Q0–Q2 and E0–E1 implemented |
| [SPEC-CLIGEN-BUILD](SPEC-CLIGEN-BUILD.md) | Offline GHCN and SNOTEL builds, dependency tracking, verified reuse, publication and cleanup | B1–B6 implemented for frozen national inputs and controlled mutation fixtures |
| [SPEC-STATION-CLIMATE](SPEC-STATION-CLIMATE.md) | Native DuckDB with hourly, daily and monthly station climate | research v2 and expanded GHCN v3 and v4 |
| [SPEC-GHCN-WEATHER-SUPPLEMENT](SPEC-GHCN-WEATHER-SUPPLEMENT.md) | GHCN hourly and daily temperature, humidity, radiation and wind | research v1 |
| [SPEC-GHCNH-PRISM](SPEC-GHCNH-PRISM.md) | Spokane hourly pilot with daily PRISM predictors | research only |
| [SPEC-EXECUTABLE-METADATA](SPEC-EXECUTABLE-METADATA.md) | Capability query and executable sidecars | active (probe v4, sidecars v1–2) |
| [SPEC-PAR](SPEC-PAR.md) | Station parameter (`.par`) format + typed par model | active |
| [SPEC-STATION-DOCUMENT](SPEC-STATION-DOCUMENT.md) | Modern fixed-monthly station JSON + shared typed model ([JSON Schema](station-document.schema.json)) | active (rev 1; A4a) |
| [SPEC-STATION-ALPHA](SPEC-STATION-ALPHA.md) | Direct depth-conditioned half-hour fractions for native station parameters | proposed |
| [SPEC-US-2027-EVIDENCE](SPEC-US-2027-EVIDENCE.md) | B1 and B2 station and source audit | research only |
| [SPEC-US-2027-B3](SPEC-US-2027-B3.md) | B3 reconciliation, provisional flags and immutable identities | research only |
| [SPEC-US-2027-AGREEMENT](SPEC-US-2027-AGREEMENT.md) | Fixed B3.1 station and monthly agreement grades for the 2027 series | B4 research contract |
| [SPEC-US-2027-B4](SPEC-US-2027-B4.md) | Provisional private database and static station views | B4 research contract |
| [SPEC-US-2027-B6](SPEC-US-2027-B6.md) | Scientific notebook, B3.2 and reproducible opt-in release | B5a through B6 |
| [SPEC-US-2027-B5](SPEC-US-2027-B5.md) | Frozen geographic transfer and paired climate simulations | B5 research only |
| [SPEC-A8C-ROUTED-DAILY](SPEC-A8C-ROUTED-DAILY.md) | Historical A8c station route, integrated daily precipitation mechanism, fallback, RNG, and pilot boundary | **RETIRED** (rev 1; runtime and accepted schemas removed by A8c1) |
| [SPEC-A9-RESEARCH-FOUNDATION](SPEC-A9-RESEARCH-FOUNDATION.md) | Research-only successor fit, objective, data-role, RNG, calibration, and confirmation contracts ([fit schema](a9-fit-artifact-v1.schema.json), [objective schema](a9-objective-registry-v1.schema.json), [data-role schema](a9-data-role-manifest-v1.schema.json)) | research-only (rev 1; A9a; no accepted runtime identifier) |
| [SPEC-A10-CORPUS](SPEC-A10-CORPUS.md) | Research-only normalized corpus, roles, shards, offline transfer manifests, and canonical Daymet calendar profile | research-only (rev 2; A10M1/calendar hardening; no accepted runtime identifier) |
| [SPEC-A10-NEURAL-CANDIDATE](SPEC-A10-NEURAL-CANDIDATE.md) | Research-only A10 model, fit/checkpoint, and nested generated-stream contracts ([model](a10-model-v1.schema.json), [checkpoint](a10-fit-checkpoint-v1.schema.json), [stream](a10-generated-stream-v1.schema.json)) | research-only (rev 1; A10M3; no accepted runtime identifier) |
| [SPEC-A10-SELECTOR-BENCHMARK](SPEC-A10-SELECTOR-BENCHMARK.md) | Research-only paired B0/B1 applicability, clean-process CPU generation benchmark, runtime boundaries, and deterministic selector ([evidence schema](a10-selector-evidence-v1.schema.json)) | research-only (rev 2; A10M5R1 process-lineage correction; no selected candidate) |
| [SPEC-A10-REFINEMENT-TRAJECTORY](SPEC-A10-REFINEMENT-TRAJECTORY.md) | Prospective post-A10M5 family, capacity-knee, realized-dispersion, N3/elevation, spatial-generalization, and promotion sequence | research-only (rev 1; ADR-0005; no selected candidate) |
| [SPEC-A10-NEURAL-CANDIDATE-V2](SPEC-A10-NEURAL-CANDIDATE-V2.md) | Research-only conditional wet-day family and capacity-ladder surface ([model](a10-model-v2.schema.json), [result](a10-capacity-screen-v2.schema.json)) | research-only (rev 2; A10M5R3; no public runtime identifier) |
| [SPEC-A10-ARCHITECTURE-IDENTIFICATION](SPEC-A10-ARCHITECTURE-IDENTIFICATION.md) | Research-only open-loop, observation-conditioned, and generated-feedback structural diagnostic with conditional fresh temporal adjudication | research-only (rev 1; A10M5R7; no public runtime identifier) |
| [SPEC-A10-CLIMATE-STATISTICS-TRAINING](SPEC-A10-CLIMATE-STATISTICS-TRAINING.md) | Research-only same-P1 control/treatment objective using realized monthly and annual precipitation/Tmax/Tmin statistics and dispersions | research-only (rev 2; A10M5R8 calendar hardening; no public runtime identifier) |
| [SPEC-A10-CLIMATE-NORMAL-RESIDUAL](SPEC-A10-CLIMATE-NORMAL-RESIDUAL.md) | Research-only candidate-fit monthly climate-normal baseline versus a frozen-baseline persistent stochastic residual state | research-only (rev 1; A10M5R9; no public runtime identifier) |
| [SPEC-A10-ARCHITECTURE-PORTFOLIO](SPEC-A10-ARCHITECTURE-PORTFOLIO.md) | Research-only parallel matched-seed comparison of five stochastic climate architecture families at P1/P2 capacity | research-only (rev 1; A10M5R10; no public runtime identifier) |
| [SPEC-A10-RETAINED-ADAPTER-TEMPORAL](SPEC-A10-RETAINED-ADAPTER-TEMPORAL.md) | Research-only realized temporal generalization of the three retained residual adapters under the ratified A10 protocol | research-only (rev 1; A10M5R11; no public runtime identifier) |
| [SPEC-A10-CONTINUOUS-LATENT-TEMPORAL](SPEC-A10-CONTINUOUS-LATENT-TEMPORAL.md) | Research-only matched comparison of continuous medium and hierarchical medium-plus-slow latent weather processes | research-only (rev 1; A10M5R12; no public runtime identifier) |
| [SPEC-A10-EXTERNAL-NORMAL-CONDITIONING](SPEC-A10-EXTERNAL-NORMAL-CONDITIONING.md) | Research-only normals-conditioned candidate contract: matched P2 adapter and backbone-free replacement pairs under the unchanged temporal protocol | research-only **RATIFIED** (rev 2; A10M5R15/A10M5R15R1; ADR-0006/0007) |
| [SPEC-A10-STOCHASTIC-PRISM-COMPARATOR](SPEC-A10-STOCHASTIC-PRISM-COMPARATOR.md) | Cargo-installed `cligen prism` sync/query/run surface that selects a station, localizes six `.par` rows to hash-pinned Norm91m monthly ppt/Tmax/Tmin, and runs unchanged faithful CLIGEN with complete provenance | active public preprocessing surface (rev 5; explicit all-dry occurrence repair profile; ordinary and faithful profiles unchanged) |
| [SPEC-A11-FORCED-STOCHASTIC-GENERATOR](SPEC-A11-FORCED-STOCHASTIC-GENERATOR.md) | Research-only externally forced monthly/annual climate, deterministic moment reconciliation, conditional daily oracle, evidence, and attempt lineage | research-only rev 1; A11 held on contract nonconformance; no accepted runtime identifier |
| [SPEC-A11-EXPLORATORY-STRATEGY-LAB](SPEC-A11-EXPLORATORY-STRATEGY-LAB.md) | Versioned exploratory laboratory for multiple non-neural annual/monthly strategies and shared conditional daily primitives | research-only implemented rev 1; no confirmation or promotion authority |
| [SPEC-A11-INTERANNUAL-FAMILY-STABILITY](SPEC-A11-INTERANNUAL-FAMILY-STABILITY.md) | Multi-member full-family comparison of circular-block and Gaussian interannual laws under fixed nearest forcing | research-only rev 1; A11E5 prospective development evaluation |
| [SPEC-A11-DIRECTIONAL-ERROR-ATTRIBUTION](SPEC-A11-DIRECTIONAL-ERROR-ATTRIBUTION.md) | Signed variance and dependence attribution for the exact A11E5 replay grid | research-only rev 1; A11E5D directional diagnostic |
| [SPEC-A11-FAITHFUL-BASELINE-COMPARISON](SPEC-A11-FAITHFUL-BASELINE-COMPARISON.md) | Observed-target comparison of circular block against faithful/legacy CLIGEN with cryptographic stream provenance | research-only rev 1; A11E6 prospective development evaluation |
| [SPEC-A11-FAITHFUL-TEMPERATURE-QC-ATTRIBUTION](SPEC-A11-FAITHFUL-TEMPERATURE-QC-ATTRIBUTION.md) | Temperature-specific attribution of faithful cumulative QC conditioning versus fixed-parameter structure | research-only rev 1; A11E7 prospective development ablation |
| [SPEC-A11-DETERMINISTIC-COHORT-JOINT-FOUNDATION](SPEC-A11-DETERMINISTIC-COHORT-JOINT-FOUNDATION.md) | First nested thermal residual component plus deterministic full-cohort generation, scoring, selection, and provenance | retired research record; A11E13 |
| [SPEC-A11-THERMAL-MEAN-REGRESSION-ATTRIBUTION](SPEC-A11-THERMAL-MEAN-REGRESSION-ATTRIBUTION.md) | Attribution of A11E8 thermal mean regression to latent-state drift and tenths quantization | research-only rev 1; A11E9 executed, centering supported |
| [SPEC-A11-CENTERED-THERMAL-PROSPECTIVE-VALIDATION](SPEC-A11-CENTERED-THERMAL-PROSPECTIVE-VALIDATION.md) | Fresh-burn validation of the centered exactly balanced rank-one thermal component | retired research record; A11E13 |
| [SPEC-A11-COHORT-TEMPORAL-INSTABILITY-ATTRIBUTION](SPEC-A11-COHORT-TEMPORAL-INSTABILITY-ATTRIBUTION.md) | Retrospective attribution of A11E10 cohort lag-one and low-frequency failures | research-only rev 1; A11E11 executed, station-concentrated |
| [SPEC-A11-STATION-LOADING-SIGNAL-INFLUENCE](SPEC-A11-STATION-LOADING-SIGNAL-INFLUENCE.md) | Station loading, rendered-signal, association, and leave-one-out attribution for A11E10 failures | research-only rev 1; A11E12 executed, no common rule |
| [SPEC-A11-THERMAL-SUCCESSOR-LAW-FREEZE](SPEC-A11-THERMAL-SUCCESSOR-LAW-FREEZE.md) | Retirement of IID thermal laws and frozen station-AR(1) oracle feasibility | research-only rev 1; A11E13 executed, transfer required |
| [SPEC-A11-AR1-PARAMETER-TRANSFER](SPEC-A11-AR1-PARAMETER-TRANSFER.md) | Candidate-fit global and regime-median transfer of AR(1) persistence to development stations | research-only rev 2; A11E14 executed, regime transfer supported |
| [SPEC-A11-TRANSFERRED-AR1-FRESH-BURN-VALIDATION](SPEC-A11-TRANSFERRED-AR1-FRESH-BURN-VALIDATION.md) | Prospective fresh-identity validation of transferred regime-median AR(1) persistence | research-only rev 1; A11E15 executed and validated |
| [SPEC-A11-REGIME-LOADING-TRANSFER](SPEC-A11-REGIME-LOADING-TRANSFER.md) | Candidate-fit residual-covariance transfer of regime thermal loadings | research-only rev 1; A11E16 executed, thermal campaign retired |
| [SPEC-A11-OBSERVED-MONTHLY-COHERENCE](SPEC-A11-OBSERVED-MONTHLY-COHERENCE.md) | Distribution and proxy-sensitivity diagnostic for historical monthly-temperature coherence | research-only rev 1; A11E17 executed, penalty resampling-robust |
| [SPEC-A11-OBSERVED-EXPLORATORY-EXECUTION](SPEC-A11-OBSERVED-EXPLORATORY-EXECUTION.md) | Role-correct observed-development comparison of integrated annual strategies, two-part physical daily adapter, and mask-normalized Daymet estimands | research-only rev 1; A11E1 executed; no confirmation or promotion authority |
| [SPEC-A11-NEAREST-CANDIDATE-FORCING](SPEC-A11-NEAREST-CANDIDATE-FORCING.md) | Single-factor nearest-candidate-fit forcing-location test for the retained exploratory circular-block arm | research-only rev 1; A11E2 executed and supported for exploration; no confirmation or promotion authority |
| [SPEC-A11-MULTI-MEMBER-FORCING-STABILITY](SPEC-A11-MULTI-MEMBER-FORCING-STABILITY.md) | Eight-member common-RNG stability screen for the frozen regional-median and nearest-candidate forcing adapters | research-only rev 1; A11E3 executed and stable for exploration; no confirmation or promotion authority |
| [SPEC-A11-HETEROGENEITY-ATTRIBUTION](SPEC-A11-HETEROGENEITY-ATTRIBUTION.md) | Exact station-level conditional attribution of A11E3 heterogeneity to ranked candidate distance and regime mismatch | research-only rev 1; A11E4 executed `NO_STABLE_METADATA_ASSOCIATION`; no selector, confirmation, or promotion authority |
| [SPEC-A12-STATION-SELECTION-EVALUATION](SPEC-A12-STATION-SELECTION-EVALUATION.md) | Fit-validation comparison of closest, current PRISM rank-sum, and WEPPpy-style elevation/PRISM donor selection | research-only rev 1; A12 held on unlocalizable donor before scoring; no runtime-default or confirmation authority |
| [SPEC-A12R1-LOCALIZABILITY-AWARE-SELECTION](SPEC-A12R1-LOCALIZABILITY-AWARE-SELECTION.md) | Explicit all-dry occurrence repair plus prospective full-localization feasibility comparison for closest, current, and elevation/PRISM station selection | rev 2; opt-in repair executed; A12R2 repair-vs-filter comparison held before scoring; localizability-only successor pending; no default change or confirmation authority |
| [SPEC-A12R2-LOCALIZABILITY-REPAIR-COMPARISON](SPEC-A12R2-LOCALIZABILITY-REPAIR-COMPARISON.md) | Prospective 240-site comparison of repaired raw donors and ordinary-localizable selector arms | research-only rev 1; executed HOLD on four repair-ineligible sites before scoring; no default change or confirmation authority |
| [SPEC-A12R3-LOCALIZABLE-SELECTOR-QUALITY](SPEC-A12R3-LOCALIZABLE-SELECTOR-QUALITY.md) | Prospective 240-site quality comparison of closest, current rank-sum, and elevation-reference selectors after ordinary-localizability filtering | research-only rev 1; executed `CLOSEST_PREFERRED`; no default change or confirmation authority |
| [SPEC-A12R4-STATION-SOURCE-CLI](SPEC-A12R4-STATION-SOURCE-CLI.md) | Public `cligen prism run` station-source modes, default, validation, failure, and receipt semantics | active implementation contract rev 1 |
| [SPEC-A13-CYCLIC-STATE-PREDICTABILITY](SPEC-A13-CYCLIC-STATE-PREDICTABILITY.md) | Held-out predictability of a station-compatible rank-two cyclic monthly-temperature state | research-only rev 1; A13M0 executed, not supported |
| [SPEC-A13-INDEPENDENT-MONTHLY-STATE](SPEC-A13-INDEPENDENT-MONTHLY-STATE.md) | Held-out predictability of independent monthly interannual temperature variance | research-only rev 1; A13M1 supported on full diagnostic predictor surface |
| [SPEC-A13-STATION-AVAILABLE-PREDICTORS](SPEC-A13-STATION-AVAILABLE-PREDICTORS.md) | Repeat independent-month transfer using predictors available for every legacy U.S. station | research-only rev 1; A13M2 supported |
| [SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION](SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION.md) | Fresh CLIGEN validation of station-predicted independent monthly persistent temperature states | research-only rev 1; A13M3 executed and rejected |
| [SPEC-LEMHI-AGENT-TOOLKIT](SPEC-LEMHI-AGENT-TOOLKIT.md) | Agent workflow lifecycle, provider contracts, receipts, safety boundaries, cleanup, and ordered composed admission-checker identities for Lemhi | authoritative (rev 3; composed admission identity hardening specified) |
| [SPEC-LEMHI-CANONICAL-CONFIGURATION](SPEC-LEMHI-CANONICAL-CONFIGURATION.md) | Immutable runtime semantics, smoke attestations, designation indexes, and invalidation policy for A10 Lemhi GPU agents | authoritative (rev 2; v1 historical current-at-issuance, v2 candidate pending smoke) |
| [SPEC-LEMHI-MULTI-GPU-CAPABILITY](SPEC-LEMHI-MULTI-GPU-CAPABILITY.md) | Single-node one/two-L40 canonical capacity, exceptional three/four-L40 validation, and scheduler-pending allocation-start admission | authoritative (rev 3; A10M5O1/A10M5O2/A10M5O2D1; ADR-0008) |
| [SPEC-CLI-TEXT](SPEC-CLI-TEXT.md) | Frozen `.cli` text output + mandatory provenance companion | active (rev 1; A1) |
| [SPEC-CLI-DIFF](SPEC-CLI-DIFF.md) | `.cli` field-wise trajectory differ | active |
| [SPEC-CLI-PARQUET](SPEC-CLI-PARQUET.md) | Parametric typed row stream + `.cli.parquet` output ([v1](cli-parquet-v1.fields.json), [v2](cli-parquet-v2.fields.json), [v3](cli-parquet-v3.fields.json), [header](climate-header-v2.schema.json)) | active (rev 3, A3, A4a-STOCH and hourly air) |
| [SPEC-GENERATION-PROFILES](SPEC-GENERATION-PROFILES.md) | Versioned generator-profile selector + `qc_filter` conditioning knob + CLI declaration | active (rev 8, hourly air) |
| [SPEC-FAST-BATCH-V1](SPEC-FAST-BATCH-V1.md) | Fast-batch-v1 runtime contract + quality assessment (design study of record) | **RETIRED** (Q4 adjudication ratified 2026-07-10; v0 stays a closed spike) |
| [SPEC-QUALITY-REPORT](SPEC-QUALITY-REPORT.md) | Machine-readable per-run climate quality report (the ADR-0002 instrument; [envelope 7](quality-report-s7-m3.schema.json), [envelope 6](quality-report-s6-m3.schema.json), [K10 envelope 4](quality-report-s4-m3.schema.json), [K10 envelope 5](quality-report-s5-m3.schema.json), [envelope 3](quality-report-s3-m3.schema.json), [envelope-2/metrics-3 schema](quality-report-s2-m3.schema.json), [frozen envelope-2/metrics-2 schema](quality-report-v2.schema.json), [preserved v1 schema](quality-report-v1.schema.json), [union](quality-report.schema.json)) | active (rev 12, envelopes 2–7, metrics 3) |
| [SPEC-OBSERVED-TARGET-CORPUS](SPEC-OBSERVED-TARGET-CORPUS.md) | Independently versioned, hash-pinned observed targets for A5 candidate fitting and held-out evaluation | active (rev 1 — A5a; [v1 schema](observed-target-corpus-v1.schema.json)) |
| [SPEC-A5-EVALUATION](SPEC-A5-EVALUATION.md) | Fixed A5 candidate matrix, aggregation hierarchy, promotion gates, executable observed-target bootstrap, experimental A5b lineage boundary, and separate downstream-WEPP response protocol ([metric-cell manifest v1](a5-climate-gate-metrics-v1.json), [manifest schema](a5-climate-gate-metrics-v1.schema.json), [WEPP response v1 schema](a5-wepp-response-v1.schema.json)) | active (rev 3 — A5b prospective amendment) |
| [SPEC-A5B-CANDIDATES](SPEC-A5B-CANDIDATES.md) | Experimental A5b coefficient-augmented station bundles, seven fixed candidate models, independent overlay plans, run records, and sealed evidence manifest ([station schema](a5b-augmented-station-v1.schema.json), [plan schema](a5b-overlay-plan-v1.schema.json), [run-record schema](a5b-run-record-v1.schema.json), [evidence schema](a5b-candidate-evidence-v1.schema.json)) | active (rev 1 — A5b; not a promoted profile) |
| [SPEC-A5E0-PILOT](SPEC-A5E0-PILOT.md) | Experimental direct annual-state pilot: analytic coefficient fit, isolated generator seam, deterministic extension/faithful RNG partitioning, and sealed campaign evidence ([coefficient schema](a5e0-coefficients-v1.schema.json), [campaign schema](a5e0-campaign-evidence-v1.schema.json)) | retired (rev 1 — exploratory execution held at prospective boundary; not promoted; runtime retired by A5f1, historical specification retained) |
| [SPEC-STATION-DB](SPEC-STATION-DB.md) | Station collections, hash-pinned manifests, local cache, `cligen stations` (data outside the crate) | active (rev 2; A4a local converter) |
| [SPEC-OBSERVED-INPUT](SPEC-OBSERVED-INPUT.md) | Observed-series input seam (legacy `.prn` compatibility surface) | active |
| [SPEC-STOCHASTIC-CALIBRATION](SPEC-STOCHASTIC-CALIBRATION.md) | Offline daily station companion and fit qualification | offline v1, A4b-STOCH development |
| [SPEC-A4E](SPEC-A4E.md) | Private station adjustment, pressure, phase and quality disclosure | study only, v1 |
| [SPEC-STOCHASTIC-JOINT](SPEC-STOCHASTIC-JOINT.md) | Conditional empirical weather experiment at New Meadows | offline v1, A4c-STOCH development |
| [SPEC-STOCHASTIC-PARQUET](SPEC-STOCHASTIC-PARQUET.md) | Continuous generated weather with derived RH in climate v2 | active, A4a-STOCH |
| [SPEC-OBSERVED-HOURLY-PARQUET](SPEC-OBSERVED-HOURLY-PARQUET.md) | Daily and hourly [binding](observed-hourly-v1.schema.json), [climate 3](cli-parquet-v3.fields.json), [provenance 6](provenance-v6.schema.json), [quality 7](quality-report-s7-m3.schema.json), [probe 4](capabilities-v4.schema.json) | active opt-in revision 1 |
| [SPEC-OBSERVED-PARQUET](SPEC-OBSERVED-PARQUET.md) | One mapped observed Parquet file per series, daily RH or VPD extrema and climate Parquet v2 for WEPP Forest ([flow](../observed-weather-flow.md)) | active rev 6, [normalized input](observed-parquet-v1.schema.json) |
| [SPEC-GENERATOR-CORE](SPEC-GENERATOR-CORE.md) | Generator core: seed/state ownership, faithful-mode shapes | active |
| [SPEC-FAITHFUL-GENERATION](SPEC-FAITHFUL-GENERATION.md) | End-to-end continuous stochastic + hybrid observed climate-generation behavior | active |
| [SPEC-PROVENANCE](SPEC-PROVENANCE.md) | Independently versioned generated-artifact lineage shared by text, Parquet, and quality output ([v1 schema](provenance-v1.schema.json), [v2](provenance-v2.schema.json), [v3](provenance-v3.schema.json), [v4](provenance-v4.schema.json), [v5](provenance-v5.schema.json), [v6](provenance-v6.schema.json), [union](provenance.schema.json)) | active (versions 1–6) |
| [SPEC-RUNSPEC](SPEC-RUNSPEC.md) | `inp.yaml` run specification + `cligen` CLI surface (no legacy interface) | active (rev 11, hourly air) |
| SPEC-PYO3 | Python API surface | planned |
