# Executable JSON and the wepppy boundary

**Static review. Proposed release interface, pending specification.**
The feature inventory passed independent review. Direct substitution in
wepppy is on hold. No executable was installed or invoked in that repository.

## Evidence and scope

Read `cligen-rs` at `3d0980e`, Forest at `46a71e61` and both wepppy's
deployment checkout `ef5fa09bcb5f9050331274dc59f9f7b14ed88259` and remote
default branch `cfa40f838e9cf70d723dc68b3e06d9c8e24dc1b6`. Paths below are
relative to wepppy unless qualified. Line numbers use the deployment
checkout. Reproduce with `git -C /workdir/wepppy show ef5fa09b:PATH` and
`git -C /workdir/wepppy diff ef5fa09b cfa40f83 -- PATH`. Newer station
lookup, elevation and caching changes shift the launcher by 11 lines.
Neither revision implements CLIGEN feature selection.

| Consumer evidence | What the release needs to communicate |
| --- | --- |
| `wepppy/climates/cligen/binary_provenance.py:14-16,63-175`, `tools/vendor_cligen_release.py:116-217` | Only the resolved basename `cligen532` requires `cligen-binary-provenance-v1`. Other names return `legacy_unverified` even beside JSON. The importer checks source files, ancestry, ELF interpreter and gfortran identity. Use a Rust-specific verifier in a later consumer package. Never rename Rust to bypass selection. |
| `wepppy/climates/cligen/cligen.py:599-622,2114-2138,2201-2289,2656-2699,2856-2900` | Default 5.3.2 uses `cligen532`. Continuous runs use a prepared or modified station, `-i`, optional `-rN` and option 5 on stdin, beginning at year index 1. Rust takes `cligen validate FILE` and `cligen run FILE` with YAML. Pass the exact prepared station bytes. No equivalent station ranking or localization implied. |
| Same file, `1748-1789,2291-2419,2447-2551`, `wepppy/climates/edde/cligen.py:87-110` | Observed PRN uses `-i`, `-O`, `-o`, `-t6`, `-I2` (Fourier) and optional burn. Preserve station adjustments, process status, timeouts, retry cleanup, identity logs and quality checks at the caller. GHCN has a direct invocation and EDDE records the pinned binary hash. Changing the default launcher alone misses them. |
| `wepppy/climates/cligen/single_storm.py:42-126,157-237` | Legacy option 4 uses stdin and converts peak percentage to a fraction. Expose Rust storm support separately. No active option 7 integration established. |
| `wepppy/climates/cligen/bin/cligen532.json:2-10,34-38`, `docs/work-packages/20261005_cligen_binary_provenance/package.md:14-19`, `docs/ui-docs/contracts/climate-cligen-seed-contract.md:53-92` | The installed release label is `5.323-k10.1`. Positive burns advance all active streams including time to peak. Rust `crates/cligen/src/cbk7.rs:145-175` advances K1 through K9 only. Preserve omitted vs explicit zero, explicit 0–99999 and modified PRISM/E-OBS/AGDC default 12345. No positive-burn parity claim. |
| `wepppy/nodb/core/climate_observed_build.py:104-112,156-162`, `climate_prism_build.py:74-94`, `climate_build_helpers.py:420-431,463-561,653-681,699-727` in the same directory | PRN and text outputs, separate wind inputs and post-generation substitutions cannot simply be forwarded. Rewriting text invalidates its recorded digest and can contradict quality and Parquet. Align one mapped series before generation or retain distinct derivative provenance. |
| `wepppy/nodb/core/climate_artifact_export_service.py:73-106`, Forest `src/continuous/driver.rs:145-148` and `third_party/openwepp/crates/openwepp-input-contract/src/parsers/climate.rs:338-343` | The text-derived `wepp_cli.parquet` peak-intensity report is separate from Rust `.cli.parquet`. Forest's inspected path consumes climate text. No downstream v2, hourly humidity or ET claim. |

## Proposed sidecar

Follow Forest `tools/release_sidecars.py:41-126` and `tools/release_bundle_check.py`.
Place `cligen.json` beside `cligen` or `cligen.exe.json` beside `cligen.exe`.
On a native trusted candidate host, run `cligen capabilities --json` and
store the complete parsed object under `features`. Today the command is
absent (`crates/cligen/src/bin/cligen.rs:18-55`). Specify deterministic
JSON on stdout with no input files, network, clock, random draws or writes.
Keep volatile build facts outside the probe. One generator per target.

