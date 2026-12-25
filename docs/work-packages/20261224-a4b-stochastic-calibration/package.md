# A4b-STOCH — Calibrate daily weather jointly with precipitation

**EXECUTED-COMPLETE · 2026-12-24 · Development only**

[Decision and A4c handoff](artifacts/results.md) ·
[Reproduction and gates](artifacts/replay.md) ·
[Companion freeze](artifacts/contract.md)

Six X1 fits passed reconstruction, repeated builds and temporal support
checks. Preserve three S0 holds for reversed source extrema. The operator
authorized a separate, explicit day and lag exclusion pass. No source
values were repaired. Restrict the handoff to documented support.

[Living plan](../../exec-plans/20261224-stochastic-parquet.md) ·
[Offline study contract](../../specifications/SPEC-STOCHASTIC-CALIBRATION.md) ·
[Source audit](artifacts/sources.md) · [Pilot design](artifacts/pilot.json)

## Objective

Can an offline station companion preserve how temperature range, solar
radiation, dew point and moisture extrema vary together with wet state,
rain amount and yesterday's weather? Give A4c a reproducible set of
joint daily residuals and a record of where the data support sampling.

[A4a](../20261224-a4a-stochastic-parquet/artifacts/verification.md)
preserved the generator. Its derived RHmax reached the saturation cap on
9,784 of 11,322 New Meadows days. Test the constant-vapor-pressure
assumption on the source weather before attributing the frequency to
CLIGEN. Keep the A4a controls unchanged.

## Scope and authority

Follow [ADR-0002](../../decisions/0002-quality-metrics-authority.md) and
the [existing data-role boundary](../../specifications/SPEC-A9-RESEARCH-FOUNDATION.md#data-roles-and-confirmation-barrier).
This study prepares and checks calibration data. No new generation
profile, storm or precipitation law, runtime station format, release,
WEPPpy change or Forest calibration. The separate WEPPpy package
`20261224_gridmet_dewpoint` owns the acquisition fix. Verify the
producer revision and unfloored derivation before admitting gridMET. A4c owns sampling and A4d owns the
30- and 100-year evaluation. The older station-utility A4b stays separate.

## Preparation evidence

Ran the [offline checks](artifacts/preflight.py) against committed A3
synthetic files and station metadata. [Expected receipt](artifacts/synthetic.json).
Used PyArrow 16.1.0. This synthetic control preceded observed access.
All observed inputs remain development evidence. The pilot sites and windows are design choices
for this bounded study. Record any change before accessing values.

## Data calendar and missingness preflight

Preserve each producer's date labels on its own proleptic Gregorian
axis. PRISM labels a day by its 12 UTC end. gridMET nominally uses
midnight Mountain Standard Time. Compare distributions by season.
Do not pool products, shift dates or assume coincident events.

| Window per site and product | Axis days | Expected jointly valid if complete | Adjacent pairs if complete |
|---|---:|---:|---:|
| Fit [1981-01-01, 2011-01-01) | 10,957 | 10,957 | 10,956 |
| Temporal validation [2011-01-01, 2021-01-01) | 3,653 | 3,653 | 3,652 |

Preflight each role when opened, before any scientific run using it
or reservation of scarce compute. Pin actual axis, field availability,
source mask, joint counts and eligible periods in a reviewed receipt.
Keep validation weather closed until the fit is frozen. Explain any shortfall
against the complete case. Require every day valid for a complete
month or year. Exclude unavailable rows and both adjacent pairs.
Test leap day, year-end, both window edges and the fit/validation cut.
The synthetic receipt cannot satisfy this gate for real measurements.

## Execution

Use rogerlew/cligen-rs, current `origin/main`, topic and only push
target `research/a4b-stoch-calibration`. From the repository root,
use Python with PyArrow for the fixture check.

```sh
d=docs/work-packages/20261224-a4b-stochastic-calibration/artifacts
mkdir -p target
python3 "$d/preflight.py" > target/a4b-synthetic.json
cmp "$d/synthetic.json" target/a4b-synthetic.json
```

1. Freeze the source manifest and site roles, screen inherited data
   identities and verify access terms. Begin with one New Meadows
   seven-field PRISM sample. Qualify all fields, units, cell and day
   boundary before expanding. Keep gridMET separate.
2. Freeze normalization fixtures, rejection tests and the offline
   companion contract. Run the real calendar and missingness preflight.
   Save source and normalized hashes and eligibility by partition.
3. Fit each development station and product twice from clean outputs.
   Seal fit identities before reading validation values. Repeat the
   fixed procedure at Fish Springs. Report support and reconstruction
   errors by month and wet state, including rare wet amounts.
4. Publish the comparison and decision in this package. Retain raw
   weather outside Git. Record the exact commands, dependency versions
   and permissible artifact locations. Update the plan, roadmap and
   catalog. Require resolved review and current `cligen-required`.

## Exit criteria

Require trustworthy input lineage, repeatable logical payload hashes,
the [mechanical and diagnostic tests](../../specifications/SPEC-STOCHASTIC-CALIBRATION.md#acceptance)
and explicit unsupported contexts. Hand a qualified companion to A4c
only for the supported source and sites. If a prerequisite fails,
record the failed input and smallest corrective step. Preserve a PRISM
hold if needed and complete independent comparator work. No scientific
promotion follows from a successful fit alone.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

If execution changes production functions in `crates/`, also run the
workspace LCOV and CRAP gates in [AGENTS.md](../../../AGENTS.md).
