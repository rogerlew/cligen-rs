"""Fresh role-separated daily extracts. Retain raw responses only in the private study directory."""

from datetime import date
from pathlib import Path
import json
import sys
from hashlib import sha256
from provider import _bulk_transport as rpc
from provider._bulk_protocol import snap, parse_release, RELEASE_ROOT

HERE = Path(__file__).resolve().parent
PILOT = json.loads((HERE / "pilot.json").read_bytes())
BASE = Path("target/study")
FIELDS = ("ppt", "tmin", "tmax", "tdmean", "vpdmin", "vpdmax", "soltotal")
rpc.VARIABLES = FIELDS


def prism(sites, year, root):
    cells = [snap(s["lon"], s["lat"]) for s in sites]
    start, end = date(year, 1, 1), date(year, 12, 31)
    job = root / str(year)
    job.mkdir(parents=True, exist_ok=True)
    file = job / "data.csv"
    if file.exists():
        if (
            sha256(file.read_bytes()).hexdigest()
            != json.loads((job / "download.json").read_bytes())["sha256"]
        ):
            raise ValueError("corrupt job")
        return
    source = rpc.BulkTransport(poll_seconds=2)
    data = source.extract(cells, start, end, job)
    file.write_bytes(data)
    print(year, len(data), flush=True)


def select(phase, role):
    if phase not in ("dev", "fish") or role not in ("0", "1"):
        raise ValueError("unknown phase")
    for condition, gate in [
        (phase == "fish", "dev-comparison"),
        (role == "1", phase + "-seal"),
    ]:
        if condition and not (HERE / (gate + ".json")).is_file():
            raise ValueError("closed partition")
    sites = PILOT["sites"][:2] if phase == "dev" else PILOT["sites"][2:]
    return sites, PILOT["windows"][int(role)]


def inventory(root, window):
    from datetime import timedelta

    start = date.fromisoformat(window["start"])
    end = date.fromisoformat(window["end_exclusive"]) - timedelta(days=1)
    root.mkdir(exist_ok=True, parents=True)
    for variable in FIELDS:
        file = root / (variable + ".raw")
        url = f"{RELEASE_ROOT}/{variable}/{start:%Y%m%d}/{end:%Y%m%d}?json=true"
        if not file.exists():
            raw = rpc.BulkTransport().request(
                "GET", url, file.with_suffix(".json"), limit=8000000
            )
            file.write_bytes(raw)
        info = json.loads(file.with_suffix(".json").read_bytes())
        raw = file.read_bytes()
        if info["url"] != url or info["sha256"] != sha256(raw).hexdigest():
            raise ValueError("release identity")
        print(variable, len(parse_release(raw, variable, start, end)), flush=True)


if __name__ == "__main__":
    if not sys.argv[1:]:
        prism(PILOT["sites"][:1], 1984, BASE / "sample")
    else:
        phase, role = sys.argv[1:]
        sites, window = select(phase, role)
        folder = BASE / "prism" / phase / window["role"]
        inventory(folder, window)
        for year in range(int(window["start"][:4]), int(window["end_exclusive"][:4])):
            prism(sites, year, folder)
