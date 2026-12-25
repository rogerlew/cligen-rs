# B3.8 station summary

Status EXECUTED-COMPLETE · 24 December 2026

Continue the B3.8 preview on research/us-2027-b38-promotion at 6507cce.
Main 329953b lacks the stacked notebook. Show the summary directly on
the B3.8 station route. Use the [existing normals](../../specifications/SPEC-US-2027-B6.md#b38-promotion)
without reading observations or changing the model, public data, earlier
station routes or downloads. Keep the previous verified preview intact.

Verify a complete year, partial support, historical retention and an
unresolved station. Check the static builds, browser layouts, keyboard
access, axe, archive hashes and repository gates before switching the
private Tailscale preview on port 8040.

## Reproduce

Use the [promotion build instructions](../20261224-us-2027-b38-promotion/artifacts/replay.md#notebook)
with a fresh work directory, the three verified releases and the browser
environment from that package. Use this package's [staged manifest](artifacts/staged.sha256)
in place of both previous site checksum checks. The staged preview is
self-contained. The reference build with private charts stays on loopback.

```bash
p=docs/work-packages/20261224-us-2027-b38-summary/artifacts
(cd "$w/staged" && sha256sum --check --quiet "$OLDPWD/$p/staged.sha256")
"$py" "$p/verify.py" "$w/staged" "$w/stage/2027.b6.2" | cmp - "$p/verification.json"
"$py" tools/pages/browser.py "$w/public"
```

The [comparison](artifacts/verification.json) uses the B3 scientific
reader against the unpacked release. It checks all estimated slots to
the half-unit rounding tolerance at six decimal places, all masked slots
and every unresolved record. Display units match the agreement selector.
The station summary uses the earlier derived normals in all builds.
Only builds with the verified release add the twelve parameter series.
The old source overlays and local fit diagnostics remain private.

## Verification and disposition

Ran the builds and checks above on forest. Both 48-file builds matched.
The 51-file staged and 2,816-file local builds passed all 2,765 routes.
The B3 reader matched 377,626 estimated values, with 7,286 historical
slots masked and 92 unresolved records excluded. All three release
archives matched the promotion hashes. The larger staged catalog
includes six-decimal parameter values for 2,673 resolved stations.

Chromium 147.0.7727.15 and axe passed all three builds at 1,366 and
390 pixels. Inspected both widths and corrected the January highlight
overlapping tick labels. Verified gap handling and annual eligibility.
The original browser download check was interrupted during restaging.
The complete repeat passed. Four pages tests, Ruff checks and formatting,
actionlint, cargo fmt --check, cargo clippy --all-targets -- -D warnings
and cargo test passed (256 passed, 10 ignored). No production Rust changes.

The operator's tailnet preview now serves only
`~/.local/share/cligen-rs/B38-summary/staged/` on HTTPS port 8040.
Fetched and compared all 51 canonical assets, confirmed the private
route returned 404 and exercised every New Meadows chart and table over
HTTPS on desktop and mobile. The existing port 443 proxy is unchanged.
No public deployment or scientific revision. Keep the promotion branch
unmerged pending parent integration.
