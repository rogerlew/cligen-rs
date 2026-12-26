# SPEC-GENERATION-PROFILES — Declared Generator Behavior Profiles

Status: active (rev 8 adds hourly air, rev 7 adds continuous v2, rev 6 adds WEPPpy K10, rev 5 adds observed Parquet, rev 4; A1 distinguishes canonical structured profile IDs from
legacy command-marker spelling; rev 3 adds the `qc_filter` policy knob under
ADR-0002; v1 design draft linked below)
Surface: the `generation_profile` and `qc_filter` selectors in a rev-1
runspec and their required declaration in generated `.cli` header
provenance.

## Producers / consumers

Producer: the `cligen` runspec resolver and generation orchestrator.
Consumers: CLI-output readers, benchmark tooling, and any future provenance
collector. The selector is an extension surface; the faithful algorithm
remains defined by `reference/cligen532/cligen.f` under ADR-0001.

## Runspec field

`generation_profile` is an optional top-level string. The currently accepted
values are:

| Value | Meaning | Output declaration |
|---|---|---|
| `faithful_5_32_3` | Default source-authority port. | Existing legacy-compatible header behavior is preserved for golden byte identity. |
| `fast_batch_v0` | Experimental, non-faithful four-lane monthly uniform-batch producer. | The writer appends `--generation-profile fast-batch-v0` to the CLI header command line. |
| `observed_parquet_v1` | [One mapped observed file](SPEC-OBSERVED-PARQUET.md), source RANDN storm engine and selectable QC. | Always append `--generation-profile observed-parquet-v1` and emit climate v2. |
| [observed_hourly_parquet_v1](SPEC-OBSERVED-HOURLY-PARQUET.md) | Mapped daily and hourly weather, original burn 0–99999, QC faithful or off. | Always append `--generation-profile observed-hourly-parquet-v1` before any QC suffix. Require climate 3, provenance 6 and quality 7/3 when enabled. |
| `wepppy_k10_v1` | Continuous or PRN with K10 burn | See matrix below. |
| `observed_parquet_wepppy_k10_v1` | Mapped weather with K10 burn | See matrix below. |
| `stochastic_parquet_v1` | Continuous with original burn and derived RH | [Continuous v2](SPEC-STOCHASTIC-PARQUET.md) |
| `stochastic_parquet_wepppy_k10_v1` | Continuous with K10 burn and derived RH | [Continuous v2](SPEC-STOCHASTIC-PARQUET.md) |

Both stochastic profiles require climate 2, burn 0–99999, provenance 5 and quality 6/3 when enabled.

## WEPPpy K10 (revision 6, cligen-rs 6.0.1)

