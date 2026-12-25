# Rebuilding the updated normals

Run on forest in the repository root. Use the [B3.8 environment](../../20261224-us-2027-b38-promotion/artifacts/replay.md)
with the same pinned binary and three unpacked releases. Set CHROMIUM
and AXE_JS as in that replay. Keep assertions enabled. No GHCN files
are required. The B12-1 access manifest includes grid and original
parameter reads only. To preserve previous receipts, run the commands
with empty output directories and compare the resulting hashes.

## Source acquisition

Use an empty B310-1 on a fresh host. On a host with the original
responses, skip acquisition and use the saved inputs. Reacquiring an
upstream revision is a separate snapshot. Never resubmit an outstanding
PRISM request. Follow the [ticket recovery instructions](../../20261224-us-2027-b1-b2/artifacts/replay.md#fresh-acquisition).
Never copy raw responses, provider tickets or daily arrays into Git.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1
py=/workdir/wepppy/.venv/bin/python
h=$HOME/.local/share/cligen-rs
u=$h/B310-1
t=tools/us2027_b310
a=docs/work-packages/20261224-us-2027-b310/artifacts
"$py" "$t/calendar_window.py" | cmp - "$a/preflight.json"
"$py" -m unittest discover -s "$t"
mkdir -p "$u"/{prism,releases,day,grid,slices}
for source in prism releases day grid; do
    "$py" "$t/acquire.py" "$source"
done
"$py" "$t/solar.py"
```

The original shared request for 2021–2025 failed repeatedly on Daymet
tile 11392. The script separates 2021–2024 from 2025 there. A separate
2025 solar-only retry returned HTTP 500 at each of 15 locations. The
mask applies to that variable and year only. A successful future
recovery changes the inputs and requires a new receipt. The local
solar.json includes response dates, so fresh receipts can differ even
when the masks match.

## Computation

The normalizers use the original gridMET and PRISM readers with the
new tail dates. Compare normalized receipts with this package. The
baseline control writes the grid summaries for the earlier window.
Run it once before either comparison. Reuse the verified control and
normalized arrays on subsequent runs. Do not overwrite prior science
or release directories.

```bash
for source in prism gridmet daymet; do
    "$py" "$t/normalize.py" "$source" | cmp - "$a/$source.json"
done
"$py" "$t/model.py" baseline "$u/control" | cmp - "$a/replay-control.txt"
w=$(mktemp -d "$u/replay.XXXXXXXX")
for n in 1 2; do
    run="$w/run$n"
    mkdir "$run"
    "$py" "$t/model.py" update "$run/science"
    "$py" "$t/grades.py" "$run/science"
    "$py" "$t/export.py" "$run/science" "$run/export"
    "$py" "$t/regions.py" "$run/science" "$run/export" "$run/regional"
    for name in coverage.json revision.csv; do cmp "$run/science/$name" "$a/$name"; done
    for name in inputs.json releases.json; do cmp "$run/export/$name" "$a/$name"; done
    for name in windows.json station_normals.json; do cmp "$run/regional/$name" "$a/$name"; done
done
diff -qr "$w"/run{1,2}
mkdir "$w/stage"
cp -r "$h/B38-promotion/stage"/2027.* "$w/stage/"
cp -r "$w/run1/export"/2027.* "$w/stage/"
"$py" tools/us2027_b38/replay.py "$w/stage" "$w/projects" | cmp - "$a/project.json"
B6_PACKAGES="$w/stage" "$py" -m unittest discover -s tools/us2027_b6 |
    cmp - docs/work-packages/20261224-us-2027-b5a-b6/artifacts/project.json
```

## Notebook

The summary build needs only the repository and standard Python. Only
the staged directory may be served on the private tailnet. Never serve
the workspace root. Keep the separate full view on loopback.

```bash
for name in public repeat; do
    python3 tools/pages/build.py "$w/$name"
    python3 tools/pages/check.py "$w/$name"
done
diff -qr "$w"/{public,repeat}
python3 tools/pages/build.py "$w/staged" --packages "$w/stage"
python3 tools/pages/check.py "$w/staged" --packages "$w/stage"
(cd "$w/staged" && sha256sum --check --quiet "$OLDPWD/$a/staged.sha256")
"$py" "$t/verify.py" "$w/staged" "$w/stage" "$w/run1/science" | cmp - "$a/readback.json"
args=(--packages "$w/stage" --local "$h/B4-1/archive")
"$py" tools/pages/build.py "$w/full" "${args[@]}"
"$py" tools/pages/check.py "$w/full" "${args[@]}"
"$py" tools/pages/browser.py "$w/public"
"$py" tools/pages/browser.py "$w/staged"
"$py" tools/pages/browser.py "$w/full" --full
python3 -m unittest discover -s tools/pages
uvx ruff check tools/pages tools/us2027_b{6,38,310}
uvx ruff format --check tools/pages tools/us2027_b{6,38,310}
actionlint .github/workflows/pages.yml
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
