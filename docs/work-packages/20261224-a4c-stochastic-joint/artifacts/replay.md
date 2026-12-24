# Reproduce A4c on the campaign worktree

Linux x86_64, Rust 1.92.0 locked dependencies, CPython 3.12.3,
PyArrow 16.1.0, NumPy 1.26.0 and pandas 2.2.2. Use the A4b
[private snapshot and kernel setup](../../20261224-a4b-stochastic-calibration/artifacts/replay.md).
The study requires the 6357c9f Git object with its frozen A4a and A4b
receipts. Preserve this history when integrating the campaign.
Do not fetch new weather for this replay. PRISM Group, Oregon State
University, [PRISM](https://prism.oregonstate.edu/), accessed
2026-12-24. Retain the [source terms](https://prism.oregonstate.edu/terms/).
Daily outputs and individual selections stay private.

Run in the repository root. Use a fresh name for each replay. The
script refuses to reuse an output directory. Leave the two sealed
copies intact. If a run fails, retain its directory, inspect the first
difference, correct the cause and retry with another name.

```bash
set -euo pipefail
umask 077
d=docs/work-packages/20261224-a4c-stochastic-joint/artifacts
b=docs/work-packages/20261224-a4b-stochastic-calibration/artifacts
py=/workdir/wepppy/.venv/bin/python
export PYTHONDONTWRITEBYTECODE=1
bash "$b/setup.sh" /workdir/wepppy
mkdir -p target/a4c
cargo build --locked --release --bin cligen
cp target/release/cligen target/a4c/cligen
bash "$d/replay.sh" reproduce1 "$py"
bash "$d/replay.sh" reproduce2 "$py"
diff -qr target/a4c/reproduce1 target/a4c/reproduce2
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The [preflight](preflight.py) verifies exact day, mask, donor and
solar identities. [Control generation](control.py) verifies the A4a
Parquet, text, process and warning receipts. A4a and the campaign
checkout produced the same executable SHA-256 in [controls.json](controls.json).
The [sampler](joint.py) sees only the parent records, sealed fit
and solar vectors. It exercises the [fixture cases](fixtures.json)
before generation. Freeze the [seal](seal.json) before scoring.
The [independent readback](audit.py) checks every donor selection,
protected column, physical output hash and end state. [Evaluation](evaluate.py)
owns the later weather. The [cross-check](verify.py) verifies published
means, wet counts, pressure diagnostics, lags, monthly mean errors and
donor precision, with an independent pandas calculation and exponential
pressure check. No threshold or distance was changed after scoring.

## Execution record

- 7b84ec5 froze the specification and admission checks. f3ec589
  froze the synthetic controls. A4a's seven-case baseline and candidate
  receipts matched the existing control replay.
- bb08790 implemented joint selection. ca5d937 sealed the two clean
  builds before scoring. 686e088 defined the comparison and recorded
  the full readback audit. 7af6a2c recorded the paired diagnostics.
- The first independent checker assumed strict temperature order
  implied strict floating-point pressure order. Equality after pressure
  rounding disproved that assumption. It now checks the A3 pressures,
  reports source-temperature sensitivity separately and verifies
  the independent formula to 1e-14 relative tolerance. No candidate
  or score changed.
- The campaign worktree release build and a fresh replay reproduced
  all records, including 108 monthly summaries and the sensitivity
  report. Formatting, Clippy and tests passed, with 256 passing and
  10 ignored. No production functions changed. CI for this local
  revision is deferred until the operator's campaign PR.

The durable local archive is `~/.local/share/cligen-rs/A4c-X1/`.
Its SHA256SUMS file digest is
`0d707972e2756f9a2070071e4b4c8daaf84dfb91c16d9ae73ec1dd66d644d225`.
Run `sha256sum -c --quiet SHA256SUMS` there. The primary candidate is
`first/original31/joint.study.parquet` beside its immutable A4a parent,
with consolidated diagnostics in `first/quality.json`. This is a
research schema, private to the campaign.
