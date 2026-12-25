# Distinguish station releases from models

Status EXECUTED-COMPLETE · 25 December 2026

Add a three-column summary at the top of Versions and replay. Check all
eight release and model pairs against releases.json, latest first. Keep the
existing weights, downloads, station estimates, grades and styling elsewhere
intact. No daily observations are involved. Verify desktop and mobile
before and after, the site builds and the repository gates. This small
presentation change uses author verification.

## Verification

Ran on integration/us-2027-research from 5866257. The notebook builder
reads model names and revision order from the existing download metadata.
The principal change for each release summarizes its decision record.

- Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` (256 passed, 10 ignored). All six tests passed with
  `python3 -B -m unittest discover -s tools/pages`.
- Ran tools/pages/build.py and tools/pages/check.py on the public and
  review builds using the [existing staging instructions](../20261225-us-2027-dew-point/artifacts/replay.md).
  The public rebuild was identical. Comparing each output to its previous
  tree with `diff -qr --exclude=releases.html` found no other changes.
- Captured Chromium before and after views at widths 1440, 390 and 320.
  Checked the three headings, all eight pairs against releases.json in
  descending revision order, nonempty change text and no overflow.
  The existing browser.audit accessibility checks passed. The navigation
  and weights screenshots matched after aligning the weights table to
  a whole pixel to account for its changed vertical offset.
- Updated only releases.html on the existing tailnet preview. The HTTPS
  response matched the verified review file and passed the same checks.
