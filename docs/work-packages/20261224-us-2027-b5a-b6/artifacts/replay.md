# Reproduce the US 2027 notebook and staged snapshots

Use the cligen-rs repository root, assertions enabled, Linux x86-64.
For private steps use the [B5 environment](../../20261224-us-2027-b5/artifacts/replay.md),
SQLite 3.45.1, WEPPpy ef5fa09bcb5f9050331274dc59f9f7b14ed88259 and the
exact [B5 release binary](../../20261224-us-2027-b5/artifacts/build.json).
Keep the executable in target/release/cligen. A different linked binary
cannot stand in for the one named by the receipts. The project adapter
below uses Python's standard library.

## Public site without private inputs

Python 3.12 standard library, no climate download. Use a fresh directory.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
a=docs/work-packages/20261224-us-2027-b5a-b6/artifacts
t=tools/us2027_b6
b=docs/work-packages/20261224-us-2027-b3a-b3b/artifacts
site=$(mktemp -d)
for d in public repeat; do
  python3 -B tools/pages/build.py "$site/$d"
  python3 -B tools/pages/check.py "$site/$d"
done
diff -qr "$site/public" "$site/repeat"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
uvx ruff check "$t" tools/pages
uvx ruff format --check "$t" tools/pages
actionlint .github/workflows/pages.yml
```

Expect identical sites. Open daymet.html, decisions.html or releases.html
from the site root over loopback HTTP. The build consumes derived grid
comparisons, public geography, flags, grades and aggregate errors.
No daily series, fit rows, raw historical values or reserved records.
Daymet JSON holds ordered station keys and seven arrays in display order.
Annual rows give PRISM, gridMET, Daymet, signed gap in mm,
relative gap in percent and absolute pair separation in percent.
Monthly rows contain the three products in station then month order.
Null triples indicate missing paired support. Frequency uses percent of days.

## Scientific reconstruction on the authorized snapshot host

Covers only B3 fit roles and catalog grids. Never run a B1 rebuild or
whole-tree scan. Do not open B5 transfer records. Keep B3-1 and B12-1
read-only. Use the canonical B5-1/inputs manifest to verify original
transport identity. Keep interrupted runs and retry into fresh sibling
directories.

```bash
py=/workdir/wepppy/.venv/bin/python
home="$HOME/.local/share/cligen-rs"
work=$(mktemp -d "$home/B6-replay.XXXXXXXX")
"$py" "$b/preflight.py" | cmp - "$a/preflight.json"
"$py" "$t/revise.py" "$work/science"
"$py" "$t/verify.py" "$work/science"
for name in errors.json science.json; do cmp "$work/science/$name" "$a/$name"; done
"$py" "$t/compare.py" "$work/science" "$work"
for name in revision.csv comparison.json; do cmp "$work/$name" "$a/$name"; done
"$py" "$t/investigate.py" "$work/daymet.json" | cmp - "$a/investigation.json"
cmp "$work/daymet.json" tools/pages/static/daymet.json
"$py" "$t/release.py" "$work/packages" "$work/science"
cmp "$work/packages/releases.json" "$a/releases.json"
export B6_PACKAGES="$work/packages"
"$py" -m unittest discover -s "$t" | cmp - "$a/project.json"
```

Repeat from a fresh work directory. Compare the two science and packages
directories with diff -qr. Expected 1,490 development inputs, 10,920
application inputs, exact [receipt](science.json) matches and 2,673
stations per version. The scope of each snapshot includes only its own
files. Never replace a published version if bytes differ.

## Verify downloads and the full view

```bash
export CHROMIUM="$HOME/.cache/ms-playwright/chromium_headless_shell-1217/chrome-headless-shell-linux64/chrome-headless-shell"
export AXE_JS=/home/workdir/wepppy/wepppy/weppcloud/static-src/node_modules/axe-core/axe.min.js
"$py" tools/pages/build.py "$work/staged" --packages "$work/packages"
"$py" tools/pages/check.py "$work/staged" --packages "$work/packages"
"$py" tools/pages/browser.py "$work/staged"
args=(--packages "$work/packages" --local "$home/B4-1/archive")
"$py" tools/pages/build.py "$work/full" "${args[@]}"
"$py" tools/pages/check.py "$work/full" "${args[@]}"
"$py" tools/pages/browser.py "$work/full" --full
```

Use Playwright 1.58.0 and axe-core. The full site adds the B4-1
private research charts only. B3.2 station links show grades and
dispositions. Never serve the full site outside loopback. A local
preview of the public payload with approved downloads uses
`python3 -m http.server 8046 --bind 127.0.0.1 --directory "$work/staged"`.
Stop with Ctrl+C. Never serve the parent. The preserved build root is
B6-1 under the operator data directory.

## Pin a project and replay after selection changes

After verifying SHA-256 against [releases](releases.json), extract each
trusted archive under its version in PACKAGES. The release builder
already supplies that layout in the work directory.

```bash
pin=$(python3 "$t/project.py" create "$work/packages" "$work/project" \
  2027.b4.1 id106388.par --years 30 --burn 0)
upgrade=$(python3 "$t/project.py" create "$work/packages" "$work/upgrade" \
  2027.b6.1 id106388.par --years 30 --burn 13)
python3 "$t/project.py" replay "$work/upgrade" "$upgrade"
python3 "$t/project.py" replay "$work/project" "$pin"
```

Keep each pin outside its directory along with the platform and trusted
source record. Both commands print the corresponding original relative
station URL. Reopening needs the retained project and the version's
release receipt. Each project holds the exact executable, station, station
document, manifest, database, run settings and output identities. For an
already localized station also supply --localized FILE --recipe TEXTFILE
and repeat --aux FILE in recipe order as needed. Keep private inputs local.
These are explicit continuous faithful runs. The CLI echoes the different
selector when running a station document. The document comparison changes
only that echo before byte comparison. Same-format replay is byte exact.

## Main-only publication

After the dependent changes reach main and the release review clears both
digests, the runner owner must provision an isolated disposable Linux x64
runner with the cligen-pages-isolated label and the two verified .tar.gz
files mounted read-only in /srv/cligen/approved. No other operator files
belong there. Select Actions as the Pages source, restrict the github-pages
environment to main, and set CLIGEN_PAGES_READY=true only once isolation
and cleanup are verified. Dispatch US station notebook on main. A pull
request runs only the hosted build. Before retrying, inspect the deployment
and compare both downloaded hashes and station links against the receipts.
An earlier site can be rebuilt from its original revision and original
staged files. Keep the gate off if prerequisites are missing.

The retained final preview and approval directories are
`$HOME/.local/share/cligen-rs/B6-1/verified/staged` and
`$HOME/.local/share/cligen-rs/B6-1/verified/approved`. To restart the
preview when port 8046 is free, run the following from any directory.

```bash
python3 -B -m http.server 8046 --bind 127.0.0.1 \
  --directory "$HOME/.local/share/cligen-rs/B6-1/verified/staged"
```
