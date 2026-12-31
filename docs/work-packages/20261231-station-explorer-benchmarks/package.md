# Explorer holdouts and performance

Base 8c1a12be on the existing feat/ghcn explorer. This is a view of
existing results. Use aggregate files only. Do not rerun external tools.
No source data, grade, station evidence or model change.

## Fixtures

- [GHCN temperature and dew point](../20261228-thermo-comparison/results.md)
  fixes 615 days at 18 stations. Use both accepted external methods.
- [Solar](../20261228-solar-comparison/results.md) and
  [wind speed](../20261228-wind-comparison/results.md) allow only the
  seven-site solar and 11- and 40-site wind subgroups. Exclude failed
  attempts and unmatched full-panel results. Keep separate timing scopes.
- [SNOTEL temperature](../20261229-snotel-s8-validation/package.md),
  [humidity](../20261229-snotel-humidity-validation/package.md),
  [wind](../20261229-snotel-wind-validation/package.md) and
  [solar](../20261229-snotel-solar-validation/package.md) use the 2022–25
  reserved sites (new_joint for S8, joint otherwise). Use verified
  extrema, positive RH, speed and interval-start energy. No accepted
  external run covers these tests. Keep S4 and ERA5 baselines explicit.
- Omit rainfall where dry hours reward a zero estimate, circular wind
  errors and unpaired measures. Use MAE in physical units and retain
  comparator advantages. Compare the same hidden observations within rows.
- Verify the offline notebook, links, samples, values and timing on
  desktop and mobile. Check the existing station view for regressions.

## Delivery and verification

The [notebook page](../../../tools/station-explorer/benchmarks.html) is
available from every header and from Methods. Batch times use the
successful external receipts and the native times in the linked study
reports. Only the seven-site solar comparison has a recorded native time
for the same group. The other workloads have separate labels. SNOTEL
timings are prediction steps from each full validation replay.

Rendered the reader pages locally, updated the index header and verified
every asset hash in the local site manifest. The catalog, record digest,
station files, grades and model evidence are unchanged. No external run,
deployment or archive rebuild. Author verification for this view of
existing results passed on Chromium 149 at widths 390 and 1440.

Use the [E2 prerequisites](../20261231-station-explorer-e2/package.md#reproduce)
for a clean build with the normal reader pipeline.

```sh
node tools/station-explorer/build.cjs
node tools/station-explorer/verify.cjs
node tools/station-explorer/verify-records.cjs
```

Both verification commands passed locally. The [benchmark checks](../../../tools/station-explorer/verify-benchmarks.cjs)
compare all 12 error rows to the study files, check the five successful
external timings and displayed native times, verify the JOSS and GitHub
destinations and check table widths. Station regression checks included
15 hourly cases and 323 source and download rows. Matched screenshots of
the initial directory, Methods and About viewports had identical pixels
below the shared header. Prettier and git diff checks passed.
