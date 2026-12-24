# US 2027 provisional station archive and Pages contract v1

B4 is an offline, private research build. Preserve [B3.1](SPEC-US-2027-B3.md),
the [fixed agreement reference](SPEC-US-2027-AGREEMENT.md) and the
[B1/B2 audit](SPEC-US-2027-EVIDENCE.md). No production catalog, runtime
or release change.

## Inputs and identity

Read only the four receipt-bound B3-1/catalog files, committed station
and grid support metadata and B3 flags, decision, specification and
reference files. Check digests before decoding. No fit comparisons,
B12-1, daily series, protected points or confirmation evidence. Consume
the existing support masks and diagnostic nulls. Never reassess a date.
Bind us-2027, version 2027.b4.1, database revision 1, reconciliation B3.1,
reference commit and digests, input manifest and grade identifier to the
database. A detached SHA-256 binds its exact bytes. Compare logical
content separately because container bytes may change. No overwrite
of an existing build. Keep the original version and bytes available.

## Private relations

Preserve details (both passes, diagnostics, masses and effective weights,
sensitivity and exclusions), history (79 rows × 12 slots), metadata
(original header records and digest), station, grid support, field units,
boundaries, identity and input digests. Key by exact par, field, month
and threshold where applicable. Keep history in file units and comparisons
in B3 units. The primary view uses positive record numbers and excludes
mm1. Each station has two sets of agreement letters and separate B3
flags. Preserve a versioned research station document with original
metadata, original parameter values and primary estimates or explicit
dispositions, keyed and hashed per exact filename. For E resolve the
historical value, for U keep the original but no usable replacement.
Preserve the original 67 other parameter rows and scalar disposition.
[SPEC-STATION-DOCUMENT](SPEC-STATION-DOCUMENT.md) v1 requires legacy
adapter lineage. A provisional reconciliation cannot claim that lineage.
Keep the research document distinct and defer generator exports to B6.

## Grading and evidence

Use binary64 scores and pinned inclusive maxima. Compare station D to
estimated slots by integer products. Pass through U then historical E.
Record d, n, E and U. The fixed reference never depends on the viewport.
Check regenerated selected-pass ranks separately from grading. Compare
A/B/C/D/F on common evidence. Count E/U changes separately, flag changes
in denominators, source support and eligible slots. Report both passes,
promotions, demotions, ties, coverage and paired absolute discrepancy
changes nationally and by parameter and month. B3.1 has one shared source
mask per row. No new claims about accuracy or independent evidence.

## Static site

Follow Forest's tools/pages/build.py and check.py pattern with an output
directory argument and relative resources. Default builds use only
committed summaries, public catalog metadata, categorical grades and
warnings, national aggregate changes and a locally served map. No
station-level climate values, scores, weights, private paths or databases
in that build. Explicit local mode verifies the private database first
and writes per-station detail only outside the checkout. Fail closed on
hash or identity mismatch, unknown, repeated, missing or wrong-case keys.
Use stations/?collection=us-2027&version=2027.b4.1&station=id106388.par
with one exact UTF-8 query value per key. Never resolve an arbitrary path.
An upgrade requires a new immutable version. No fallback to latest.

Map selection has a keyboard-accessible search and list equivalent.
Use text alongside grade colors, a focusable heatmap, equivalent chart
data and explicit missing evidence. National changes stay unfiltered.
Serve the full view only on loopback. No deploy, upload, analytics or
runtime integration. Before future public distribution review rights.
