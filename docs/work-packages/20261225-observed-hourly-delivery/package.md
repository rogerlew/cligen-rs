# H4 · Standalone handoff

Status: `EXECUTED-COMPLETE` · Date: 2026-12-25 · Evidence mode: Ran

## Objective, scope and authority

Execute H4 of the [living plan](../../exec-plans/20261225-observed-hourly.md)
under the [hourly profile](../../specifications/SPEC-OBSERVED-HOURLY-PARQUET.md).
Deliver standalone v3, activate the opt-in profile and verify offline replay. Preserve CLIGEN storms and A3 daily behavior.
No field validation or downstream changes.

## Plan and calendar preflight

Use the [H1 freeze](../20261225-observed-hourly-contract/artifacts/README.md) before implementation.
Its verified UTC−480 minute conversion to local Gregorian [2019,2021)
retains 731 days and 17,544 hours including both endpoints of forcing
(first and last slots) and masked February 29. The daily flag admits
730 days, 17,520 slots, 23 complete months and one complete year.
Require all mapped values regardless of mask. Test the change against
those vectors and negative controls before disposition.

## Execution and gates

Codex in cligen-rs on feat/observed-hourly-parquet, local only. Run
all six campaign checks from the [plan](../../exec-plans/20261225-observed-hourly.md#concrete-steps)
including both production gates in [AGENTS.md](../../../AGENTS.md#gates-every-package).
Require independent review of this large extension before closure.

## Offline reproduction and consumer handoff

From the root with the pinned Rust toolchain and prepared Cargo cache,
use the [H1 Python dependencies](../20261225-observed-hourly-contract/artifacts/README.md)
for independent verification. No data services, other repositories or
station databases are required.

```sh
cargo build --locked --offline -p cligen --bin cligen
a=docs/work-packages/20261225-observed-hourly-contract/artifacts
b=docs/work-packages/20261225-observed-hourly-delivery/artifacts
job=$(mktemp -d)
cp "$a/inp.yaml" "$a/inputs/daily.prn.parquet" "$a/inputs/hourly.parquet" "$job/"
cp fixtures/mt-wilson-ca/ca046006.par "$job/station.par"
target/debug/cligen capabilities --json
target/debug/cligen validate "$job/inp.yaml"
target/debug/cligen run "$job/inp.yaml"
cmp "$job/site.cli.parquet" "$b/consumer/site.cli.parquet"
python "$b/decode.py" "$job/site.cli.parquet" > "$job/decoded.json"
python "$b/replay.py" target/debug/cligen "$job/export" > "$job/replay.txt"
diff "$b/replay.txt" "$job/replay.txt"
diff -r "$b/consumer" "$job/export"
```

Use a fresh job on retry. Keep inputs immutable and serialize writers
sharing a destination. Handled errors restore prior files. For interrupted
transactions follow [A3 recovery](../../specifications/SPEC-OBSERVED-PARQUET.md#publication-and-recovery).
Hashes pin the tested build and inputs. Do not require byte stability
across Arrow or compressor revisions.

Give a reader author the [portable synthetic climate](artifacts/consumer/site.cli.parquet),
[expected daily fields and all slots for eight boundary cases](artifacts/consumer/expected.json)
and [contract](../../specifications/SPEC-OBSERVED-HOURLY-PARQUET.md).
[decode.py](artifacts/decode.py) is a PyArrow example with assertions.
It returns every daily row, all hourly samples, the standalone header
and embedded provenance. Use the Rust reader for full
conformance checks. Use a single file, preserve the
mask and untrimmed alignment, and select hour h+1 from element h for
incoming water even when the event began on the previous day. Do not
infer an event clock. Use A3 H4 or linear VPD at that selected air.

[replay.py](artifacts/replay.py) compares every nonidentity daily column,
including generated wind, solar, storms, scalar TD and humidity, against a
matched A3 control. Text differs only in the command declaration.
The run ID, header and text hashes, envelope versions and hourly lineage
change. The 0.02 mm events remain typed wet days. Quality measures text
and includes masked forcing. It gives no assessment of hourly skill.
The separate CLI companions support project audits. Only the climate
Parquet is needed to consume the result. Neither format embeds the
original input files for regeneration.

## Evidence and independent review

Ran with rustc 1.92.0, arrow-rs/Parquet 59.1.0, the H1 Python environment
and the locked debug build. [Replay receipt](artifacts/replay.txt)
records sizes, hashes, counts and independent readback. Both weather
files were separately reserialized with different compression, then
the hourly binding alone changed to a second identical column. Each
mutation changed identity while all weather stayed equal. A separate
VPD case preserved scalar TD and air. The focused Rust checks were
`cargo test --lib --test observed_hourly`. Both QC settings matched
A3 through raw generated rows, process counters and all ten final RNG
states. V1 and both v2 readers rejected v3 and the v3 reader rejected
v2. Seven corruptions failed, including altered temperatures with a
recomputed digest. Checked overwrite, directory and hardlink collisions,
stage failure and rollback with the shared transaction.

Independent reviewers boundary and intake cleared staged tree db76f35
against H3 d37f880. Both reproduced the complete replay receipt and
portable export in separate scratch directories. Both checked Fahrenheit,
positive offsets, nanosecond UTC times and QC and quality opt-outs.
Boundary verified all slots at +345 minutes within 5e−12 °C. Intake
tested +330 minutes with custom echo and rejected naive and regional
timestamps. No blockers or unresolved findings.

Also run `python "$b/clock.py" target/debug/cligen` for [separate years](artifacts/clock.py)
at +345 minutes with target geometry. Both ms +00:00 and ns UTC passed
with 365 eligible days each year. Naive, America/Los_Angeles and 1 ns
offset failed on row one and preserved prior output.

Reviewer boundary independently reproduced the supplemental check
at blob 1ea5145 and cleared it. Normalization cancels positive affine
unit changes. The Fahrenheit case exercises intake and timing, while
the shared A3 conversion and H2 normalized Celsius vectors establish
the conversion path. Synthetic transport and objective agreement
do not establish empirical phase accuracy.

## Disposition

All six campaign gates passed. Rust tests 266 passed, 11 ignored,
with the century timing case separately exercised in H3. LCOV and
CRAP covered 985 functions with zero above 30. The complete offline
walkthrough matched the archived bytes and expected values. H4 closes
at operator review. H5, H6, consumer implementation, adoption and field
evaluation remain separate decisions. Local commits only.
