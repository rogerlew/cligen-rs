# A3 execution evidence · 23 December 2026

## Inputs and scope

Ran locally on main from `ab15fe1` through implementation `ad0a49b`. Fixture and machine-contract freeze
`404cd08` preceded generator changes. The [original preflight](preflight.txt)
and [implementation receipt](freeze.txt) reproduced exactly with the
pinned wepppy checkout at `ef5fa09bcb5f9050331274dc59f9f7b14ed88259`.
Only synthetic service responses and the committed Mt Wilson software
test donor were used. No scientific corpus, confirmation data, new
reference build or external weather request was involved. The
[review](implementation-review.md) records two independent checks and
the corrections.

Gregorian dates remain civil labels on January 1 inclusive through the
following January 1 exclusive. No fill or shifting occurs. Leap 2020
retained February 29 and December 31 on the 366-day complete axis.
The December padding case and the interior leap-day mask each supplied
366 forcing rows, 365 observations and one exclusion. Each admits 11
complete observational months and zero complete observational years.
Ordinary 2021 has 365 eligible days, 12 months and one year. A false mask
never excuses a missing measure. The raw leap fixture ends on December 30
and fails with row 365 and the date field. A second boundary fixture
duplicates February 29 across row groups. Both fail before generation.

## Reproduction

Use the repository root. The producer check needs the pinned checkout.
The committed frames and the independent verification need no producer
imports. The tools were rustc and Cargo 1.92.0, cargo-llvm-cov 0.8.7,
cargo-crap 0.2.2, arrow-rs/parquet 59.1.0, snap 1.1.2, Python 3.12.3,
NumPy 1.26.0, pandas 2.2.2, PyArrow 16.1.0 and PyYAML 6.0.2. The
`python` on PATH runs the separate offline schema check with jsonschema
4.19.2 and referencing. Cargo.lock SHA-256 was
`8c8eee367caf1a6c825e8cae69be6aae9a34beb0cdf2e8a8a880e52771a4ae08`.
The donor bytes hash to
`ca38c64beae76a87aab3a3b2c66c1ecc165a34c6a79b76b3d20b45180b255351`.

```sh
set -e
a=docs/work-packages/20261223-a3-observed-parquet/artifacts
py=/workdir/wepppy/.venv/bin/python
scratch=$(mktemp -d)
out="$scratch/inputs"
PYTHONPATH=/workdir/wepppy "$py" -B "$a/preflight.py" "$out" > "$scratch/preflight"
diff -u "$a/preflight.txt" "$scratch/preflight"
"$py" -B "$a/freeze.py" "$out" > "$scratch/freeze"
diff -u "$a/freeze.txt" "$scratch/freeze"
cargo build --bin cligen
cp fixtures/mt-wilson-ca/ca046006.par "$out/station.par"
for name in site gridmet daymet prism prism-vpd vp
do
  cp "$a/$name.yaml" "$out/"
  target/debug/cligen validate "$out/$name.yaml"
  target/debug/cligen run "$out/$name.yaml"
done
awk '/^[a-f0-9]{64} /{print $1"  "$2}' "$a/verification.txt" > "$scratch/files"
(cd "$out" && sha256sum -c "$scratch/files")
"$py" -B "$a/verify.py" > "$scratch/verified"
diff -u "$a/verification.txt" "$scratch/verified"
```

## Observations

The [verification receipt](verification.txt) lists 24 hashes. Two fresh
independent CLI/readback passes agreed byte for byte. The directly
regenerated producer frames also gave 24 matching hashes. Exact Parquet
bytes are a diagnostic under the pin. Logical fields and provenance
remain the portability contract.

- No first differing mapped value after conversion, and no differing
  matched storm field. The generic site and gridMET matched after
  relabeling and reordering. For PRISM the specified expression gives
  200.00000000000003 langleys/day. VPD is available only in the synthetic
  extension. Supplied Daymet TD of 0 °C survived the unused 500 Pa VP.
  Changing only inline wind changed file and run identity.
- First deliberate loss in the trace case occurred on 2020-01-01,
  precipitation 0.02 mm to 0.0 mm. Duration stayed positive. Typed and
  text wet counts were 1 and 0. The quality vector matched post-hoc
  measurement after removing run-only surfaces and aligning envelopes.
- Rust read the staged v2 files and also a moved file in an empty
  directory. PyArrow read each file alone. All 23 fields, masks, dates,
  flags, exact widened version, effective geometry and four monthly
  vectors agreed. The independent check computed normals from the donor
  using binary32 operation order. The long dry test covered 1900–2079,
  including 1900 and 2000 century boundaries.
- At 5 °C, H4 gave 523.8821715488 Pa and linear VPD gave 598.1369525813 Pa.
  Liquid and ice checks agreed to the published precision. With endpoint
  pressures of 500 Pa the dry 15 °C midpoint gave −225.9348111493 Pa.
  Only an invoked test phase hour rejected it. No Forest code ran.
  Changing the scalar alone preserved hourly reconstruction. Changing
  method, label or geometry preserved generated rows, process metrics
  and all ten final seed streams.
- Rejections include invalid input axes, ambiguous mappings, partial
  humidity and wind, invalid units and numbers, text overflow without
  quality, malformed metadata, path aliases and staging collisions.
  An injected late rename failure restored prior contents and removed
  newly installed members. See [recovery](../../../specifications/SPEC-OBSERVED-PARQUET.md#publication-and-recovery).

## Gates and disposition

Ran from the repository root on the implementation tree.

| Command | Result |
|---|---|
| `cargo fmt --check` | PASS |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `cargo test` | PASS, 238 passed, 10 ignored, zero failed |
| `cargo llvm-cov --workspace --lcov --output-path target/lcov.info` | PASS, 238 passed, 10 ignored, zero failed |
| `cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above` | PASS, 920 functions analyzed, zero above 30 |

The first complexity run found one function above threshold. The numeric
reader scored 31.0 at 52.6% coverage. Added exact-width tests including
signed and unsigned integers, binary32, binary64, impossible round trips
and a string rejection. Final score 13.0 at 100% coverage. No allowances.
The regular test gate retained all 12 faithful CLI goldens, observed
sentinel/EOF checks, v1, station identity and prior provenance vectors.
The ten pre-existing ignored tests remained ignored. No goldens changed.

Disposition **EXECUTED-COMPLETE** for cligen-rs interoperability only.
Production defaults and downstream code remain unchanged. Stop for
operator review. No adoption, calibration, imputation or ET claim.
