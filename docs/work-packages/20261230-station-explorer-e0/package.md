# E0 · Linked map and directory

The [US 2027 consistency update](../20261230-station-explorer-consistency/package.md) supersedes the original interaction and screenshot descriptions below.

EXECUTED-COMPLETE · feat/ghcn · badea95f · 2026-12-30

Implement [E0](../../specifications/SPEC-STATION-EXPLORER.md#work-packages) under the [shared plan](../../exec-plans/20261230-station-explorer.md). Preserve the US 2027 explorer unchanged. Build a separate static site from the verified [Q0 bundle](../20261230-station-explorer-q0/package.md), with 652 purple SNOTEL triangles and 202 green GHCN circles. Preserve the network and exact station ID. Provide coordinate and text search, state, whole-year, elevation, network and variable filters, an overlap picker, keyboard list, versioned selection links, restored state and credited local geography. Profiles and monthly support belong to later packages.

## Fixtures and gates

Use the existing [Q0 calendar preflight](../20261230-station-explorer-q0/artifacts/axis.csv) and [manifest](../20261230-station-explorer-q0/artifacts/manifest.json). No new climate estimation, mask or grade. Use Q0's inclusive fixed-offset interval starts, local 1996–2025 window, whole years, supplied span hours and fill/outside counts. Check the 207,869 year-months against 151,755,587 hours without extrapolation. Test Niwot (663:CO:SNTL) and Boulder 14 W (USW00094075) near overlap, Porter Canyon, Alaska, Hawaii, empty search, malformed versions and browser navigation. Exercise desktop, touch and keyboard, blocked external requests, state restoration and one unchanged US 2027 example. Independent review required for numerical filters and projection.

## Build and verification

From the repository root with Node, DuckDB 2.0.1, GDAL and the Q0 bundle, run the commands below. Use a local Playwright installation on the Node module path and its Chromium or set `CHROMIUM` to a Chromium executable. `DUCKDB` can override the local project CLI.

```sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
```

Open `raw/site/index.html` directly or serve its directory over localhost or HTTPS. The [builder](../../../tools/station-explorer/build.cjs) verifies the pinned Q0 catalog, field dictionary and support checksums. It embeds the station index and geography locally. The browser verifies the embedded payload using Web Crypto. The [site receipt](artifacts/site.json) identifies the asset hashes. A second local build reproduced them. No database or hourly partition is shipped.

The lower 48 use a spherical Albers projection with parallels at 29.5° and 45.5° and origin at 38° N, 96° W. The local 2024 USGS NED mosaic supplies generalized hillshade for orientation only. Alaska and Hawaii are separate insets with state outlines. Without the local VRT the build retains the boundary map and omits relief. US Atlas topology and the existing CLIGEN logo come from `tools/pages/static/`. Ship the [US Atlas license](../../../tools/pages/static/US-Atlas-LICENSE.txt) beside the map. Coordinate queries use approximate spherical distances in km. “Unfilled hours” selects at least one hour outside both fill and supplemental masks for the chosen channel. It makes no inference about station accuracy.

[Browser tests](artifacts/browser.txt) passed in Chromium on 1440 × 1000 and 390 × 844 touch viewports, including blocked external dependencies, the local file, both network counts, marker colors and shapes, coordinate order, near-overlap selection, keyboard input, restored filters, zoom and list position, missing or invalid release and unknown station. Screenshots are local in `raw/{desktop,mobile}-{default,nearby,chosen}.png`. This view is new. Compared the initial and revised E0 renders, clipped relief at state boundaries, and corrected mobile selection panel sizing. The unchanged local US 2027 reference station index gave byte-identical before and after captures for both viewports.

Independent reviewer snotel_archive_review found that a station link without a release could silently open the current data. The viewer now requires a release on station links and allows the bare landing page. Added separate negative tests for missing release, unsupported release and unknown station. The reviewer confirmed the fix and checked every coverage filter against Q0, map bounds and the lower-48 projection against PROJ within 0.18 m of numerical tolerance. This checks coordinate conversion only. The generalized basemap is unsuitable for survey measurements. Shared repository gates are recorded with Q1.
