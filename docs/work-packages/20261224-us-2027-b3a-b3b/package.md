# US 2027 B3a and B3b

SCAFFOLDED · 2026-12-24 · Research only

Build a complete first pass and test two targeted corrections under
[the frozen contract](../../specifications/SPEC-US-2027-B3.md) and
[living plan](../../exec-plans/20261224-us-2027-b3a-b3b.md). Preserve
[B1/B2](../20261224-us-2027-b1-b2/package.md) and its independence hold.
Use only the 298 fit candidates for development. No B4–B6, generator,
legacy or production changes.

## Calendar preflight

Ran [preflight](artifacts/preflight.py) before fitting. The [receipt](artifacts/preflight.json)
pins native_label_identity_v1 on 10,958 proleptic Gregorian dates in
[1991-01-01, 2021-01-01), no structural exclusions, and
[daymet_official_365_v1](../../specifications/a10-daymet-calendar-profile-v1.json)
under [SPEC-A10-CORPUS](../../specifications/SPEC-A10-CORPUS.md), 10,950
observations and eight missing leap-year December 31 labels. Keep
February 29. Test both window boundaries, full native months before
date intersection, gaps, 2020 cutoffs and complete years requiring all
12 complete months. No imputation.

## Gates

Require synthetic, access, block, mask, identity, full coverage and
replay checks, independent review, cargo fmt --check, cargo clippy
--all-targets -- -D warnings and cargo test. No production functions.
