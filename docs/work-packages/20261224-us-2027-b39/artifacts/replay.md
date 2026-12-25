# Reproduce the input inventory screen

From the repository root use the [B1/B2 environment](../../20261224-us-2027-b1-b2/artifacts/replay.md)
with Beautiful Soup 4.10.0 and assertions enabled. The first check uses
only Python and the repository. Tests use the scientific environment.

```bash
set -eo pipefail
umask 077
export PYTHONDONTWRITEBYTECODE=1
py=/workdir/wepppy/.venv/bin/python
a=docs/work-packages/20261224-us-2027-b39/artifacts
python3 "$a/verify.py"
"$py" "$a/test_screen.py"
uvx ruff check "$a"
uvx ruff format --check "$a"
```

The [retriever](acquire.sh) downloads public provider archives into a
private directory. Use the retained copy on forest. For a fresh replay
set work to an empty directory and run `bash "$a/acquire.sh" "$work"`
once, respecting [PRISM download limits](https://prism.oregonstate.edu/documents/PRISM_downloads_web_service.pdf).
Keep ZIPs private. Only the station and information members are read.
The B12-1 inputs are ghcnd-inventory.txt and grid_elev.nc for coordinates
only. The normals directory holds the twelve pinned February 2024 M4
precipitation inventories. No gauge data files are needed.

```bash
h="$HOME/.local/share/cligen-rs"
work="$h/B39-1"
(cd "$work" && sha256sum --check "$OLDPWD/$a/metadata.sha256")
"$py" "$a/screen.py" "$work" "$h/B12-1" /home/geodata/prism/202402/ppt | cmp - "$a/screen.json"
python3 "$a/verify.py" "$work" | cmp - "$a/dated.json"
```

The receipts in screen.json pin roster and run metadata bytes. Inspect
any revised page or archive before treating it as the same evidence.
Masks run left to right in sample date or January–December order.
Each bit indicates at least one exact network and ID match. Keys
norm81 and norm91 refer to separate 30-year normal inventories.
Coordinates are longitude, latitude. Cells are zero-based row, column.
The rectangular prefilter for large source inventories leaves at least
40 km around each Riesel point. All closest points are inside that bound.
Distances use the B1/B2 sphere. Counts in dated.json require the additional
date and location checks. No station values are included in these files.

## Site and gates

Use the [B6 browser environment](../../20261224-us-2027-b5a-b6/artifacts/replay.md#verify-downloads-and-the-full-view)
including CHROMIUM and AXE_JS. The staged site uses only the approved
archives. Keep the full test on loopback because it adds private B4 charts.

```bash
umask 077
h="$HOME/.local/share/cligen-rs"
v=$(mktemp -d)
approved="$h/B6-1/verified/approved"
for name in public repeat; do
  python3 tools/pages/build.py "$v/$name"
  python3 tools/pages/check.py "$v/$name"
done
diff -qr "$v"/{public,repeat}
python3 tools/pages/build.py "$v/staged" --packages "$approved"
python3 tools/pages/check.py "$v/staged" --packages "$approved"
"$py" tools/pages/browser.py "$v/staged"
diff -qr "$h/B38-1/verified/staged/stations" "$v/staged/stations"
for file in 2027.b4.1.tar.gz 2027.b6.1.tar.gz catalog.json releases.json app.js comparison.json errors.json daymet.json monthly.json by_month.json frequency.json onset.json joint.json contrast.json; do
  cmp "$v/staged/$file" "$h/B38-1/verified/staged/$file"
done
(cd "$v/staged" && sha256sum --check "$OLDPWD/$a/staged.sha256")
(cd "$v/staged" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) |
  sha256sum | cmp - "$a/staged-tree.sha256"
args=(--packages "$approved" --local "$h/B4-1/archive")
"$py" tools/pages/build.py "$v/full" "${args[@]}"
"$py" tools/pages/check.py "$v/full" "${args[@]}"
"$py" tools/pages/browser.py "$v/full" --full
uvx ruff check tools/pages
uvx ruff format --check tools/pages
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The staged preview on forest is
`~/.local/share/cligen-rs/B39-1/verified/staged/`.
Serve only this directory. Open independence.html and decisions.html#d16
through the local HTTP server.
