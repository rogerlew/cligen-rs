#!/usr/bin/env bash
# Run at repository root in a new private snapshot. This does not update a prior run.
set -euo pipefail
umask 077
d=$(dirname "$0")
: "${B12:?choose a new snapshot directory}" "${WEPPPY:?provide a WEPPpy checkout}"
py=${PYTHON:-python3}
export PYTHONPATH="$B12:$d" OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
"$py" "$d/calendar_check.py" | cmp - "$d/preflight.json"
mkdir "$B12"
mkdir "$B12"/{us,provider,grid,day,obs,prism,releases}
for f in _bulk_protocol _bulk_transport; do
    git -C "$WEPPPY" show "5cadfcc7e043dbe95c93381aa0b4c00e4d65f077:wepppy/climates/prism/$f.py" > "$B12/provider/$f.py"
done
gh api -H 'Accept: application/octet-stream' repos/rogerlew/cligen-rs/releases/assets/472864208 > "$B12/us.tgz"
echo "f3bf68bb39e65378c1eefc9a956b514fc7cf0fb8e3377e868852f7b3f7b25ab9  $B12/us.tgz" | sha256sum -c -
tar -xzf "$B12/us.tgz" -C "$B12/us"
for f in ghcnd-version.txt ghcnd-stations.txt ghcnd-inventory.txt readme.txt; do
    curl -fsSL --retry 3 "https://www.ncei.noaa.gov/pub/data/ghcn/daily/$f" -o "$B12/$f"
done
for f in MSHR_Enhanced_Table.txt mshr_enhanced.txt.zip; do
    curl -fsSL --retry 3 "https://www.ncei.noaa.gov/access/homr/file/$f" -o "$B12/$f"
done
curl -fsSL --retry 3 https://thredds.northwestknowledge.net/thredds/fileServer/MET/elev/gridmet_elevation.nc -o "$B12/grid_elev.nc"
for f in ppt tmin tmax tdmean vpdmin vpdmax soltotal; do
    curl -fsSL --retry 3 "https://services.nacse.org/prism/data/get/releaseDate/us/800m/$f/19910101/20201231?json=true" -o "$B12/releases/$f.json"
done
"$py" "$d/terrain.py"
for source in obs grid day prism; do
    "$py" "$d/fetch.py" "$source"
done
