"""Check a reversal independently through the public single-day subset."""

import json
from acquire import BASE, rpc
from provider.thredds import _read_subset

folder = BASE / "gridmet/mt-wilson-ca/fit"
for field in ("tmmn", "tmmx"):
    url = json.loads((folder / (field + ".json")).read_bytes())["url"]
    url = url.replace("1981-01-01", "2010-01-19").replace("2010-12-31", "2010-01-19")
    path = folder / ("single-" + field + ".nc")
    if not path.exists():
        path.write_bytes(
            rpc.BulkTransport().request(
                "GET", url, path.with_suffix(".json"), limit=1000000
            )
        )
    variable = "daily_" + ("minimum" if field == "tmmn" else "maximum") + "_temperature"
    print(field, _read_subset(path, variable, "K", -118.07, 34.23, ["2010-01-19"]))
