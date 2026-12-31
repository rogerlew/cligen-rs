# DC0-S · How much rainfall detail does distributed Forest need?

**EXECUTED-COMPLETE** · Synthetic development experiment · 2026-12-31 UTC
· cligen-rs `efdf846f` · [Forest 45e406fc](https://github.com/wepp-in-the-woods/wepp-forest-rs/tree/45e406fc72e142d80d8072e95c5e7e92e6f748bb)

**Keep the clock and try fewer bits per wet hour first.** On these inputs
an eight-bit relative weight for each wet hour retained almost all the
modeled response of the hourly reference. Averaging neighboring hours
removed most runoff. How much precision is necessary depends on the
storms and the surface. This screen supports a candidate for the next
experiment, not a final file format.

## Two different losses

We ran the [frozen design](protocol.md) on
`feature/distributed-hillslope-hydrology`. The [Rust driver](pilot.rs)
invokes the unmodified release CLI. Forest ran with hourly water balance,
distributed upwind surface routing and D6 soil drainage. We checked both
mode markers on every run. The three hillslopes were the 248.9 m
Grand Lake low-severity fire example, a synthetic 30 m plane at 15%
grade using the same management and soil, and the three-element
McMinnville road. Use terminal-element runoff in mm, the largest
[hourly flow](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/45e406fc72e142d80d8072e95c5e7e92e6f748bb/src/continuous/hourly.rs#L892)
in mm/h including return flow, and sediment leaving in kg/m. We did
not use the separate five-minute peak estimator.

**Aggregation.** Starting from synthetic five-minute rainfall, spreading
each hour's total uniformly reduced modeled runoff by 63.6% on the fire
deck, 65.2% on the short plane and 94.8% on the road. These are signed
differences of totals. The constructed storms deliberately stress the
infiltration threshold. Those percentages cannot be applied to real
GHCN or SNOTEL histories. Lossless storage of an hourly total cannot
recover the within-hour burst.

**Compression.** Starting from the exact hourly sequence, hold daily
depth fixed and change only its allocation in time. The table reports
100 times the sum of absolute block differences divided by the sum
of reference values. The three numbers within each cell are **runoff /
hourly peak / sediment** in percent. Zero-response blocks remain in the
numerator. Values below 0.005% round to zero here.

| Representation | Fire | Short plane | Road |
|---|---:|---:|---:|
| Exact sparse hourly | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| 8-bit weights | 0.20 / 0.17 / 0.15 | 0.20 / 0.19 / 0.15 | 0 / 0 / 0 |
| 4-bit weights | 4.24 / 3.53 / 2.06 | 3.62 / 3.22 / 2.55 | 0 / 0 / <0.005 |
| Uniform over wet hours | 28.91 / 26.46 / 21.33 | 26.66 / 25.43 / 21.79 | 0 / 0 / <0.005 |
| Uniform within 2 h | 89.38 / 88.27 / 98.97 | 92.85 / 92.87 / 96.21 | 83.67 / 84.40 / 95.43 |
| Uniform within 3, 6 or 24 h | 100 / 100 / 100 | 100 / 100 / 100 | 100 / 100 / 100 |

Both quantizers cleared the provisional 5/10/10% screen. Only 31, 25
and 6 of the 288 blocks on each respective deck produced hourly-reference
runoff. All came from 40 or 65 mm storms. The high-depth panel therefore
adds little independent information. Four-bit rounding lost four
positive responses from 0.0078 to 0.1002 mm. Eight-bit rounding lost
none and created none. Its largest absolute block runoff difference
was 0.05945 mm, on the short plane during a late-peaking 65 mm storm
starting at 00:05. See [metrics](artifacts/metrics.csv) and
[worst pairs](artifacts/worst.csv) for bias, counts and subgroup detail.

## Is 20× plausible?

A year contains 8,760 unsigned 32-bit micrometre amounts, or 35,040
bytes. The equivalent 20× budget is 1,752 bytes. Each alternative
stores a 56-byte annual header and monthly index, a three-byte daily
wet mask, then amounts or a four-byte daily depth and optional weights
on wet days. The mask identifies all hours with positive precipitation.
Quantized weights are relative to that day's maximum and rescaled
together to deliver the recorded depth. Two four-bit values share one
byte, with padding at day boundaries. The decoder uses no weather model.

| Rain payload | Mean bytes/year | Ratio to dense | Mean bytes/year after Zstd | Ratio to Zstd hourly |
|---|---:|---:|---:|---:|
| Dense hourly | 35,040 | 1.00× | 771 | 1.00× |
| Exact wet-hour values | 2,425 | 14.45× | 806 | 0.96× |
| Eight-bit weights | 1,673 | 20.95× | 661 | 1.17× |
| Four-bit weights | 1,528 | 22.93× | 563 | 1.37× |
| Uniform wet hours | 1,355 | 25.87× | 342 | 2.26× |

[Measured file sizes](artifacts/sizes.csv) use ratios of sums over
eight distinct annual sequences, counted once each. Every Q8 year fit
the dense 20× budget (1,654–1,682 bytes). But these are dry, repetitive
synthetic records with only 36 starts per year. Even the lossless
baseline compressed extremely well. The annual Q8 layout costs
`1,151 + 4 × wet days + wet hours` bytes before Zstd on a non-leap
year. Just 121 wet days with one wet hour each exceed the 20× budget.
Dropping to four bits saved only 145 bytes per year on average.

**A 20× reduction in complete climate files remains untested.** Neither
the numerator nor denominator here contains other weather, masks of
observation quality, station metadata or general file integrity fields.
Use real held-out files and identical delivered variables in the next
comparison. Count the full file and separate the gain over the existing
compressed distribution from the gain over dense fixed-width storage.

## Scope and replay

Each of eight years contains the same 36 depth and shape combinations
in different orders and at different times. Each ten-day window contains
one storm with its response and recession. The last includes five
additional days. Cases share antecedent state within a year. The
reference and codec runs restart together, then evolve separately.
Paired differences include propagated soil and management effects.
This is a deterministic stress test. A confidence interval treating
the 864 blocks as independent would be misleading. No snowfall,
inter-station synchronization, peak arrival time, routed watershed,
true gauge precision or independent site validation is claimed.

**Ran.** The experiment took 1.56 s elapsed for 240 simulations on ten
workers after compilation (8.39 s user, 0.99 s system). Rust 1.95.0,
DuckDB 2.0.1 and Zstandard 1.5.7 level 3. All daily input totals and
block precipitation checks passed. The exact sparse arm matched hourly
climate and simulation outputs byte for byte. A fresh run reproduced
the 8,640 block records, scores, worst pairs and byte counts.

From the cligen-rs root supply a clean checkout at the pinned Forest
revision and an unused output path. Keep the raw climate and CSV
responses in ignored scratch. The binary uses the branch's own fixtures.
No Forest source is embedded in cligen-rs.

```bash
d=docs/work-packages/20261231-daily-codec-synthetic
shasum -a 256 -c "$d/artifacts/protocol.sha256"
bash "$d/replay.sh" "$forest_checkout" "$d/raw/new-run"
for f in metrics.csv worst.csv sizes.csv; do
  cmp "$d/raw/new-run/field/$f" "$d/artifacts/$f"
done
(cd "$d/raw/new-run/field" && shasum -a 256 -c ../../../artifacts/blocks.sha256)
```

[Scoring SQL](score.sql) and [replay script](replay.sh) run locally.
Independent reviewer `dc_s_review` reconstructed all 8,640 responses
from raw CLI output and matched the 243 aggregate rows. No scientific
blockers. The review identified unchecked compression command failures
and inconsistent resolution of relative Cargo target paths. Resolve the
target once, require successful compression, verify decompression and
check positive byte counts. A third run with a relative target matched
all tables and the block data after both fixes.

Root formatting and Clippy with warnings denied passed. The repository
tests passed with 256 successes and 10 ignored. The standalone Rust
experiment passed rustfmt. No production code or station data changed.
The [next step](../../exec-plans/20261231-daily-codec.md#dc0--protocol-splits-and-clocks)
extends the synthetic screen before choosing a precision for observed replay.
