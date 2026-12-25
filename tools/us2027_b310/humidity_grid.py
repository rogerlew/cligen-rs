"""Decode the full gridMET series, including vintage labels, at reviewed cells."""

import csv
import json
from concurrent.futures import ProcessPoolExecutor

import model as m
from acquire import AUDIT, BASE, OUT, PROOF, fetch
from calendar_window import DATES, preflight
from humidity_inputs import PARENT, ROOT

# isort: split
import grid
from inputs import selector


def rows():
    stations = selector("stations.csv")
    locations = json.loads((PARENT / "locations.json").read_bytes())
    return [r | locations.get(k, {}) for k, r in stations.items()]


def run():
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    assert (
        m.sha(BASE / "grid_elev.nc")
        == json.loads((AUDIT / "sources.json").read_bytes())["grid_elev.nc"]
    )
    stations = rows()
    for r in stations:
        for key in ("latitude", "longitude"):
            r[key] = float(r[key])
    axes = grid.geometry(stations)
    _, _, x, y, _, inside = axes
    prior = selector("gridmet_support.csv")
    for i, r in enumerate(stations):
        before = prior[r["par"]]
        assert inside[i] == (before["status"] == "sampled")
        if inside[i]:
            cell = r["grids"]["gridmet"]["cell"] if "grids" in r else before["cell"]
            assert cell == f"r{y[i]}c{x[i]}"
    with (AUDIT / "grid_files.csv").open() as f:
        pins = {r["file"]: r for r in csv.DictReader(f)}
    assert (
        m.sha(OUT / "gridmet.json")
        == json.loads((PROOF / "gridmet.json").read_bytes())["input_manifest"]
    )
    pins.update(json.loads((OUT / "gridmet.json").read_bytes()))
    grid.ROOT = ROOT
    grid.DATES = DATES
    grid.GRID = fetch.GRID + ("sph",)
    grid.NAMES += ("specific_humidity",)
    grid.UNITS += ("kg/kg",)
    (ROOT / "slices").mkdir(exist_ok=True)
    jobs = []
    for y in range(1996, 2026):
        for var in grid.GRID:
            name = f"{var}_{y}.nc"
            if name in pins:
                parent = BASE if y <= 2020 else OUT
                src = parent / "grid" / name
                for raw in (src, src.with_suffix(".nc.json")):
                    target = ROOT / "grid" / raw.name
                    if not target.exists():
                        target.symlink_to(raw)
                    assert target.samefile(raw)
                assert (
                    json.loads(src.with_suffix(".nc.json").read_bytes())["sha256"]
                    == pins[name]["sha256"]
                )
            jobs.append((y, var, axes))
    manifest = {}
    with ProcessPoolExecutor(5) as pool:
        for rec in pool.map(grid.extract, jobs):
            name = rec.pop("file")
            rec["slice_sha256"] = m.sha(ROOT / "slices" / name.replace(".nc", ".npy"))
            manifest[name] = {k: str(v) for k, v in rec.items()}
            print(name, flush=True)
    (ROOT / "grid.json").write_text(
        json.dumps(manifest, sort_keys=True, indent=2) + "\n"
    )


if __name__ == "__main__":
    run()
