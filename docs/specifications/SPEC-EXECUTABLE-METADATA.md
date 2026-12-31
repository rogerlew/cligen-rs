# Executable metadata

## Hourly air for [observed_hourly_parquet_v1](SPEC-OBSERVED-HOURLY-PARQUET.md)

[Development probe 4](capabilities-v4.schema.json) adds the hourly profile,
method, separate two-file count, climate 3, provenance 6 and quality 7.
The original observed_parquet_files_per_series remains one for A3.
Released metadata stays unchanged.

## Development probe v3

The [v3 fixture](../../crates/cligen/schemas/capabilities-v3.json) and
[probe schema](capabilities-v3.schema.json) add the two [continuous
v2 profiles](SPEC-STOCHASTIC-PARQUET.md), provenance 5 and quality 6.
Require this full probe for generated humidity. Release metadata below
remains pinned to the published feature set.

## Executable metadata v2

The release operator publishes one generator per target. Consumers first
verify the distribution checksum against an independently trusted inventory.
The adjacent file is named by appending `.json` to the complete executable
name, including `.exe` on Windows. It identifies a build, separate from
[run provenance](SPEC-PROVENANCE.md).

## Capability query

`cligen capabilities --json` requires the flag, takes no files and writes
one deterministic UTF-8 JSON object plus a newline on stdout, exiting zero.
It uses no clock, network, cache, random draws or station data. Invalid
arguments or a write failure return nonzero. The [v2 fixture](../../crates/cligen/schemas/capabilities-v2.json)
defines exact keys, types, values and array order for this release.
The schema pins the object. New incompatible semantics need a version bump.

The [runspec](SPEC-RUNSPEC.md) governs combinations. Use YAML version 1,
station par or document, and the named interpolation. The legacy command
line and stdin protocols are unsupported. The original faithful and mapped profiles burn K1 through K9.
Use the [WEPPpy K10 matrix](SPEC-GENERATION-PROFILES.md#wepppy-k10-revision-6-cligen-rs-601) for explicit K1 through K10 burns.
Require capabilities version 2, `k10_burn_supported: true` and the exact
requested profile. The [6.0.0 sidecar](executable-metadata-v1.schema.json)
and [probe](../../crates/cligen/schemas/capabilities-v1.json) remain v1. Experimental fast_batch_v0 uses splitmix64_monthly_v0 and rejects
qc_filter. Never auto-select it.

| Mode | Output in addition to mandatory text v1 |
| --- | --- |
| Continuous or observed PRN with wepppy_k10_v1 | Provenance 3, optional climate 1 and quality 4/3 by default. |
| Observed with observed_parquet_wepppy_k10_v1 | Provenance 4, mandatory climate 2 and quality 5/3 by default. |
| Continuous or observed PRN | Provenance 1, optional climate Parquet 1 and quality 2/3 by default. PRN retains cap and stop rules. |
| Single or design storm | Provenance 1, quality 2/3 by default. No simulation block or Parquet. |
| Observed with observed_parquet_v1 | Exactly one [mapped file](SPEC-OBSERVED-PARQUET.md), full years and explicit calendar. Provenance 2, mandatory climate Parquet 2 and quality 3/3 by default. |

Only mapped input uses the calendar and humidity lists. RH, dew point and
vapor pressure map to H4 RH extrema. Linear VPD keeps VPD extrema. These
are producer claims. Check downstream support independently.

## Sidecar and release states

Validate the [JSON Schema](executable-metadata-v2.schema.json) and reject
duplicate keys. Compare the binary's exact basename, size and SHA-256,
target, build mode (native checkout or offline rebuild), Rust version, package version and source identity to qualification.
The clean source manifest covers the tracked files selected for the offline
bundle, sorted by relative POSIX path. Reject absolute paths, traversal,
duplicates and links. Hash its array as compact UTF-8 JSON, object keys
sorted, Unicode preserved. Separately hash Cargo.lock and the source archive
including vendored crates. The source tree ID identifies the whole commit.

On each native host compare the entire probe with the sidecar using exact
JSON types. Fail closed on disagreement. Never probe foreign binaries.
A candidate identifies the workflow run and archive. Rehearsal adds notes
without claiming a DOI. Only verified release metadata includes a verified
Zenodo version DOI and deposited archive hash. Preserve executable bytes
throughout. Hash finalized metadata in the external distribution inventory
to avoid circular checksums. No automatic fallback to the Fortran verifier.
