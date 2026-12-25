"""Check the five new grid years against the existing audited station cells."""

import csv
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from io import BytesIO

import numpy as np
from acquire import AUDIT, BASE, OUT, PROOF, fetch
from calendar_window import DATES, DAYMET, preflight

# isort: split
import grid
import prism
from provider._bulk_protocol import parse_release, snap

TAIL = [day for day in DATES if day.year >= 2021]
YEARS = range(2021, 2026)
FIELDS = ("p", "low", "high", "solar")
assert len(TAIL) == 1826


def daymet(rows, support, data):
    solar = json.loads((OUT / "solar.json").read_bytes())
    receipts = {"solar.json": fetch.digest(OUT / "solar.json")}
    assert len(solar) == 15 and all(r["status"] == 500 for r in solar.values())
    for i, r in enumerate(rows):
        if r["par"].startswith("pi"):
            continue
        key = f"{r['latitude']}_{r['longitude']}.csv"
        path = OUT / "day" / key
        old = BASE / "day" / key
        assert fetch.digest(old) == support[i]["sha256"]

        def read(file):
            meta = json.loads(file.with_suffix(".csv.json").read_bytes())
            sha = fetch.digest(file)
            assert sha == meta["sha256"]
            receipts[file.name] = sha
            return meta["status"], file.read_bytes()

        if support[i]["status"] != "sampled":
            code, body = read(path)
            assert code == 400 and b"Daymet Tile was not found" in body
            continue
        with old.open("rb") as f:
            header = [next(f).rstrip() for _ in range(7)]

        def parse(file, header, skip_solar=False):
            code, body = read(file)
            labels = list(header)
            if skip_solar:
                labels[-1] = labels[-1].replace(b"srad (W/m^2),", b"")
            assert code == 200 and body.splitlines()[:7] == labels, file.name
            x = np.loadtxt(BytesIO(body), skiprows=7, delimiter=",")
            assert np.isfinite(x).all() and not (x == -9999).any()
            return x

        if key in solar:
            assert b"Tile: 11392" in header
            early = parse(path.with_suffix(".2021-24.csv"), header)
            last = parse(path.with_suffix(".2025.csv"), header, True)
            a = np.vstack((early, np.insert(last, 4, np.nan, axis=1)))
        else:
            a = parse(path, header)
        assert np.array_equal(a[:, 0], np.repeat(list(YEARS), 365))
        assert np.array_equal(a[:, 1], np.tile(np.arange(1, 366), 5))
        assert ((a[:, 2] >= 0) & (a[:, 2] <= 86400)).all()
        data[i][:, DAYMET[-len(TAIL) :]] = np.array(
            [a[:, 3], a[:, 6], a[:, 5], a[:, 4] * a[:, 2] / 1e6]
        )
    return receipts


def gridmet(rows, support, data):
    assert (
        fetch.digest(BASE / "grid_elev.nc")
        == "b5fbe528d3503b39a3fad427d0d9778e7051d9b050a1bc3e7e099f9c3847ddc4"
    )
    axes = grid.geometry(rows)
    _, _, x, y, _, inside = axes
    assert all(
        (s["cell"] == f"r{y[i]}c{x[i]}" if inside[i] else s["status"] != "sampled")
        for i, s in enumerate(support)
    )
    # Run the original extractor against the extension only in this process.
    grid.DATES = TAIL
    grid.ROOT = OUT
    jobs = [(yr, v, axes) for yr in YEARS for v in fetch.GRID[:4]]
    with ProcessPoolExecutor(3) as pool:
        records = list(pool.map(grid.extract, jobs))
    for r, (yr, v, _) in zip(records, jobs, strict=True):
        ar = np.load(OUT / "slices" / (v + "_" + str(yr) + ".npy"))
        if r["permanent"] != "":
            stop = int(r["permanent"])
            assert 0 < stop <= ar.shape[1]
            ar[:, stop:] = np.nan
        data[:, fetch.GRID.index(v), [d.year == yr for d in TAIL]] = ar
    return {
        r["file"]: {k: str(v) for k, v in r.items() if k != "file"} for r in records
    }


def prism_data(rows, support, data):
    receipts = {}
    for field in prism.FIELDS:
        path = OUT / "releases" / (field + ".json")
        parse_release(path.read_bytes(), field, TAIL[0], TAIL[-1])
        receipts[path.name] = fetch.digest(path)
    prism.DATES = TAIL
    mapping = {}
    for i, r in enumerate(rows):
        if fetch.conus(r):
            c = snap(r["longitude"], r["latitude"])
            assert c.id == support[i]["cell"]
            mapping.setdefault(c, []).append(i)
    cells = sorted(mapping, key=lambda c: c.id)
    for yr in YEARS:
        for start in range(0, len(cells), 500):
            chunk = cells[start : start + 500]
            job = OUT / "prism" / f"{yr}-{start}"
            z, values, receipt = prism.batch(job, yr, chunk)
            receipts[job.name] = receipt["sha256"]
            for j, c in enumerate(chunk):
                for i in mapping[c]:
                    assert z[j] == float(support[i]["elevation_m"])
                    data[i][:, [d.year == yr for d in TAIL]] = values[j, :5]
    return receipts


def run(source):
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    rows = fetch.catalog()
    with (AUDIT / (source + "_support.csv")).open() as f:
        support = list(csv.DictReader(f))
    assert [r["par"] for r in rows] == [s["par"] for s in support]
    names = FIELDS + (("td",) if source == "prism" else ())
    data = np.full((len(rows), len(names), len(TAIL)), np.nan)
    files = {"prism": prism_data, "daymet": daymet, "gridmet": gridmet}[source](
        rows, support, data
    )
    inverted = data[:, 1] > data[:, 2]
    for j in (1, 2):
        data[:, j][inverted] = np.nan
    for j in (0, 3):
        data[:, j][data[:, j] < 0] = np.nan
    active = np.array([s["status"] == "sampled" for s in support])
    assert np.array_equal(np.isfinite(data).any(axis=(1, 2)), active)
    path = OUT / (source + ".npy")
    np.save(path, data)
    manifest = json.dumps(files, sort_keys=True, indent=2) + "\n"
    (OUT / (source + ".json")).write_text(manifest)
    result = {
        "source": source,
        "inputs": len(files),
        "input_manifest": fetch.digest(OUT / (source + ".json")),
        "sha256": fetch.digest(path),
        "sites": int(active.sum()),
        "inversions": int(inverted.sum()),
        "valid_days": {
            n: int(np.isfinite(data[:, j]).sum()) for j, n in enumerate(names)
        },
    }
    if source == "gridmet":
        result["permanent_cutoffs"] = {
            k: v["permanent"] for k, v in files.items() if v["permanent"]
        }
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    run(sys.argv[1])
