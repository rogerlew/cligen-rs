# Promote B3.8 in the US 2027 explorer

Status: EXECUTED-COMPLETE · 24 December 2026

The operator chose B3.8 as the provisional primary explorer model and
requested regional normals and preservation of B3.1 and B3.2. Use
research/us-2027-b38-promotion from d2640db on the B3.9 stack. Main
329953b lacks these dependencies. Keep generator defaults and legacy
collections unchanged. No hosting, independent claim or reserved access.

Follow the [plan](../../exec-plans/20261224-us-2027-b38-promotion.md)
and [snapshot rules](../../specifications/SPEC-US-2027-B6.md#b38-promotion).
Calendar preflight reproduced the [receipt](../20261224-us-2027-b5a-b6/artifacts/preflight.json)
before science. The 10,958-label Gregorian 1991–2020 axis retains leap
days. A10 Daymet omits eight December 31 dates, leaving 10,950 days
and 10,942 consecutive pairs. Require complete native months before
intersection. No pairs over gaps. Boundary and missing-day fixtures
passed. B3 masks and threshold tests remain in force.

## Disposition

**Promote B3.8 to the provisional explorer model.** The [new snapshot](artifacts/releases.json)
is 2027.b6.2, revision 3. The map, directory and station links open
on B3.8. Users can switch to B3.1 and B3.2 at the same station. All
2,765 records have dispositions and 2,673 have downloads. Preserve
the 92 unresolved records without generator inputs. Decision 17
records the operator's choice.

The [regional results](artifacts/results.md) show 896.7 mm per year
on 103.9 wet days for B3.8 across 2,416 matched locations. Regional
normals include all three models, legacy and the three grids. Flag
opposing differences from 2015 descriptively. The separate withheld
location view contains no reserved observations. The estimates remain
subject to shared inputs, support selection and differing historical
periods. No independent accuracy claim or generator change.

## Verification

The design at 1d0d92e preceded the [science](artifacts/science.json)
and exports at 3ec1db0. Follow [reproduction](artifacts/replay.md).
The staged preview on forest is
`~/.local/share/cligen-rs/B38-promotion/verified/staged/`.

* Both full applications and packages matched byte for byte. Recomputed
  every estimated precipitation field from the archived sufficient
  statistics and checked retained values. Every non-rain record matches
  B3.1 byte for byte. Station documents and legacy files passed both
  readers and SQLite catalog checks. All versions replayed the New Meadows
  project and reproduced CLI bytes between formats after the selector
  echo adjustment. Earlier digests and the older project test matched.
* Duplicate regional builds matched. Two public builds were identical.
  Checked 48 public, 51 staged and 2,816 local-view assets across 2,765
  routes. Prior station metadata, routes, grades and both archive digests
  matched the earlier preview. Missing B3.8 archive failed closed.
  See [asset hashes](artifacts/staged.sha256) and the [staged digest](artifacts/staged-tree.sha256).
* Staged and local tests passed Chromium 147.0.7727.15 at 1,366 and 390
  pixels including model links, summaries, withheld location switch,
  downloads and axe checks. Inspected desktop and mobile layouts.
  Thirteen Python tests passed. Ruff checks and formatting passed on
  22 files. Actionlint, Rust formatting and Clippy with warnings denied
  passed. Cargo test passed with 256 tests and ten ignored. No production
  Rust functions changed.
* Keep the topic unmerged pending integration of the parent stack.
  Hosted release requires the existing main-only publication process.
