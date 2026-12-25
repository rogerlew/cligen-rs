# Introduce the notebook and give the guide a permanent address

Status EXECUTED-COMPLETE · 25 December 2026

Provide a short About page covering purpose, audience and the role of
station files. Put selection and grade interpretation in a standalone
guide. Link to supporting evidence at its point of use. Keep the
existing decision log, the original study periods and release status.
No separate limitations page. Use one shared outer width and spacing
for header and main content, with shorter lines for running text.
Preserve map, charts, data, grades and controls. Compare the prior
private preview and the new build at 1366 and 390 pixels.

## Where the material lives

- [About](../../../tools/pages/static/about.html) introduces the purpose of the
  station files, the 1996–2025 window and the open science notebook.
- [Guide](../../../tools/pages/static/guide.htm) covers terrain, sensitivity
  to station choice, season, grades and the existing worked examples.
  The static page retains the detailed methods, links and map attribution.
  Old explorer bookmarks replace the hash route with the dedicated page.
- [Regions](../../../tools/pages/static/regions.html) already explains which
  stations enter regional means. [Observations](../../../tools/pages/static/observations.html)
  explains the limits of gauge comparisons and links to the independence study.
- [Versions](../../../tools/pages/static/releases.html) relates station files
  to generated sequences, record coverage, sparse rainfall, the retained
  storm inputs and the 30-year precipitation check. The existing decision
  log records acceptance of the departure and deferral of storm work.
- [Dew point](../../../tools/pages/static/dewpoint.html) distinguishes daily
  humidity estimates from the experimental conditioned sampler. Preserve
  the [physical qualification hold](../20261224-a4d-stochastic-evaluation/artifacts/results.md).

## Layout and verification

The explorer's responsive wrapper now sets the outer width for every page.
Limit prose to 52 rem while allowing plots and tables to use the full width.
The header and main region share the same left and right edges. Only the
navigation gap needed tightening at small desktop widths.

- Compared 18 previous views and 19 updated views at each width with the
  same release and New Meadows selection. At 1366 px, previous left margins
  ranged from 48 to 278 px. All now measure 48 px with 38 px of top padding.
  At 390 px, all pages use 16 px margins and 26 px of top padding. Values
  rounded to whole pixels. The map and station list together and the
  complete station main region matched their previous screenshots exactly.
- Checked 384 local links to files and named sections in the private build,
  including navigation between About, Guide and Observations with scripting
  disabled. Checked header wrapping from 320 through 1920 px. The badge
  initially wrapped near 1100 px. Rechecked after adjusting the gap.
- From the repository root, run the standard public build and comparison
  checks in the [workflow](../../../.github/workflows/pages.yml) and the
  [private replay](../20261225-us-2027-disagreement-whiskers/package.md#replay).
  Public output repeated exactly. The build checks passed for 56 public
  and 2,737 private assets and 2,765 station routes per build. Verified
  catalog, comparisons, downloads and study data against the prior preview.
- Passed Node syntax, Ruff, six notebook unit tests, cargo fmt --check,
  cargo clippy --all-targets -- -D warnings and cargo test (256 passed,
  10 ignored). No Rust changes.
- Playwright and axe passed on both builds and widths, including keyboard
  navigation, old Guide bookmarks, expanded methods and direct links from
  observations. Ran the browser suite by viewport. An interrupted first
  public run was superseded by complete runs on the final build.
- The first HTTPS comparison captured Daymet before its asynchronous data
  arrived. The preview automatically rolled back. Wait for network idle on
  both builds before comparing screenshots. No application change required.
  On repeat, all 38 private HTTPS viewport screenshots matched the staged
  build exactly. Verified both new pages byte for byte over HTTPS.
  Public hosting, station selection and production defaults are unchanged.

## About follow-up

Added two paragraphs on station checks, monthly estimates and retained
2015 inputs. The 60 mm example is illustrative. Repeated the public build,
checked both builds and ran the six notebook tests. Only about.html changed
in the preview. Compared About and Guide at 1366 and 390 px before and
after the edit. Guide was unchanged. Both pages matched over HTTPS and
the About accessibility checks passed at both widths.
