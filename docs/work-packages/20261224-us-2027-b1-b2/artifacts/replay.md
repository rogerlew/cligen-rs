# Reproduce the audit

Run from a clean checkout of rogerlew/cligen-rs at the package revision.
Use Linux x86-64, CPython 3.12.3 with assertions enabled, NumPy 1.26.0,
pandas 2.2.2, SciPy 1.13.1, netCDF4 1.7.3, PyArrow 16.1.0, pyproj
3.7.1, rasterio 1.3.10 (GDAL 3.8.4) and requests 2.32.4. Require Git,
Bash, curl, tar, gh and sha256sum for acquisition. Use the repository
Rust toolchain for the final gates.

## Public receipts

The following commands require only the repository and Python with NumPy
and SciPy for the verifier. The synthetic tests use the full environment.

```bash
d=docs/work-packages/20261224-us-2027-b1-b2/artifacts
python3 "$d/calendar_check.py" | cmp - "$d/preflight.json"
B12=/nonexistent python3 "$d/test_evidence.py"
python3 "$d/verify.py" | cmp - "$d/verification.json"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The public check recomputes geographic separation, role leakage, mask
and series accounting. Full numerical replay requires the private inputs.
Keep the original responses and downloaded grids outside Git. Do not
publish request tickets, temporary download links or daily station records.

## Snapshot replay

The operator snapshot is B12-1 under the cligen-rs user data directory.
Set B12 to an absolute **scratch copy** of that snapshot, including
the provider modules. Use separate scratch paths for concurrent runs.
The scripts overwrite derived tables inside this checkout and scratch
directory. They never change the payloads. Use the corrected WEPPpy
ned1/2024/.vrt and the 202402 PRISM normal station lists and metadata.
NED_VRT defaults to /wc1/geodata/ned1/2024/.vrt and PRISM_NORMALS
to /home/geodata/prism/202402. Offline replay uses the archived windows,
so the VRT file is needed for its digest only. Keep these source trees
read-only. For the four-plane geometry check DAYMET_NA defaults to
/wc1/geodata/daymet/v4/prcp/daymet_v4_daily_na_prcp_1991.nc.
Use the pinned provider routines from WEPPpy revision
5cadfcc7e043dbe95c93381aa0b4c00e4d65f077, as in acquire.sh.

```bash
export PYTHON=/workdir/wepppy/.venv/bin/python
export B12=$(mktemp -d)
archive="$HOME/.local/share/cligen-rs/B12-1"
cp -a "$archive"/{provider,us,us.tgz,ned,day,grid,obs,prism,releases} "$B12/"
cp -a "$archive"/{ghcnd-*.txt,readme.txt,grid_elev.nc,mshr_enhanced.txt.zip,MSHR_Enhanced_Table.txt} "$B12/"
bash "$d/replay.sh"
```

Require identical public receipts. Each source's support table binds
individual response bytes or points to the annual files. The private
normalized products live in normalized/SOURCE/PAR[-GHCN].parquet and the
corresponding .monthly.parquet files. The logical daily mask hashes and
period bitmaps are independent of Parquet encoding. Local scratch copies
are disposable after comparison. Allow about 50 GB per full working copy.

Two separate reconstructions from the same archived inputs produced
identical public CSV and JSON receipts and identical bytes for 21,842
daily and monthly Parquet files. With the pinned writer versions, check
the private manifest using GNU tools in the scratch snapshot.

```bash
(
  set -eo pipefail
  cd "$B12"
  find normalized -type f -name '*.parquet' -print0 | LC_ALL=C sort -z |
    xargs -0 sha256sum > normalized.sha256
  echo '1a1b11ea8330158811c3b61ec670d46b9c52af17b5bc7042f791539449c91e70  normalized.sha256' | sha256sum -c -
)
```

## Fresh acquisition

A new fetch can change NOAA histories and values, VRT tiles and provider
revisions. Give it a new identity. In a disposable checkout with B12 set
to a nonexistent path under an existing private directory, set WEPPPY to
a checkout containing the pinned commit and run `bash "$d/acquire.sh"`.
Then run `bash "$d/replay.sh"` and inspect the expected snapshot differences.
The acquisition script consolidates the original run's separate COOP,
WBAN and reverse alias requests into one pass over all linked IDs. One
historical-only WBAN ID is retained in the acquisition archive but has
no overlap and is excluded from the station series selection.

For interrupted fetches keep the same environment, set PYTHONPATH to
"$B12:$d" and resume the individual terrain.py or fetch.py command from
acquire.sh. Completed weather responses are checked by digest. A PRISM
directory with a submission but no CSV stops automatic submission.
Inspect the saved request and poll receipts privately. Retrieve an
existing completed result via the same transport or wait for confirmed
expiry/failure, archive that attempt outside the active job path and
resume. Never resubmit an outstanding ticket. For a broken partial
download preserve the original and use a new snapshot if its identity
cannot be established. The bulk queue is sequential, up to 500 native
cells and one year per request.
