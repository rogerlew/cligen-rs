# External comparison protocol

This is a dispatch template. No benchmark is authorized by opening
this document. The operator requires independent development and an isolated
black-box run for every WEPPCLIFF-Python comparison. The operator cited the
[upstream contributor agreement](https://github.com/ryanpmcg/WEPPCLIFF-Python/blob/main/CLA.md).
This is a project boundary, with no legal interpretation of that agreement.

## Daily comparison checklist

1. Freeze the Rust candidate predictions before comparison. Use only
   development cases for this package. Select site-days with all 24 local
   hours hidden and accepted truth for temperature and precipitation in
   every hour. Require identical site-days for all three daily fields and
   both methods. If none qualify, expand the development fixture with
   explicitly aligned 24-hour outages before fitting again under a new ID.
2. Create a private export containing only the approved masked daily input,
   station keys, verified local dates, units, authorized shared predictors
   and missing-value indicators. Withhold a daily field if it would use
   any hidden or originally missing required hour. Check for target leaks
   through daily totals, aliases and auxiliary inputs. Never export
   answer tables, unmasked targets, model code or candidate predictions.
3. Prepare an immutable request per method. Pin method name, public package
   revision and runtime image digest, documented executable invocation ID,
   seed where supported, input and case-list hashes, expected site/day
   counts, predictor list, units, scorer digest and timeout. Hash the exact
   request bytes with SHA-256. Register the request and a fresh run ID
   before launch. Different input privileges warrant a separately labeled
   system comparison. Never present those as equal-input algorithm tests.
4. For **each method and each attempt**, allocate a fresh agent with no
   inherited conversation (for example `fork_turns="none"`), no previous
   implementation context and a disposable working directory. Context
   isolation alone does not restrict file access. Give the runner only
   the masked bundle, a pre-provisioned black-box executable, a private
   output directory and a write-only handoff to the independent scorer.
   Keep the repository, other runs, network, credentials, source trees and
   answers outside its accessible environment. No shared terminal logs
   or streaming progress to developers. If unavailable, record
   `isolation_unavailable` and continue native work without a comparison.
5. Dispatch only the following instructions with the run-specific handles.
   The comparator and scorer run separately. The scorer alone has read
   access to eligible development truth and checks all case keys. It
   uses a frozen case manifest, computes pooled daily errors (prediction
   minus observation) and is the sole issuer of authenticated success
   receipts. It sends them to the gate via a private file. No comparator output
   goes directly into a developer's context.

## Hourly precipitation requests

For a precipitation-only request, apply the checklist with these changes.

- Freeze the original hidden precipitation keys and the hourly predictions.
  Select every masked hour with accepted truth on the specified stations
  in the evaluation window. Preserve the original masks and all dry cases.
  Temperature availability and whole-day coverage do not affect selection.
- Export masked interval precipitation in mm with an explicit clock and
  interval-end convention. Keep natural gaps blank. Register any other
  predictor, including daily weather fields, and exclude precipitation
  totals derived from the answers.
- Bind site and hour counts to the request. The scorer verifies time
  alignment against visible rain, rejects missing or duplicate target
  predictions and pools errors across the entire manifest. Use the
  [hourly receipt](../../specifications/ghcnh-precip-comparison-v1.schema.json)
  in place of the daily schema. Apply all release checks to station-hours.
  Do not infer zero from an absent prediction.

### Synthetic preflight and timing

When the operator authorizes autonomous troubleshooting, use a separate
disposable environment for each method. Test the documented executable
on synthetic weather with known gaps. Keep diagnostics local to that
environment. Limit them to public CLI options, installation checks,
input and output formats, and synthetic fixture checks. The source,
traceback, implementation and data restrictions still apply. Transfer
only a sealed invocation to a fresh benchmark runner. Register its digest
and the scorer before each full attempt. Never send external predictions,
scripts or unfiltered diagnostics to the development team.

When timing is requested, the trusted coordinator measures launch to exit
outside the station sandbox. Measure the full batch and scoring separately.
For the 41-site experiment record the worker limit, wall milliseconds,
median and nearest-rank p95 of the 41 station durations, plus the elapsed
time of the scoring attempt if it ran. Validate counts and bounds and
join these aggregates by opaque run ID. Keep failure receipts at four
fields. Report failed-attempt time separately from successful throughput.

## Fresh-agent instructions

> Project cligen-rs, starting branch feat/ghcn at the supplied request
> revision, push target none. You are the independent benchmark runner.
> Do not open the project repository. Run only the requested MICE or
> PHIGI benchmark via the supplied public executable interface. Verify
> request and input identity first. Do not inspect, search, introspect,
> debug, modify or explain WEPPCLIFF source or implementation. Do not use
> local adapters, open tracebacks, sign agreements, submit patches or
> contact upstream. Keep stdout and stderr private. If a supported
> executable is missing, return entrypoint_unavailable. Never improvise
> by reading code. Submit private predictions only to the supplied
> scoring interface. On success, end after the write-only handoff.
> On failure send only an allowed failure code through the private status
> handle to the gate. Never issue a success receipt. No narration, code,
> logs, paths, predictions outside the handoff, exception
> text, internals, or recommendations. End this assignment after one
> attempt. Never join the implementation or review team for this engine.

## Release and retry

An independent gate must parse a single UTF-8 JSON object with unique
keys, finite numbers and no trailing content. Validate against the
[closed receipt schema](../../specifications/ghcnh-comparison-v1.schema.json)
**before** delivering any result to the development team. The gate wraps
a failure code in the four-field failure receipt. For every receipt match
method and digest to the registered request. For success only, match the
expected sites and complete site-day counts and verify the scorer
attestation, units, feasible timing and
`abs(bias) <= mae <= rmse` within rounding tolerance. Reject unapproved
fields, paths, free text, partial coverage, mismatched keys, duplicate
days and impossible values. Never forward rejected payloads. Release
only the validated aggregate or a registered error code. No unrestricted
agent-to-developer messages. Test this boundary with synthetic payloads
before any real dispatch.

Record only the approved receipt, opaque run ID, revision, hashes,
predictor access class and disposition. Destroy the disposable workspace
and private logs after validation. Never tune against external predictions.
For unchanged inputs reuse the validated aggregate. A retry gets a fresh
agent and run ID. If a safe invocation is unavailable, record the missing
comparison and make no comparative claim. Historical combined pilot
commands are outside this procedure.

## Daily temperature and humidity comparison

Use the [thermal protocol](../20261228-thermo-comparison/package.md)
and [closed receipt](../../specifications/ghcnh-thermo-v1.schema.json).
Daily humidity means direct dew point in °C. Never substitute a
dew-point-derived RH score. Apply the daily dispatch controls above
with Td in place of the precipitation outcome. Retain the original
rain truth completeness screen and require complete hidden T, RH and
Td as well. Keep ERA5 auxiliaries separate from target measurements.

For local WEPPCLIFF 2.1.1 benchmarking and synthetic checks the
operator authorized automatic passing of the CLI license option.
Use the per-user [provisioner](../../../research/ghcn-rs/thermo-comparison/provision-license.sh)
in a disposable environment. While that authorization exists, do
not request it again. This does not authorize signing agreements,
changing upstream software, or making submissions.

## Daily wind comparison

For the [wind request](../20261228-wind-comparison/package.md) use the
[wind-only receipt](../../specifications/ghcnh-wind-v1.schema.json)
and retain the daily isolation and registration requirements. Replace
the joint precipitation and thermal screen with a complete 24-hour
hidden wind screen. The daily wind roles are scalar speed and resultant
direction. Freeze the supported direction subset before dispatch and
retain all speed days. Disclose these denominators and the different
predictor access. Never send grid winds or partial wind days. Require
the full calendar and checks for both wind fields as defined by the
[research spec](../../specifications/SPEC-GHCNH-IMPUTATION.md#blind-daily-wind-comparison).
The existing authorized local provisioner also applies here.
