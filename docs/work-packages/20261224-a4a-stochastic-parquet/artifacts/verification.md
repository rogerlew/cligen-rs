# A4a-STOCH controls and implementation gates

## Ran during preparation

The [control receipt](baseline.json) records seven synthetic continuous
runs with the v1 writer. Reference checkout `cd36593`, Rust 1.92.0, Linux
x86-64, PyArrow 16.1.0. Used the existing local Cargo release executable
from `8cb8bf4`, with the same crate sources as `cd36593`. Its SHA-256 was
`693bd2189cf4f6309f004727f1c8f8f0545656b3f0b46a58b5ff19205af44482`.
These are Rust controls. No new Fortran capture or observed data was used.

| Station, years 1–31, original streams, burn omitted | Wet days | vp > E(Tmin) | Fraction | vp > E(Tmax) |
|---|---:|---:|---:|---:|
| New Meadows | 2,411 | 9,784 | 86.4% | 0 |
| Mt Wilson | 1,379 | 2,451 | 21.6% | 0 |
| Fish Springs | 1,612 | 2,150 | 19.0% | 0 |
| Jeogla | 2,473 | 4,301 | 38.0% | 0 |

Each series has 11,322 days. Wet means typed precipitation above zero.
The RH calculation would limit RHmax to 100% on the indicated days.
High saturation at New Meadows is an important baseline limitation.
No observed RH comparison was made. Retain the generated scalar dew
point, disclose the saturation counts and evaluate this assumption in
the later joint-weather work.

Three more New Meadows controls exercise K10 burn 17 across years 1–4
(1,461 days), K10 zero burn at year 100 (365), and original streams at
year 400 (366). The arrays in the receipt give family, start index, year
count, burn (null for omitted) and expected day count. The daily digest
covers the bytes after line 15, including the trailer. Weather hashes
cover the ten weather fields in schema order as little-endian binary64.
The process digest covers sorted Python JSON of the process object.

## Reproduce from the repository root

Use a Python environment with PyArrow. The two [standard](continuous.yaml)
and [K10](k10.yaml) templates are runspecs. The checker stages
each station under `station.par` in a temporary directory, substitutes
the matching existing profile for the controls and checks daily dates.
Use the pre-implementation tree for the control executable. The following
commands reproduce the two builds from a checkout containing the package.
Run Rust suites sequentially because they share golden output directories.

```sh
export RUSTUP_TOOLCHAIN=1.92.0
d=docs/work-packages/20261224-a4a-stochastic-parquet/artifacts
mkdir -p target
control=$(mktemp -d)
git worktree add --detach "$control" 74a222a
cargo build --locked --release --manifest-path "$control/Cargo.toml" --bin cligen --target-dir "$control/target"
cp "$control/target/release/cligen" target/a4a-control
git worktree remove "$control"
python3 "$d/check.py" target/a4a-control > target/a4a-replay.json
cmp "$d/baseline.json" target/a4a-replay.json
```

Run again after implementation with the candidate argument. The script
compares every typed and printed day, metric groups, process, water and
energy variables, RH values, identity and counts. Its independent
binary64 oracle allows 1e-10 percentage points for RH only. Rust must
use pinned libm and exact expected bits for its own regression vectors.

```sh
cargo build --locked --release --bin cligen
python3 "$d/check.py" target/a4a-control --candidate target/release/cligen >target/a4a-candidate.json 2>target/a4a-details.jsonl
cmp "$d/baseline.json" target/a4a-candidate.json
cmp "$d/candidate.jsonl" target/a4a-details.jsonl
python3 -B "$d/check_groups.py" target/a4a-control target/release/cligen
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release --test runspec_cli
cargo llvm-cov --workspace --lcov --output-path target/lcov.info
cargo crap --workspace --lcov target/lcov.info --exclude 'tests/**' --fail-above
```

## Required tests for implementation

| Boundary | Positive control | Reject or detect |
|---|---|---|
| Selection | Both station syntaxes, both profiles, custom echo, QC off, quality off, interpolation, burn 99,999 | Burn 100,000, missing Parquet, observed or storm input, alias and staging collisions |
| Humidity | (Tmin, Tmax, TD) in °C of (0, 10, 0), (0, 10, 5), (0, 10, 11), (5, 5, 5), (−20, −5, −25) | Reversed temperatures, nonfinite values, invalid pressure domain, missing or swapped endpoints, inactive VPD populated |
| Precipitation | Wet and dry rows, printed and typed wet counts, exact duration, timing and intensity, zero extra draws | Any changed storm, RNG counter, date, temperature, wind, solar, TD or QC metric |
| File identity | Rust and PyArrow inspect a copied Parquet file alone, including donor header and all-false observation flag | Forged observation, mapped provenance, wrong RNG, digest, header, method, saturation count, schema or incomplete span |
| Publication | New paths and permitted overwrite, all products staged and read back | Inject stage and install errors, verify previous bytes restored and no partial new set |
| Compatibility | Existing continuous v1, PRN, A3 mapped v2, K10 and post-hoc quality goldens | Existing profile selecting the new writer, missing capability or silent downgrade |

