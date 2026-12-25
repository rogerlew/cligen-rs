"""Estimate each grid's monthly parameters on its own native calendar."""

import json
from concurrent.futures import ProcessPoolExecutor

import model as m
import numpy as np
from humidity import CLOCK
from humidity_grid import rows
from humidity_inputs import ROOT

# isort: split
from inputs import selector


def source_stats(i):
    raw = inputs
    par = stations[i]["par"]
    values = np.full((3, 12, 12), np.nan)
    days = np.zeros((3, 12), int)
    counts = np.zeros((3, 12, 8))
    bits = np.zeros((3, 4, 12), int)
    delta = np.full(3, np.nan)
    for j in range(3):
        if raw[j][par]["status"] != "sampled":
            continue
        site = stations[i]
        z = (
            site["grids"][m.SOURCES[j]]["height"]
            if "grids" in site
            else float(raw[j][par]["elevation_m"])
        )
        delta[j] = float(site["reported_m"]) - z
        arr = daily[j][i]
        rain, low, high, solar = arr[:4]
        ok = low <= high
        fields = (
            [np.where(rain >= 0, rain, np.nan)],
            [np.where(ok, high, np.nan), np.where(ok, low, np.nan)],
            [np.where(solar >= 0, solar, np.nan)],
            [dew[j, i]],
        )
        for g, (group, x) in enumerate(zip(m.GROUPS, fields, strict=True)):
            good = CLOCK.complete(x, j == 2)
            st = m.sample({j: x}, good, group)
            bits[j, g] = st.bits
            use = st.years >= 24
            idx = [
                list(m.RECORD).index(name)
                for name in m.METRICS[group]
                if name in m.RECORD
            ]
            values[j, idx] = np.where(
                use[None, :], st.values[0, :, : len(idx)].T, np.nan
            )
            if group == "P":
                days[j] = st.days
                counts[j] = st.counts[0]
    return values, days, counts, bits, delta


def run():
    global daily, dew, stations, inputs
    m.calendar = CLOCK
    stations = rows()
    inputs = [selector(k + "_support.csv") for k in m.SOURCES]
    daily = [np.load(ROOT / (k + ".npy"), mmap_mode="r") for k in m.SOURCES]
    dew = np.load(ROOT / "dewpoint.npy", mmap_mode="r")
    # PRISM, gridMET q, Daymet VP. Keep gridMET RH as a separate diagnostic.
    dew = dew[[0, 3, 1]]
    with ProcessPoolExecutor(6) as pool:
        results = list(pool.map(source_stats, range(len(stations)), chunksize=12))
    summary = {}
    for key, rows_ in zip(
        ("values", "days", "counts", "bits", "delta"),
        zip(*results, strict=True),
        strict=True,
    ):
        path = ROOT / (key + ".npy")
        array = np.stack(rows_)
        np.save(path, array)
        summary[key] = m.sha(path)
        if key == "bits":
            n = np.vectorize(int.bit_count, otypes=[int])(array.astype(object))
            print(n.max(), n[n > 0].min())
            summary["coverage"] = {
                name: {
                    group: {
                        str(i): int((n[:, j, g] == i).sum())
                        for i in np.unique(n[:, j, g])
                    }
                    for g, group in enumerate(m.GROUPS)
                }
                for j, name in enumerate(m.SOURCES)
            }
    (ROOT / "native.json").write_text(
        json.dumps(summary, sort_keys=True, indent=2) + "\n"
    )


if __name__ == "__main__":
    run()
