# Observed daily solar projection

Status: EXECUTED-COMPLETE · 2026-12-31 · Mixed evidence

## Objective and scope

Repair publication of four-digit solar radiation in observed climate v2 and v3.
Keep the typed solar value, other text columns, all weather generation, the
faithful writer and stochastic profiles unchanged. The branch
`fix/observed-solar-width` extends the H4 handoff b63800b on current
origin/main bc719ff in the same hourly worktree.

## Authority and plan

Fortran format 2000 (`reference/cligen532/cligen.f` lines 3055–56) specifies
F4.0 for solar. Retain it for legacy output. Amend the
[observed text contract](../../specifications/SPEC-OBSERVED-PARQUET.md#text-and-quality)
first, add boundary fixtures, reproduce the failure, then verify both profiles
and the unchanged legacy paths. Run all AGENTS.md gates and independent review.

## Calendar preflight

Reuse the H1 2019–20 fixture with 731 local days, 730 observed, and 17,544 hours
at UTC−08 including masked 29 February 2020. Preserve the mask and both ends.
For Blackwood R13 use four Daymet pairs over 1980–2025. Each has 16,802
Gregorian dates, 16,790 observed days and 403,248 hours, with day 366 flagged
absent in each leap year. No calendar transforms or monthly or annual scores.
Check exact daily input hashes against R13 before replay.

## Static finding and implementation

Observed publication reads the rendered text to build the companion records
even with quality output disabled. At 999.5 langleys/day the rounded value
needs four digits and F4.0 also requests a decimal point. The formatter wrote
`****`, which the parser correctly rejected. For example, Blackwood hill 549
on 7 June 1980 now prints `1067` for 1,066.729 langleys/day at byte offsets
49–52. Wind still starts after the separator at offset 53.

Only observed rendering selects the integer spelling for rounded values
1000 through 9999. The text uses the same f32 projection and nearest-even
rounding. Parquet retains source f64 precision. The faithful and stochastic
writers still use the original format. No value is capped, and genuine
overflow still stops publication.

## Ran · regression and qualification

With the new test alone at b63800b the first failing row produced
`InvalidNumericField { line_number: 17, field_index: 9, value: "****" }`.
Both observed profiles now pass the 999.49, 999.5, 999.51, 1066.5,
1066.729 and 9999.49 probes and reject 9999.5 before publication.

```sh
cargo test --locked --test observed_hourly observed_solar
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
cargo build --locked --release --bin cligen
```

Both suites passed 267 tests with 11 ignored. All 988 functions passed
the CRAP threshold of 30. The release executable had SHA-256
`2a8f84865313d1835a07e184757061d7f2764efc4c66c16558ebbb0ba5b9efd0`.

## Ran · Blackwood producer replay

Use the private R13 weather archive and the Forest R13 release manifest
at wepp-forest-rs 56b50507. The script requires NumPy and PyArrow.
Run from the CLIGEN root with the Forest analysis environment.

```sh
export X=/workdir/scratch/r13.QzeE0dVK
export J=/workdir/wepp-forest-rs/docs/work-packages/20261229_rock_outcrop/r13
export Z=$(mktemp -d)
cp target/release/cligen "$Z/cligen"
k=docs/work-packages/20261231-observed-solar/artifacts
/workdir/wepp-forest-rs/.venv/bin/python -B "$k/replay.py"
cmp "$k/climate.csv" "$Z/climate.csv"
```

[Replay](artifacts/replay.py) and [file hashes](artifacts/climate.csv)
cover four hills, both profiles and three sources. Each gridMET record
spans 16,802 days from 1980 and each PRISM record spans 16,436 days from
1981, both through 2025. Both have complete daily coverage. The Daymet
mask is described above. All 400,320 rows preserved typed weather and
all 24 Parquet files matched R13 byte for byte. Recomputing observed
Daymet energy from raw shortwave times daylight divided by 41,840
reproduced the input exactly. This confirms the conversion and leaves
the physical quality of the measurements an independent question.

The 18 unaffected text files and sidecars matched exactly. Against the
six temporary widened-field controls, all 70-byte daily records retained
identical neighboring fields and numerically equal solar tokens. Only
the text digest changed in the sidecars. Hills 549, 581 and 591 required
66, 69 and 17 four-digit entries respectively in each profile. Hill 381
required none. A second replay reproduced the manifest.

## Independent review · 31 December 2026

Reviewer `solar_review` checked b63800b plus the Rust and test diff
(SHA-256 `82e12a30b1594ba45b6da6457ba763d804367e65b98695f2a71a0cd6d02cff4e`).
The reviewer independently checked every projected solar value, neighboring
fields, typed file hashes, both sidecars, process metrics, RNG counters and
the gates. No findings remained. The change is ready for branch integration.
Deployment and consumer pins are separate.