The checker supplements the Rust tests. It does not exercise the reader's
rejection paths or simulate a downstream Forest run.

## Preparation checks

Two independent control runs produced byte-identical receipts. The
current binary rejected each proposed YAML with an unknown profile
during validation. Formatting, Clippy with warnings denied and the
standard Rust suite passed (249 passed, 10 ignored). No production
functions changed during preparation.

## Execution

**Ran on Linux x86-64** with Rust 1.92.0, Python 3.11, PyArrow 16.1.0,
cargo-llvm-cov 0.8.7 and cargo-crap 0.2.2. Topic
`feat/stochastic-parquet-v2` started at `74a222a`. Rebased onto `a7a8e04`
for the concurrent PRISM-first plan update. The change to main touched
only documentation. Controls were built before implementation.
[Contract and test freeze](https://github.com/rogerlew/cligen-rs/commit/cd4d6d0)
preceded the [implementation](https://github.com/rogerlew/cligen-rs/commit/af31863).

| SHA-256 subject | Digest |
|---|---|
| Rebuilt v1 control | `693bd2189cf4f6309f004727f1c8f8f0545656b3f0b46a58b5ff19205af44482` |
| Release-mode local candidate | `47a5716f65a1ae140a8441a69f2d1f4720017f4f83ef509a69eaa08df953305a` |
| Frozen receipt, replay and candidate comparison | `0f51e49bb7d650fdfa0b032200ae18034dc134c22c44a3f414565602e866956c` |
| [Candidate details](candidate.jsonl) | `5cbda82dd11c13dd6c7dbd7a8a7e086c38dc24de63b02ececabc33048602eed2` |

The seven cases matched on 47,480 dates, all ten weather fields at
binary64 bit precision, all printed bytes outside the profile marker,
the trailer, every process counter and all four statistical groups.
Typed and printed wet counts agreed at 8,321. Strict saturation occurred
20,561 times at Tmin and zero at Tmax. All endpoint differences were
within 1e-10 percentage points. The candidate details give text, Parquet,
run and header hashes by case and preserve all 17 existing generator
QC messages. Counts in receipt order were 6, 1, 0, 0, 4, 6 and 0.
Both executables produced identical stdout and stderr in each case.

The Rust reader checked staged Parquet for every run. The Rust integration
test removed companions and the station before reopening a copy for each
profile. PyArrow independently inspected isolated copies, field types,
units, nullability, geometry, counts, digests and generated flags. Both
templates also passed standalone JSON Schema validation of the header,
text and embedded provenance, quality and probe with a local schema
registry. The [Rust tests](../../../../crates/cligen/tests/stochastic_parquet.rs)
cover selection, forged metadata, schema agreement and publication.
Private tests cover missing and mixed pairs, row mutations, incomplete
spans, exact libm bit vectors, a failed stage write and rollback after
a late install failure. Quality-off still validates the staged file.

**Supplemental boundary run.** The [row-group check](check_groups.py)
uses New Meadows years 1–200, original streams, QC and quality off.
It matched v1 weather and printed text outside the marker across
65,536 + 7,512 rows. Of 73,048 days, 62,946 exceeded saturation at
Tmin and one at Tmax. On index 63,941 (year 176, January 24) TD was
−8.88521 °C and Tmax −8.90168 °C. Both RH values reached 100% with
unchanged TD. This separate check exercises the upper cap and a row
group boundary outside the frozen receipt.

**Discrepancies and review.** The prepared checker compared tuples
with lists loaded from JSON after all per-day comparisons succeeded.
Using lists for cases preserves every frozen byte. The first Rust
comparison also removed the candidate marker without restoring the
existing K10 marker. The corrected test and Python oracle require
exact control text after substituting only that marker. An overlapping
local coverage run cleared `target/modern-station-parity` during the
first full test run. Repeating without overlapping that suite passed.
Static review checked the original burn at `cligen.f:723–737` and
the coupled TD path at `1206–1510`. No new Fortran capture was used.
The prepared snapshot now binds the full profile even where profiles
share an RNG backend. No default selection or downstream change.

**Repository gates.** Formatting and all-target Clippy with warnings
denied passed. The full suite passed 256 tests with 10 ignored. Both
release runspec tests passed, including the legacy and K10 goldens.
Workspace LLVM coverage completed with the same test results. CRAP
analyzed 958 functions with none above 30 and no new exceptions.
GitHub review threads and the current `cligen-required` result remain
integration gates on the pull request.
