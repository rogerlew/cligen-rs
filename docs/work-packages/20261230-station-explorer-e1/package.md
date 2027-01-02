# E1 · Station profiles and monthly evidence

The [US 2027 consistency update](../20261230-station-explorer-consistency/package.md) supersedes the original interaction and screenshot descriptions below.

EXECUTED-COMPLETE · feat/ghcn from b7c9ece5 · 2026-12-30

Implement [E1](../../specifications/SPEC-STATION-EXPLORER.md#work-packages) in parallel with Q2 under the [shared plan](../../exec-plans/20261230-station-explorer.md). Preserve E0's linked map and directory and the original US 2027 site. Build a local, versioned profile for each station. Include climate charts, a keyboard-selectable monthly matrix, observed baseline support and its limitations, method provenance, sector frequencies and method-specific Q2 cohort evidence. Defer day and hour drill-down, station comparison and formal quality grades.

## Fixtures and gates

Use [Q0](../20261230-station-explorer-q0/artifacts/axis.csv) and [Q1](../20261230-station-explorer-q1/artifacts/verification.txt). Keep fixed-offset-start-v1, inclusive local endpoints within 1996–2025 and the native eligible masks. Q1 requires complete local days, complete calendar months for peaks and eligible adjacent dates for transitions. Retain partial days for sector samples. No changes to calendars, eligibility or estimates. Pin 854 stations, 10,248 calendar-month profiles, 215,208 evidence records, 174,216 wind sector rows and 151,755,587 in-span hours. Inspect cells against source data for Porter Canyon, an I7 site, and a GHCN station with absent baselines. Porter July precipitation has 341 contributing days, 306 days with complete raw observations, 339 accepted daily controls and 7,219 unmarked forcing hours. Reproduce E0's Niwot/Boulder fixture and compare map screenshots on desktop and mobile. Trigger independent review for calculated display percentages, chart behavior and evidence interpretation.

## Build and use

Run from the repository root with Node, DuckDB 2.0.1, GDAL, Q0/Q1/Q2 bundles, and local Chromium and Playwright for tests. The builder accepts a DUCKDB override. Set NODE_PATH to a local installation of Playwright and CHROMIUM to its headless Chromium binary if they are outside the default paths.

```sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
```

Open `raw/site/index.html` directly or serve that directory over localhost or HTTPS. The map remains available with no network or tile access. Select a station and choose View climate. Return via Station map to preserve the filters and map extent. The [builder](../../../tools/station-explorer/profiles.cjs) verifies the source manifests and checksums, joins Q1 to Q2 by station, network, parameter and month, then emits 854 profiles. Only the selected station loads. A small JavaScript wrapper carries each JSON payload so offline file links work. The browser checks profile identity and the catalog's SHA-256 of the decoded payload. Each profile has 252 unique monthly cells and 204 wind bins. Missing or incompatible archives stop the build.

Each card opens the selected month. In Monthly evidence, use the arrow keys, the field and month controls, or another cell to move. Color and the unfilled percentage use Q1 unmarked hours divided by eligible hours in the assembled sample. The observed baseline has its own denominator. For SNOTEL controls we report accepted daily counts separately from unfilled hourly timing. Validation panels label component-level cohorts and limitations. The raw evidence and membership remain unchanged. Fractional frequencies are displayed as percentages. Wind sectors include partial local dates.

A direct test link from the generated directory is `index.html?release=ghcn-v2-snotel-v3&network=SNOTEL&station=2170%3ANV%3ASNTL&field=daily_precip_mm&month=7`.

## Verification

Ran the commands above. [Browser tests](artifacts/browser.txt) passed with Chromium on desktop and touch layouts. Checked direct files and local HTTP, map restoration, matrix navigation, cell reload, missing identities and values, Porter Canyon controls, I7 and linked solar method receipts. A clean replay produced the same [site manifest](artifacts/site.json). The E0 and E1 landing view and the nearby station chooser screenshots matched byte for byte at both viewport sizes. Selection now includes a climate link. Before and after comparisons and profile screenshots are under `raw/`. Q2 supplies cohort evidence only. Q3 grading, E2 calendar views and E3 nearby comparisons remain separate.

Independent reviewer e1_check reviewed the E1 changes from b7c9ece5. Checks included five stations on both layouts, direct and baseline values, malformed links, January-to-December keyboard wrap, map return, missing payloads and tampered payloads. All 1,260 sampled Q2 statuses, receipt links and limitations matched the final Q2 release. Clean disposition. Final browser suite and build replay used the production Q2 archive. Repository Rust checks are shared with Q2.
