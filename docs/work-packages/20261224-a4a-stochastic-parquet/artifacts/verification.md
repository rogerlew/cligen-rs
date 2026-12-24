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
and [K10](k10.yaml) templates are proposed runspecs. The checker stages
each station under `station.par` in a temporary directory, substitutes
the matching existing profile for the controls and checks daily dates.
Save a control binary before building the implementation.

```sh
export RUSTUP_TOOLCHAIN=1.92.0
d=docs/work-packages/20261224-a4a-stochastic-parquet/artifacts
cargo build --locked --release --bin cligen
cp target/release/cligen target/a4a-control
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
python3 "$d/check.py" target/a4a-control --candidate target/release/cligen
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
functions changed. Candidate and coverage gates remain for execution.
