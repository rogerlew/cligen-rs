"""Acquire the missing gridMET humidity fields in a separate research cache."""

import json
from concurrent.futures import ThreadPoolExecutor

from acquire import OUT, PROOF, WORK, fetch
from calendar_window import preflight

ROOT = OUT / "single-source/dew"
PARENT = WORK / "20261225-us-2027-elevations/artifacts"


def acquire(job):
    fetch.get(job)
    path = job[1]
    info = json.loads(path.with_suffix(".nc.json").read_bytes())
    assert info["status"] == 200, path.name
    print(path.name, info["size"], flush=True)


if __name__ == "__main__":
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    (ROOT / "grid").mkdir(parents=True, exist_ok=True)
    fetch.ROOT = ROOT
    fetch.YEARS = range(2021, 2026)
    jobs = [
        job
        for job in fetch.jobs("grid", [])
        if job[1].name.startswith(("rmin_", "rmax_"))
    ]
    fetch.YEARS = range(1996, 2026)
    fetch.GRID = ("sph",)
    jobs.extend(fetch.jobs("grid", []))
    with ThreadPoolExecutor(3) as pool:
        list(pool.map(acquire, jobs))