Recommend a distinct `cligen-rs-binary-release-v1` schema retaining the
useful wepppy identity structure. Require a release label and full tag,
package version, `binary` with name, role, SHA-256 and byte length, `source`
with repository, clean commit, Git tree, relative source file list and
manifest hash, and `build` with UTC time, Rust toolchain, target, lockfile
hash and run ID. Preserve the existing source manifest convention of
`path`, `sha256`, `size_bytes` entries hashed as compact UTF-8 JSON with
sorted object keys and the original array order. Have the Rust producer
emit entries in deterministic path order. Distinguish the model reference 5.32.3
from the Rust package version. Reject dirty sources. `validation` identifies
candidate, rehearsal or verified release. Only final metadata links verified
source and Zenodo hashes, version DOI, qualification and release notes.
Finalize from checked candidate bytes without executing foreign binaries.
Hash the final JSON independently in the release inventory.

## Proposed features object

The example expresses the recommended integration surface. It is a design
fixture, never evidence of a released binary. Use exact JSON types. Feature
versions are integers even where an artifact identifier contains a string.
The versioned contract below limits allowed combinations.

```json
{
  "capabilities_version": 1,
  "run_file_format": "yaml",
  "run_file_version": 1,
  "commands": ["validate", "run", "quality", "stations", "prism", "capabilities"],
  "legacy_argv_supported": false,
  "legacy_stdin_supported": false,
  "station_inputs": ["par", "document"],
  "generation_modes": ["continuous", "observed", "single_storm", "design_storm"],
  "generation_profiles": ["faithful_5_32_3", "fast_batch_v0", "observed_parquet_v1"],
  "default_generation_profile": "faithful_5_32_3",
  "interpolation": ["none", "linear", "fourier", "monthly_mean_preserving"],
  "faithful_rng_scheme": "cligen_randn_5_32_3",
  "k10_burn_supported": false,
  "observed_prn_supported": true,
  "observed_parquet_version": 1,
  "observed_parquet_files_per_series": 1,
  "observed_calendars": ["gregorian_v1", "masked_gregorian_v1"],
  "humidity_input_methods": ["melodist_h4_v1", "daily_tdew_v1", "daily_vp_v1", "linear_vpd_v1"],
  "humidity_output_methods": ["melodist_h4_v1", "linear_vpd_v1"],
  "cli_text_version": 1,
  "cli_parquet_versions": [1, 2],
  "provenance_schema_versions": [1, 2],
  "quality_report_schema_versions": [2, 3],
  "metrics_version": 3
}
```

| Qualified combination | Input and output obligations |
| --- | --- |
| Continuous or observed PRN | Text v1 and provenance v1, optional climate Parquet v1. PRN uses the first year by default, 100-year default cap and its EOF/sentinel rules. Quality defaults on, schema 2 with metrics 3. |
| Single or design storm | Text and provenance v1. Reject simulation block and Parquet output. Quality defaults on, schema 2 with metrics 3. |
| Observed with `observed_parquet_v1` | One daily file plus explicit YAML column mapping (string bindings assert canonical units), source, station or target location, full Gregorian years and an explicit Boolean mask for the masked calendar. Require text v1, climate Parquet v2 and provenance v2. Quality defaults on, schema 3 with metrics 3. No PRN or implicit fallback. |

Calendar and humidity lists apply only to mapped input. RH extrema, daily
dew point and daily vapor pressure yield H4 RH extrema. VPD extrema yield
linear VPD. The faithful and mapped profiles use `cligen_randn_5_32_3`
and allow faithful or disabled QC. Experimental `fast_batch_v0` uses
`splitmix64_monthly_v0` and rejects `qc_filter`. Exclude it from automatic
selection. No product-specific ingestion, implicit joins, cache availability
or WEPPcloud service guarantees. See the [runspec](../../../specifications/SPEC-RUNSPEC.md),
[mapped contract](../../../specifications/SPEC-OBSERVED-PARQUET.md),
[output reports](../../../specifications/SPEC-QUALITY-REPORT.md) and
[producer examples](../../../observed-weather-flow.md).

## Acceptance and later consumer work

1. Register schemas before implementation. Prove every listed feature
   with native fixtures. Compare sidecar and probe including JSON types.
   Reject wrong targets, mixed builds, missing or altered files, stale
   hashes, incorrect versions, Boolean/integer substitutions and hidden
   profile combinations. Preserve existing CLI goldens.
2. Model a future verifier on `wepp_runner/forest_release.py:65-92` and
   `wepppy/nodb/core/forest.py:37-65,91-103` at `cfa40f83`. Pin both files
   independently before executing a bounded trusted probe. Admit the exact
   required feature set before removing prior outputs. Reject unverified
   binaries and incompatible requests. Avoid re-probing per climate day.
3. Require a separate wepppy package for strict import, launcher, caller
   guards and end-to-end replay. Test omitted, zero, positive, 99999 and
   implicit 12345 burns, including K10. A parity requirement would need
   a separately approved generation profile. Exercise modified station,
   Fourier PRN, leap and masked mapped cases, timeout and partial output
   cleanup, text parsing and immutable companion hashes. Preserve the
   existing production binary until that package qualifies its replacement.
