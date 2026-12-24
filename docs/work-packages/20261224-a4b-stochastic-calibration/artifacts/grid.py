"""Fetch native gridMET subsets by role. No cached project weather."""

from datetime import date, timedelta
import json
import sys

from provider import thredds as th
from acquire import BASE, rpc, sha256

KEYS = ["pr(mm)", "tmmn(K)", "tmmx(K)", "srad(Wm-2)", "rmin(%)", "rmax(%)"]


def fetch(site, window, offline=False):
    folder = BASE / "gridmet" / site["id"] / window["role"]
    folder.mkdir(parents=True, exist_ok=True)

    def get(url, *, operation, accept, decode, admission):
        field = operation.split()[1]
        file = folder / (field + ".nc")
        meta = file.with_suffix(".json")
        if not file.exists():
            if offline:
                raise ValueError("missing native input")
            raw = rpc.BulkTransport().request("GET", url, meta, limit=12_000_000)
            file.write_bytes(raw)
        info = json.loads(meta.read_bytes())
        raw = file.read_bytes()
        if info["url"] != url or info["sha256"] != sha256(raw).hexdigest():
            raise ValueError("source identity")
        print(site["id"], field, len(raw), flush=True)
        return decode(raw)

    th.request_point_payload = get
    return th.request_thredds_point(
        site["lon"],
        site["lat"],
        required_series=KEYS,
        start_date=date.fromisoformat(window["start"]),
        end_date=date.fromisoformat(window["end_exclusive"]) - timedelta(days=1),
    )


if __name__ == "__main__":
    phase, role = sys.argv[1:]
    from acquire import select

    sites, window = select(phase, role)
    for s in sites:
        fetch(s, window)