The [fork at f7f337b](https://github.com/rogerlew/jimf-cligen532/blob/f7f337b026dc2eee18e098a3c5de72cd0c601a2e/cligen532/cligen.f#L723-L739)
adds one returned RANDN from K10 immediately after K9 in each burn iteration.
Count that draw on stream 10. Preserve initial states, warmup, QC, precision,
interpolation and every downstream operation. In 6.0.1 only these two explicit
selectors use RNG scheme `cligen_randn_wepppy_k10_v1` even at zero burn.

| YAML profile | Valid input | Inclusive burn range | Climate Parquet | Provenance | Quality / metrics |
|---|---|---|---|---|---|
| `wepppy_k10_v1` | continuous or observed PRN | 0–2147483647 | optional 1 | 3 | 4 / 3 |
| `observed_parquet_wepppy_k10_v1` | observed mapped only | 0–99999 | required 2 | 4 | 5 / 3 |

Runspec 1 adds both selectors. Reject other combinations including storms.
Both allow default `qc_filter: faithful` or explicit `off`. Only faithful QC
targets fork parity. Omission burns zero. No automatic wrapper defaults.
Always append `--generation-profile wepppy-k10-v1` or
`--generation-profile observed-parquet-wepppy-k10-v1` to the base echo,
including custom echoes, before any QC suffix. This terminal declaration takes precedence over the base text. Use the YAML spelling in
effective hashes, provenance, footer and rows. Retain text 1, climate layouts,
mapped processing and quality metrics. The new envelopes restrict profile,
RNG, version and mode together. Existing profile versions remain unchanged.
Post-hoc text measurement has no run provenance. Capabilities and executable
sidecar advance to v2. Verify the entire probe before requesting either profile.

Unknown values fail closed at YAML parsing. A profile can never be selected
implicitly by host, build target, or environment variable.

SPEC-PROVENANCE uses the runspec enum values exactly
as canonical structured identifiers. The
hyphenated `fast-batch-v0` text in `--generation-profile fast-batch-v0` is a
legacy-compatible command marker only; it is not a second profile identity.

## `qc_filter` — the conditioning policy knob (ADR-0002)

**Status: accepted and implemented** (Q3 package
`20260710-q3-qc-filter-dissection`, 2026-07-10; SPEC-RUNSPEC rev 5 and
the JSON Schema revved in the same change). `qc_filter` is rejected in
combination with `generation_profile: fast_batch_v0` — the pre-knob
profile is always unconditioned.

Generation policy decomposes into orthogonal declared knobs: the RNG
backend (`generation_profile`) and the quality-control conditioning
policy (`qc_filter`). `qc_filter` is an optional top-level runspec
string:

| Value | Meaning | Output declaration |
|---|---|---|
| `faithful` | Default. The source acceptance/retry protocol (K-S + normal mean/variance CI, cumulative, regeneration; `cligen.f:4002-4340`) applies to the active backend. On the faithful backend this preserves golden byte identity. | none (faithful default) |
| `off` | No conditioning: every produced batch is accepted. On the faithful backend, `RANDN`, the per-parameter streams, the column-5/9 zero masks, and the `ell` chain remain source-shaped; only the accept/retry loop and its QC accumulation are skipped. Trajectories diverge from faithful exactly where faithful rejected a batch. | The writer appends `--qc-filter off` to the CLI header command line. |

Unknown values fail closed. `qc_filter: off` is the ablation
configuration ADR-0002 names: it isolates what the Meyer conditioner
costs (interannual variability) and buys (30-year convergence),
measured by SPEC-QUALITY-REPORT groups A/B and priced by the group-P
counterfactual verdicts, which are evaluated diagnostically whenever
conditioning is off. Conditioning is a use-case choice —
convergence-priority (30-year agricultural horizons) versus
variance-priority (100-year native stochastic horizons) — never an
implicit behavior.

The combination `generation_profile: faithful_5_32_3` +
`qc_filter: faithful` is the byte-identity surface; every other
combination is a declared extension measured under ADR-0002.

## Profile evolution

The intended runtime surface remains the `inp.yaml` `generation_profile`
field: faithful `faithful_5_32_3` is the default, and a fast-batch extension
is an explicit alternative. Profile identifiers are versioned behavior
contracts, so the future alternative is named `fast_batch_v1`, not the bare
`fast_batch`. A bare name would not identify its generator, seed derivation,
mask semantics, or parity evidence.

[`SPEC-FAST-BATCH-V1`](SPEC-FAST-BATCH-V1.md) is **retired** (Q4
adjudication, operator-ratified 2026-07-10): `fast_batch_v1` is never
accepted by resolvers or the JSON Schema; the batch line reopens only
under the condition pinned in `20260710-q4-fast-batch-adjudication`.
`fast_batch_v0` remains an implemented, closed spike and is not a
parity candidate.

## fast_batch_v0 semantics

The profile replaces only the month-refill producer that normally calls
`ranset`. It fills all nine parameter columns and up to 31 days of the
existing `Crandom3State.ranary` matrix with deterministic f32 values strictly
inside `(0, 1)`. It does not update `ranset`'s cumulative QC state or execute
the K-S, normal-mean, normal-variance, or retry checks. Daily consumers keep
their existing parameter transforms and wet/dry decisions.

The profile deliberately does **not** preserve `ranset`'s conditional zero
masks. In faithful mode, parameter 5 (precipitation amount) is zero on days
the refill-time `RansetState.ell` chain calls dry, and parameter 9 (time to
peak) is zero on those days and on every observed-mode (`iopt = 6`) day.
`fast_batch_v0` instead supplies an open-interval uniform in every slot.
This removes the source's `bk7.v7 == 0.0` recovery path when the refill and
daily wet/dry chains desynchronize, and makes observed-mode parameter-9
storage nonzero even though the downstream observed path does not consume it.
These are declared distributional changes beyond QC removal and are required
attention cells for any stochastic-parity study.

The profile's master state is deterministically derived from the faithful
post-burn, post-warm seed surface. Its algorithm and seed derivation are
versioned by the `v0` name. It has no bit, trajectory, calibration, or
stochastic-equivalence claim relative to CLIGEN 5.32.3.

## Failure behavior

Malformed runspec values fail closed. A fast-profile output without its
required header marker is a writer error. Faithful runspecs remain on the
existing golden-identity acceptance path.
