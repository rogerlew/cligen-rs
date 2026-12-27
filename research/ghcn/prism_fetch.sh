#!/bin/sh
# Extract the pinned WEPPpy transport locally, as in the B1/B2 grid audit.
set -eu
: "${WEPPPY:?Set WEPPPY to a local WEPPpy checkout}"
pin=d90a2f86e300ff338c035e2aa8805fabe2f6c014
folder=docs/work-packages/20261226-ghcn/raw/prism
mkdir -p "$folder"
provider=$(mktemp -d "$folder/client.XXXXXXXX")
trap 'rm -rf "$provider"' EXIT
mkdir "$provider/provider"
for file in _bulk_protocol _bulk_transport; do
    git -C "$WEPPPY" show "$pin:wepppy/climates/prism/$file.py" > "$provider/provider/$file.py"
done
PYTHONPATH="$provider" python - "$folder" <<'PY'
from datetime import date
from pathlib import Path
import sys

from provider import _bulk_transport as rpc
from provider._bulk_protocol import snap
from research.ghcn.prism import CELL, predictors

cell = snap(-117.5264, 47.4175)
if cell.id != CELL:
    raise ValueError("unexpected Spokane grid cell")
job = Path(sys.argv[1]) / CELL
if not job.exists():
    job.mkdir()
    rpc.VARIABLES = ("ppt", "tmin", "tmax")
    data = rpc.BulkTransport().extract(
        [cell], date(2019, 1, 1), date(2022, 1, 1), job
    )
    (job / "data.csv").write_bytes(data)
print(predictors(job)[1])
PY
