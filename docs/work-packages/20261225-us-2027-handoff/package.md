# Document the station review and check the Harder–Pomeroy handoff

Status EXECUTED-COMPLETE · 25 December 2026 · documentation and compatibility

## Decision

Keep B3.8 snapshot 2027.b6.7 as the provisional opt-in choice for current
normals. The operator accepts the [reviewed](../20261225-us-2027-promotion-review/artifacts/findings.md)
−1.97% annual precipitation departure for this stage. One faithful 30-year
sequence per exported station measures transfer from file targets. It
cannot establish bias against gauges. Retain the existing regional data.
The matched comparison covers 2,416 stations and only 30 of 196 current
California and Nevada sites. Report that selection when interpreting means.

The notebook now distinguishes complete native months from common dates,
identifies 808 estimates with 27–29 years of overlap, and explains why
a station grade can conceal a poor individual month. Storm timing,
intensity and wind still use historical inputs. Defer NOAA partial
duration series and any new acquisitions. A future regional check could
use [USCRN](https://www.ncei.noaa.gov/access/crn/products.html) or
[COOP](https://www.ncei.noaa.gov/products/land-based-station/cooperative-observer-network)
after checking location, period and dependence. More gauges alone cannot
change the membership of two frozen snapshots. No reserved data accessed.

## Tahoe compatibility check

Use the two existing A4a profiles with the unlocalized Tahoe station.
The Blackwood fixture supplies the two example hills, Fourier setting and
46-year calendar. The 16,802 dates per profile are synthetic. No observed
calendar inputs, calibration, new sampling method or generator edits.
See [use and limitations](artifacts/README.md) and [output hashes](artifacts/check.json).

The original plan specified burn zero. The original control stopped at
day 15,592. A faithful v1 diagnostic with the same inputs showed wind
direction 360.0008544921875° on the simulation date 2022-09-08. No value
was clipped. Use burn 17, the K10 fixture setting, for both compatibility
examples. Repeating generation reproduced both pairs and their quality
and provenance files byte for byte. Retain all 66 and 59 retry-limit
events. This exercise does not resolve the [A4d hold](../20261224-a4d-stochastic-evaluation/artifacts/results.md)
or qualify the joint sampler.

WEPP-Forest 1.3.3 read the companion text files with daily dew point.
Both distributed and standard runs with hourly Harder–Pomeroy and the
default offset produced water balance records covering every date for
hills 195 and 417. The companion Parquet v2 checks cover profile, schema,
dates, printed precipitation and dew point precision, generated flags,
ordered RH bounds and absent VPD. They do not test direct ingestion of
Parquet by WEPP-Forest or physical snow performance. All decks and outputs
were isolated from active projects.

## Reproduction

Use the [pinned executable and staging instructions](../20261225-us-2027-dew-point/artifacts/replay.md)
and WEPP-Forest Blackwood fixtures (checkout 60885499). The executable
identities used here are SHA-256 digests. The checkout identifies the
fixtures only.

- CLIGEN `9dbe725b74f69000608e58f602e034673af1acd9c99e95097d27f0d79599b719`
- WEPP-Forest `4c2421ea1dc42c8d2cb5893f9ac447b122954ab3ebbe43e6200ca00f4c12d7ed`

Run from the repository root with Python 3.12, assertions enabled and
PyArrow installed. Use a new directory for each run.

```bash
a=docs/work-packages/20261225-us-2027-handoff/artifacts
stage=$HOME/.local/share/cligen-rs/B310-1/dew-selection/stage
out=$(mktemp -d)
bash "$a/handoff.sh" "$stage" /home/workdir/wepp-forest-rs "$out/tahoe"
python3 "$a/check.py" "$out/tahoe" > "$out/check.json"
cmp "$out/check.json" "$a/check.json"
```

## Notebook and gates

Replayed New Meadows in a clean directory using the Releases example,
the adapter at 5866257 and the verified .7 archive. The 30-year burn-zero
project pin was `62f0657c736fd59e41d7d4fbe699297de20a7c25c208274608680ae48afd45ff`.
[Hosting instructions](artifacts/publication.md) now cover all eight.
Publication approval, executable availability and public hosting remain
separate from this private preview.

Passed formatting, Clippy with warnings denied, Cargo tests, Node syntax,
Ruff, six notebook tests, repeat public builds and the archive-only and
private build checks. Desktop and mobile route and accessibility checks
passed on public and private builds. Private HTTPS screenshots at 1366
and 390 pixels matched the staged pages and the New Meadows chart matched
the prior preview. No change to data, grades, styles, archives, production
defaults or the legacy collection.
