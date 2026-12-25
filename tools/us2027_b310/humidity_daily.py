"""Recover Daymet vapor pressure and the historical/extension weather series."""

import io
import json
import sys
from concurrent.futures import ProcessPoolExecutor

import model as m
import numpy as np
from acquire import BASE, OUT, PROOF
from calendar_window import DAYMET, preflight
from humidity_inputs import PARENT, ROOT
from relocate_grids import daymet_cells, prism_cells, screened
from relocate_inputs import TARGET, offsets, sites

# isort: split
import pyarrow.parquet as pq


def extension(key):
    r = snap.stations[key]
    name = f"{float(r['latitude'])}_{float(r['longitude'])}.csv"
    parts = (
        [(name, range(2021, 2026))]
        if name in tail
        else [
            (name[:-4] + ".2021-24.csv", range(2021, 2025)),
            (name[:-4] + ".2025.csv", [2025]),
        ]
    )
    data = []
    for path, years in parts:
        raw = m.verified(OUT / "day", path, tail[path])
        assert raw.splitlines()[6].endswith(b",vp (Pa)")
        year, day, vp = np.loadtxt(
            io.BytesIO(raw), skiprows=7, delimiter=",", usecols=(0, 1, -1), unpack=True
        )
        np.testing.assert_array_equal(year, np.repeat(list(years), 365))
        np.testing.assert_array_equal(day, np.tile(np.arange(1, 366), len(years)))
        data.append(vp)
    x = np.full(m.TAIL, np.nan)
    x[np.array(DAYMET[-m.TAIL :])] = np.concatenate(data)
    return x


def extract(i):
    key = snap.keys[i]
    if key in moved:
        if product not in moved[key]:
            return None
        return moved[key][product]
    if snap.grids[product][key]["status"] != "sampled":
        return None
    name = f"normalized/{m.SOURCES[product]}/{key}.parquet"
    raw = m.verified(BASE, name, snap.hashes[name])
    columns = ["p", "low", "high", "solar", "vp" if product == 2 else "td"]
    f = pq.ParquetFile(io.BytesIO(raw)).read(
        columns=["date", "source_day", *columns], use_threads=False
    )
    assert np.array_equal(f["date"].to_numpy(), m.AXIS)
    assert np.array_equal(
        f["source_day"].to_numpy(), m.DAYS if product == 2 else np.ones_like(m.DAYS)
    )
    old = np.stack([f[k].to_numpy()[m.TAIL :] for k in columns])
    added = extra[i]
    if product == 2:
        added = np.vstack([added, extension(key)])
    return np.concatenate((old, added), axis=1)


def run(source):
    global snap, product, extra, tail, moved
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    snap = m.Snapshot(False)
    product = m.SOURCES.index(source)
    assert product in (0, 2)
    pins = json.loads((PROOF / (source + ".json")).read_bytes())
    assert m.sha(OUT / (source + ".json")) == pins["input_manifest"]
    assert m.sha(OUT / (source + ".npy")) == pins["sha256"]
    tail = json.loads((OUT / (source + ".json")).read_bytes())
    extra = np.load(OUT / (source + ".npy"), mmap_mode="r")
    changes = [r for r in sites() if r["par"] in offsets()]
    moved = {r["par"]: {} for r in changes}
    files = {}
    if product == 0:
        for key, (_, _, values) in prism_cells(changes, files):
            moved[key][0] = screened(values, False)
    else:
        for key, (_, _, values) in daymet_cells(changes, files):
            row = next(x for x in changes if x["par"] == key)
            file = TARGET / "day" / f"{row['latitude']}_{row['longitude']}.csv"
            vp = np.full(len(DAYMET), np.nan)
            vp[DAYMET] = np.loadtxt(file, skiprows=7, delimiter=",", usecols=-1)
            moved[key][2] = np.vstack([screened(values, True), vp])
    replacement = json.loads((PARENT / "grid_reads.json").read_bytes())[
        "replacement_inputs"
    ]
    assert files.items() <= replacement.items()
    a = np.full((len(snap.keys), 5, len(DAYMET)), np.nan)
    with ProcessPoolExecutor(5) as pool:
        for i, x in enumerate(pool.map(extract, range(len(snap.keys)), chunksize=12)):
            if x is not None:
                a[i] = x
    if product == 2:
        assert np.isnan(a[:, :, ~np.asarray(DAYMET)]).all()
        valid = a[:, 4][np.isfinite(a[:, 4])]
        assert valid.min() > 0 and len(valid) == 2752 * 10950
    assert np.isfinite(a[:, 4]).any(axis=1).sum() == pins["sites"]
    path = ROOT / (source + ".npy")
    np.save(path, a)
    print(source, m.sha(path), np.isfinite(a).sum(axis=(0, 2)))


if __name__ == "__main__":
    run(sys.argv[1])
