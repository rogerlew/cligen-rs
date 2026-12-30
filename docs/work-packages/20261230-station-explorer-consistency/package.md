# Station explorer consistency

IN PROGRESS · 2026-12-30 · feat/ghcn from ce7dac6e

Use the [US 2027 source](../../../tools/pages/static/app.js) as the design authority. Restore its station directory, single-click entry, seasonal tabs and monthly summary, followed by the evidence matrix and selected parameter line chart. Preserve the two networks, station identities, filters, deep links, Q1 and Q2 data, and the map overlap picker.

## Fixtures before implementation

Use [Q0](../20261230-station-explorer-q0/package.md) and the same native archives. The seasonal summary uses only station-local years with every date at 24 hours under fixed-offset-start-v1 within 1996–2025. Both archives together have 854 stations. Aberdeen USW00054933 starts in June 2007 and ends with an incomplete local day in December 2025. Expect 17 years from 2008 through 2024 including five leap days. Compute mean monthly and annual precipitation totals and counts of days over 0 mm. Average daily highs and lows over contributing dates. Keep partial years in the existing monthly evidence where eligible. Request independent review of these new calculations. No grade or model changes.

Captured the old index, Niwot, overlapping markers and Porter Canyon on desktop and touch layouts. Require six native links per full list page, map filtering unaffected by paging, single-result Enter, no arbitrary first match, direct map selection, overlap handling, return and filter restoration. Check both seasonal plots, selected month, numeric table, missing values and wind detail. Verify full archive replay and unchanged Q1/Q2 cells.
