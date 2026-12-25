# Repair international GHCN station names

Status: EXECUTED-COMPLETE

Date: 2026-12-24

Evidence mode: Ran

## Objective and scope

Repair 43 station labels in the jimf-cligen532 GHCN source and prepare a
versioned ghcn-intl payload for offline CLIGEN-RS sync. Keep the 2026.07
archive, production defaults, parsers, SQLite bytes and all other collections
unchanged. WEPPpy is outside this package. The operator initially placed publication
on hold. Do not change the Zenodo hook or publish the topic as software.

## Authority and plan

[SPEC-PAR](../../specifications/SPEC-PAR.md) gives record 1 an A41 display
field followed by I2, I4 and I2. In this particular GHCN export the numeric
fields are all blank. An extra leading space pushes the last name byte into
the state field. Capture the failing set, move exactly one leading space
to the end of each affected record, and compare all source and duplicate
files with the pinned payload. Follow the
[ExecPlan](../../exec-plans/20261224-ghcn-headers.md).

## Data calendar and missingness preflight

Not applicable. These inputs are station parameters. The smoke runs use
continuous synthetic weather without calendarized observations.

## Gates and exit criteria

Require cargo fmt --check, cargo clippy --all-targets -- -D warnings,
cargo test, offline sync, bitwise station conversion of all five collections,
the GHCN header regression check and paired one-year generator runs for
the 43 repairs. A publication hold leaves the candidate local until the
public asset and sync can be verified. No production Rust functions change.

## Disposition

The local database repair and offline qualification succeeded. See the
[verification record](artifacts/verification.md) for reproduction and
the [43 weather hashes](artifacts/weather-sha256.txt) for output identity.

On 25 December the operator approved merging the producer fix and adding
the data to the existing station release. The [source merge](https://github.com/rogerlew/jimf-cligen532/commit/2b3e9837f1cf8595426c359f46ae2e095cb00faf)
and [data upload](https://github.com/rogerlew/cligen-rs/releases/tag/station-db-2026.07)
are complete. The consumer pins asset 941467208. Anonymous sync, comparison
with the offline cache and all 43 paired runs passed. See the
[integration review](../20261225-research-integration/package.md).
No software release or Zenodo configuration changed.
