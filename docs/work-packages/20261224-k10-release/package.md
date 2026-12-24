# Reproduce WEPPpy K10 burns and release 6.0.1

Status SCAFFOLDED · 2026-12-24 · Mixed evidence

## Objective and scope

Offer deterministic WEPPpy-compatible burns without changing default weather.
Qualify and publish source and three native binaries. Exclude adoption, runner
changes, unrelated quality fixes and experiments.

## Authority and plan

ADR-0001, reference/cligen532/cligen.f 723–737 and the opt-in fork delta in
[SPEC-GENERATION-PROFILES](../../specifications/SPEC-GENERATION-PROFILES.md).
Freeze fixtures and contracts, review, implement, review science and distribution,
verify gates, rehearse, merge, qualify main, obtain exact approval, verify deposit
and downloads, then reconcile records. See [ExecPlan](../../exec-plans/20261224-k10.md).

## Data calendar and missingness preflight

Ran artifacts/preflight.py before comparisons. Gregorian civil dates map by
identity, January 1 inclusive to next January 1 exclusive. Mt Wilson 1990–2010
has 7670/7670 valid precipitation and temperature triples including five leap
days, no sentinels, 252 complete months and 21 years. A3 site 2020 has 366/366,
12 months and one year. VP and masked each have 366 complete forcing rows,
365 observed, excluding February 29 and December 31 respectively. Require all
fields and true mask for every date in a complete observational month or year,
giving 11 months and zero years for each masked case. No shifting or filling.

## Execution and dispatch

Codex integrates rogerlew/cligen-rs from origin/main 6041eee on release/6.0.1,
then docs/6.0.1-record from the protected merge. Independent reviewers read only.
No direct push to main.

## Gates, exit criteria and artifacts

Require AGENTS.md gates, ten daily byte comparisons, mapped replay, schema
and packaging checks, and docs/release-checklist.md through anonymous verification.
Complete only with verified publication and recorded DOI. Hold at an unmet
external prerequisite with the precise resume step. Evidence in artifacts/.
