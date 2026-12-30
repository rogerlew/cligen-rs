# Guide, methods and about pages

EXECUTED-COMPLETE · 2026-12-30 · feat/ghcn from 3801ac1b

Replace the guide dialog with a permanent page. Follow the [US 2027 notebook](../../../tools/pages/static/about.html) for the shared reading layout, header and About structure. The [explorer contract](../../specifications/SPEC-STATION-EXPLORER.md#reader-pages) governs the three pages. Use the existing site builder and archive evidence. Keep all weather values, sample membership, grades, list and chart interactions unchanged.

## Checks before implementation

A fresh reader will inspect the current site without development context. Resolve terminology in the interface and guide, document both archives by measure and test direct files, HTTP, fragment links and keyboard navigation on desktop and mobile. Start with Porter Canyon July precipitation, a full-record versus whole-years example and absent observed series. Compare the original E1 catalog hash with the new build. Preserve the US 2027 site and existing numeric contracts. No new scientific calculations or grading.

## Delivery

The [fresh-reader review](artifacts/reader-review.md) records the terms that needed explanation and the second read. Commit `3dd0bc54` adds standalone Guide, Methods and About pages. All four views reuse the US 2027 header. The reading pages use its stylesheet unchanged and load without fetching station profiles. About follows the original sequence of purpose, motivation, construction and accountability. The station matrix explains the sample definitions at the point of use and links its model names to Methods.

The Guide uses Porter Canyon in July to show how 341 assembled days and 306 complete original days can give different averages. The 88.2% coverage calculation uses 7,219 of 8,184 hours. Annie Springs shows why daily precipitation totals can coexist with a fully reconstructed hourly series.

## Scientific references

- GHCN model choices and archive scope follow the [station specification](../../specifications/SPEC-STATION-CLIMATE.md), [reconstruction](../20261229-station-reconstruction/package.md) and [national build](../20261229-station-national/package.md).
- SNOTEL follows the [network specification](../../specifications/SPEC-SNOTEL.md), [climate build](../20261230-snotel-climate/package.md), [I7 correction](../20261230-snotel-i7/package.md) and [Porter Canyon review](../20261230-snotel-porter/package.md).
- The [monthly samples](../20261230-station-explorer-q1/package.md) and [validation evidence](../20261230-station-explorer-q2/package.md) govern the definitions and examples. This work introduces no grading rules.

## Verification

With the [E1 inputs](../20261230-station-explorer-e1/package.md) present and Playwright and Chromium available, run from the repository root.

```sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

All checks passed. [Browser results](artifacts/browser.txt) cover local files, HTTP, section links, keyboard navigation, the examples and existing station interactions. Additional inspection at 320, 390 and 1440 CSS pixels found no page overflow. The [build manifest](artifacts/site.json) retains the original 854 profiles, release and payload SHA-256, as well as the map script and relief image hashes. The generated site stays local under `docs/work-packages/20261230-station-explorer-e1/raw/site/`.
