# SPEC-PROVENANCE — Generated Climate Artifact Provenance

Status: active (hourly revision 6, continuous v2 revision 5, K10 revisions 3 and 4, preserving A1 revision 1 and A3 revision 2)
Surface: deterministic provenance shared by text companions, Parquet metadata,
and run-emitted quality reports.

## Hourly air for [observed_hourly_parquet_v1](SPEC-OBSERVED-HOURLY-PARQUET.md)

[Envelope 6](provenance-v6.schema.json) appends the resolved hourly binding
to the effective runspec and the reconstructed air digest to diagnostics.
The daily observed input remains separately identifiable.

## [Continuous climate v2](SPEC-STOCHASTIC-PARQUET.md)

[Version 5](provenance-v5.schema.json) binds the humidity derivation, donor header digest, generated coverage and the selected burn scheme.

## WEPPpy K10 extension in 6.0.1

The [WEPPpy K10 matrix](SPEC-GENERATION-PROFILES.md#wepppy-k10-revision-6-cligen-rs-601) binds [continuous and PRN v3](provenance-v3.schema.json)
and [mapped v4](provenance-v4.schema.json) to the effective profile, required
command suffix, QC, burn and `cligen_randn_wepppy_k10_v1` scheme. Use the
canonical field order and hash rules of revisions 1 and 2 respectively.
A zero burn retains this identity. The Rust V1 and V2 structure names refer
to the two climate families. Dispatch by the validated envelope version.
The [combined schema](provenance.schema.json) accepts all five versions.

## Purpose

Provenance says what produced one artifact without conflating independent
compatibility axes. It is not a replay bundle: hashes identify inputs, while
reproduction still requires their bytes. Producers are `cligen run` and the
library output API; consumers are operators, quality tooling, Parquet readers,
and future openWEPP/WEPPpy adapters.

## Revision 2 for mapped input

The [v2 envelope](provenance-v2.schema.json) retains producer, authority,
station and actual span fields. It binds the [normalized mapping](observed-parquet-v1.schema.json)
including the exact input digest, ordered role triples, location choice,
generated variables and scalar origin under `effective_runspec.observed`.
Canonical unit strings follow the [role table](SPEC-OBSERVED-PARQUET.md#column-bindings),
with `date` and `boolean` for the date and mask. The effective object
uses the v1 field order with the new profile and selection and omits
`storm`. Hash the compact declaration-order UTF-8 JSON without a newline.
Field order follows the Rust types in `runspec/climate.rs` and the
schema properties. Alternate YAML key orders normalize identically.

`diagnostics` records donor identity and geometry, mask and derived
saturation counts, positive typed and printed precipitation counts and
the SHA-256 of the compact effective header. The artifact uses numeric
origin `observed_f64_generated_f32`. Text retains schema 1 and a digest.
Embedded Parquet uses schema 2 and a null content digest.

## Canonical envelope for revision 1

Revision 1 is a declaration-ordered JSON object with:

- `provenance_schema_version`: integer `1`;
- `producer`: cligen-rs name, package version, repository, and nullable
  implementation revision (null unless deliberately supplied at build time);
- `origin`: `generated`;
- `source_authority`: CLIGEN version `5.32.3` and the pinned reference-tree
  SHA-256 `24966eaed920c2b9fd0b8a9ab1242b32053a730f0691a6a18dc4f44a3096bd5b`;
- `station`: selected input schema ID/version, exact selected bytes SHA-256,
  station model ID, syntax-independent parameter-set SHA-256, explicit fit
  and collection status, and legacy-source lineage;
- `generation`: profile, nullable QC policy, mode, interpolation, and the
  profile-specific RNG scheme plus burn-per-stream (burn is not called a seed);
- `effective_runspec`: canonical resolved defaults and lexical paths;
- `effective_runspec_sha256`: SHA-256 of compact canonical JSON for that
  effective runspec and the `run_id` duplicated in Parquet columns;
- `observed_input`: null or its schema ID/version and exact bytes SHA-256;
- `actual`: emitted day count, first/last date, and coverage;
- `artifact`: output schema ID/version, media type, calendar,
  precipitation representation, numeric origin, and an exact text-content
  SHA-256 (`null` only for self-embedded Parquet provenance).

All SHA-256 values are 64 lowercase hexadecimal characters. Struct field order
is canonical; pretty JSON plus one LF is the companion rendering. There are no
maps, timestamps, UUIDs, host names, environment values, or absolute resolved
paths.

## Independent identities

| Axis | Revision-1 values |
|---|---|
| Station input schema | `cligen_par` / `5.32.3`, or `org.openwepp.cligen.station` / `1` |
| Station model | `fixed_monthly_5_32_3` |
| Generation profile | `faithful_5_32_3` or `fast_batch_v0` |
| Text output schema | `org.openwepp.cligen.cli.text` / `1` |
| Parquet output schema | `org.openwepp.cligen.cli.parquet` / `1` |
| Provenance schema | `1` |

A change to one cell does not imply a change to another. The Parquet library
version belongs to producer/writer identity, not the climate output schema.
Faithful generation uses `cligen_randn_5_32_3`; the retired experimental
profile truthfully names `splitmix64_monthly_v0`.

## Station and fit identity

`station.input_sha256` hashes the exact selected `.par` or station JSON bytes,
so modern and legacy intake are truthfully distinct. `parameter_set_sha256`
hashes exactly the compact canonical JSON serialization of the modern station
document's declaration-ordered `parameters` object (`StationParameters`),
excluding schema/model/units/lineage; it is identical when legacy and modern
syntaxes represent the same model. `legacy_source_sha256` is the A4a lineage source.

Current artifacts do not report their fitter, target dataset, or fit revision.
Revision 1 therefore requires:

```json
"fit": { "status": "unreported", "id": null }
```

No path, station name, or source hash is relabeled as a scientific fit method.

Path-only runs also cannot prove that selected bytes came from a synced
SPEC-STATION-DB release. Revision 1 therefore requires
`collection: {status: unreported, name: null, version: null,
archive_sha256: null}` rather than inferring a collection from cache layout.
An explicit collection-aware selector is required before those three release
identities may be reported; this dispositions SPEC-STATION-DB's future
provenance obligation without fabricating lineage.

## Effective runspec and paths

The canonical effective runspec contains all materialized defaults,
mode-conditional values, lexical station/observed/output paths, exact input
hashes, and the final command echo. Lexical paths are retained verbatim, so an
operator-authored absolute lexical path remains visible. The producer never
adds a runtime-resolved filesystem path: inferred resolution is context, leaks
host/cache layout, and is already bound to bytes by hashes. This revision
supersedes SPEC-RUNSPEC revision 6's requirement to serialize resolved paths.

## Coverage

- `complete_run`: continuous output completed its requested span, or observed
  output reached its requested cap;
- `observed_source_end`: observed source EOF/sentinel ended the run first;
- `single_event`: legacy text only for single/design storm.

Continuous/observed artifacts use `proleptic_gregorian`. Legacy storm text
uses `source_storm_calendar`; A1 rejects a Parquet destination for storm modes.
For deprecated storms, the requested source-calendar date and the emitted row
date remain separate truths (for example, a source-calendar February 29 can
advance through the faithful date conversion before emission).

Counts and dates are cross-validated semantically: complete output exactly
matches the requested span; observed source-end output is a nonempty prefix;
single-event output has one date; and continuous/observed day counts equal the
inclusive Gregorian span. Generated years must fit the frozen text `i5`
surface (1–99,999; storm source years −9,999–99,999). Effective storm numeric
values and typed climate values must be exact finite f32 widenings.

## Canonicalization and machine validation

Compact declaration-ordered serde JSON is the revision-1 hash payload. Public
literal vectors pin both the effective-runspec digest and the fixed-monthly
parameter-set digest; serializer or field-order drift is therefore a contract
failure, not an implicit identity migration.

Language-neutral canonical bytes are UTF-8 with no BOM or insignificant
whitespace; object members occur in the declaration order published by the
schema/model structs; arrays retain source order; `null`/booleans/integers use
their lowercase/minimal JSON tokens; strings escape quote/backslash, use the
standard short escapes for `\b`, `\t`, `\n`, `\f`, `\r`, and `\u00xx` for
other C0 controls (non-ASCII scalar values remain UTF-8); finite floats use the
shortest round-tripping binary64 spelling while retaining the `.0` form for an
integral typed float and `-0.0` for negative zero. Exponents use lowercase `e`,
an explicit sign only when required by the pinned formatter, and no leading
zeroes (`e-7`, not `e-07`). The
revision-1 implementation pins `serde_json = 1.0.150`/`zmij` behavior. Acceptance
vectors pin a continuous payload/hash, a storm payload containing the exact
`0.4f32` widening `0.4000000059604645`, and the New Meadows parameter-set
hash. Independent implementations must reproduce those bytes and digests.
Pretty companions and compact metadata use identical scalar token lexemes.
An independent verifier may therefore extract the raw `effective_runspec`
subtree and remove only insignificant JSON whitespace with a token-aware
scanner; it must not parse and reformat numbers or strings before hashing.

The JSON Schema is the portable structural/closed-vocabulary validator.
Revision 1 is permanently published as `provenance-v1.schema.json`; the
unversioned filename accepts all supported envelopes. Quality envelope v2
references the versioned provenance resource, never the mutable alias.
Cross-field equality and calendar arithmetic that Draft 2020-12 cannot express
(input-hash equality, burn/profile agreement, inclusive day counts, requested
span, and effective-runspec SHA recomputation) remain normative and are
implemented by `ArtifactProvenanceV1::validate`. Independent readers must
perform those semantic checks in addition to JSON Schema validation.

## Emission and failure

Every `.cli` gets `<file.cli>.provenance.json` even when quality is disabled.
Its `artifact.content_sha256` binds the companion to exact adjacent text bytes;
`verify_cli_bytes` implements the check.
Every `.cli.parquet` embeds canonical JSON under `cligen.provenance` and
duplicates discovery identifiers in scalar footer keys/columns. Unknown
versions, non-finite values, malformed hashes, missing identities, or an
unsupported mode/output pairing fail closed.

Successful bundle publication is serialized by a same-directory lock. The
implemented order is text, mandatory provenance, optional Parquet, then
optional quality. Each companion and Parquet file is staged and atomically
renamed; the multi-file bundle is not a filesystem transaction, so a later
I/O failure may leave the successfully published prefix and returns an error.
