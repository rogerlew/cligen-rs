# Station explorer consistency

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from ce7dac6e

Use the [US 2027 source](../../../tools/pages/static/app.js) as the design authority. Restore its station directory, single-click entry, seasonal tabs and monthly summary, followed by the evidence matrix and selected parameter line chart. Preserve the two networks, station identities, filters, deep links, Q1 and Q2 data, and the map overlap picker.

## Fixtures before implementation

Use [Q0](../20261230-station-explorer-q0/package.md) and the same native archives. The seasonal summary uses only station-local years with every date at 24 hours under fixed-offset-start-v1 within 1996–2025. Both archives together have 854 stations. Aberdeen USW00054933 starts in June 2007 and ends with an incomplete local day in December 2025. Expect 17 years from 2008 through 2024 including five leap days. Compute mean monthly and annual precipitation totals and counts of days over 0 mm. Average daily highs and lows over contributing dates. Keep partial years in the existing monthly evidence where eligible. Request independent review of these new calculations. No grade or model changes.

Captured the old index, Niwot, overlapping markers and Porter Canyon on desktop and touch layouts. Require six native links per full list page, map filtering unaffected by paging, single-result Enter, no arbitrary first match, direct map selection, overlap handling, return and filter restoration. Check both seasonal plots, selected month, numeric table, missing values and wind detail. Verify full archive replay and unchanged Q1/Q2 cells.

## Implementation and replay

Specification 703d58e5 and implementation f333d059 supersede the E0 selection panel and E1 chart grid. The [reference adapter](../../../tools/station-explorer/reference.cjs) bundles named renderers from the existing US 2027 app and scopes its stylesheet to shared controls. Keep that source authoritative for future explorer work. The original site is unchanged. The seasonal chart and the selected field chart use the US 2027 axes, lines and symbols. Each tooltip names the correct network and years. The evidence matrix, station methods, wind sectors and linked cohorts remain available on the station page.

Use the same [E1 environment](../20261230-station-explorer-e1/package.md#build-and-use), the Q0 through Q2 bundles and both original native databases. The builder verifies the daily archives against the pinned Q0 checksums and opens them read-only. Run from the project root.

```sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
```

Open `../20261230-station-explorer-e1/raw/site/index.html` relative to this package. Each row is a normal station link. Browser Back preserves the prior map view. All stations centers the station on the filtered map. Only overlapping markers need a chooser. Use the Precipitation and Temperature tabs above the table and select any of the 252 evidence cells below. The complete-year summary and the full-record evidence can differ because the latter includes eligible data from partial years.

## Review and results

Independent reviewer `station_summary_review` checked the [calculation](../../../tools/station-explorer/seasonal.sql) and the production data from f333d059 against the ce7dac6e baseline. The reviewer derived calendar bounds from station endpoints independently of the annual table. The sample covers 16,943 station-years, 6,188,581 days and 4,386 leap days. All 44,408 statistics matched compensated sums within 1e-9. The largest absolute difference was 8.51e-11. Of these values, 81 fell on one-decimal rounding boundaries where summation order can change the last displayed digit. The table and plots format the same stored numbers. Removing the three summary fields restored the old catalog digest exactly, including all Q1 and Q2 data. Clean disposition.

[Verification](artifacts/verification.txt) covered every rendered summary on desktop and eleven on mobile. [Chromium tests](artifacts/browser.txt) exercised both layouts, keyboard navigation, direct and overlapping markers, return links, filters, paging, line visibility, release identity and missing data. An initial mobile tap could open a new link in the chooser. Dispatching on click after pointer release fixed the issue. Six consecutive taps in the Niwot/Boulder fixture left both choices available. Comparing screenshots at both sizes confirmed the intended directory and profile changes, unchanged network colors, relief and header. Before images are under `raw/` and the rebuilt captures are under E1's `raw/`. The [site manifest](artifacts/site.json) and browser checks matched across two builds. Root formatting, Clippy with warnings denied and tests passed.
