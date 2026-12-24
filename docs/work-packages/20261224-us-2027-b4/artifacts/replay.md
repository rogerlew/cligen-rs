# Preview and reproduce B4

The verified build lives under `$HOME/.local/share/cligen-rs/B4-1`.
Use a loopback server with the site directory as its only root.
Never serve the parent, database or operator data directory.

```bash
root="$HOME/.local/share/cligen-rs/B4-1"
python3 -m http.server 8040 --bind 127.0.0.1 --directory "$root/site"
```

Open the [full station index](http://127.0.0.1:8040/) or
[New Meadows](http://127.0.0.1:8040/stations/?collection=us-2027&version=2027.b4.1&station=id106388.par).
Use Ctrl+C to stop. Change the last argument to `"$root/public"` for
the summary-only view. Web Crypto requires loopback or HTTPS. No
server process, network tile provider or hosted runtime is required
during a build. No deployment is configured.

## Portable summary build

Run from a clean checkout at the B4 revision. Like
[Forest's Pages pipeline](https://github.com/wepp-in-the-woods/wepp-forest-rs/blob/608854993029a02686af38d1c833045be8575bef/.github/workflows/pages.yml),
the build and check accept a fresh output directory, use relative links
and support repository subpaths. Keep these steps independent of any
future publish job. Python 3.12 standard library suffices for this pair.

```bash
work=$(mktemp -d)
python3 -B tools/pages/build.py "$work/_site"
python3 -B tools/pages/check.py "$work/_site"
```

The nine allowed files contain the static application, map and license,
two route entry points, .nojekyll and an index with approved metadata,
frozen boundaries, B3 warnings, categorical grades and national summaries.
The national mean diagnostics suppress groups below ten comparisons.
The safe build never opens the private archive. Do not copy private
JSON or the local index into the output. The map uses
[US Atlas 3.0.1](https://cdn.jsdelivr.net/npm/us-atlas@3.0.1/states-10m.json)
with the [included license](../../../../tools/pages/static/US-Atlas-LICENSE.txt).
The unmodified topology has SHA-256
`d76b391ccfa8bff601d51e3e3da5d43a89fa46cd5caca72ce731b383be5596d0`.

## Private reconstruction

Use Linux x86-64, CPython 3.12.3 with assertions, DuckDB 1.1.1, PyArrow
16.1.0, NumPy 1.26.0 and orjson 3.11.5. Install dependencies in an
isolated environment or use the existing operator interpreter. Preserve
the four [B3 catalog inputs](../../20261224-us-2027-b3a-b3b/artifacts/replay.md)
read-only at `$HOME/.local/share/cligen-rs/B3-1/catalog`. Never run a
B3 rebuild, inspect fit comparisons or scan B12-1 for this package.

```bash
set -eo pipefail
umask 077
py=/workdir/wepppy/.venv/bin/python
d=docs/work-packages/20261224-us-2027-b4/artifacts
scratch=$(mktemp -d "$HOME/.local/share/cligen-rs/B4-replay.XXXXXXXX")
"$py" -B "$d/preflight.py" | cmp - "$d/preflight.json"
"$py" -B tools/pages/test_policy.py
for build in a b; do
    "$py" -B tools/pages/archive.py "$scratch/$build"
    "$py" -B tools/pages/verify_archive.py "$scratch/$build" | cmp - "$d/verification.json"
done
"$py" -B tools/pages/compare.py "$scratch/a" "$scratch/b"
"$py" -B tools/pages/build.py "$scratch/site" --local "$scratch/a"
"$py" -B tools/pages/check.py "$scratch/site" --local "$scratch/a"
"$py" -B tools/pages/build.py "$scratch/public"
"$py" -B tools/pages/check.py "$scratch/public"
```

Budget about 2 GB of scratch space plus memory for the table comparisons.
Expect 16 identical base tables, 2,765 exact routes and 398,160 matched
primary records. DuckDB container hashes may differ. For exact file
identity use the archive's adjacent identity.json and the verified
original bytes. For rebuild equivalence compare readback, input digests,
version, all per-station SHA-256 values and report bytes. To repeat a
static build, target a fresh directory using the **same** archive and
compare with diff -qr. Never overwrite a version. A failed build without
identity.json is incomplete. Restart in a new directory and remove only
your own disposable scratch after checking. The original archive and
both verified exports remain under B4-1.

## Browser and repository gates

The browser harness serves only the chosen site at a loopback subpath,
suppresses access logs, checks desktop and touch interactions and injects
the local axe library during testing only. Use Playwright 1.58.0.
Override these operator paths if needed.

```bash
export CHROMIUM="$HOME/.cache/ms-playwright/chromium_headless_shell-1217/chrome-headless-shell-linux64/chrome-headless-shell"
export AXE_JS=/home/workdir/wepppy/wepppy/weppcloud/static-src/node_modules/axe-core/axe.min.js
"$py" -B tools/pages/browser.py "$scratch/public"
"$py" -B tools/pages/browser.py "$scratch/site" --full
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Archive lookup

Use archive/stations.duckdb read-only. The detached identity.json
binds physical bytes and the ordered station digest list. The identity
and sources tables identify the reference and input manifest. Join
stations, metadata, station_grades and station_documents by exact par.
The fields, history_fields and header_fields tables name comparison
units, file units and slot axes. Each grid has a support table. Read
details for every B3 column including ungraded sensitivity runs. The
candidate view limits the population. The primary_slots view adds
agreement grades and resolves E values in comparable units.

Each private b4-research-1 payload contains identity, par, header
(original digest, disposition, reason, records 1–3 and 83), history
(records 4–82 in order), grids (PRISM, gridMET, Daymet), columns and
slots. Zip each slot with columns. Order is parameter record then month.
Preserve these bytes with the selected archive. Documents include both
passes and U reasons. They cannot be passed to the operational station
parser as legacy adapter output. B6 owns generator-compatible exports.
