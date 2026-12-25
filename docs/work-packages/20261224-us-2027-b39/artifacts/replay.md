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
