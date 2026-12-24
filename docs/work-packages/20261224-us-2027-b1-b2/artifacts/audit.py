"""Produce native support, screened daily columns, date masks and monthly statistics."""

import csv
import json
import sys
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from hashlib import sha256

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from calendar_check import DATES, DAYMET, check
from fetch import GRID, HERE, ROOT, YEARS, catalog
from grid import geometry
from readers import CORE, FIRST, LENGTH, POINT, N, absent, daymet, ghcn, support
from stations import metadata, write

AXIS = pa.array(DATES, type=pa.date32())
FIELDS = {
    "gridmet": (*CORE, "solar", "rhmin", "rhmax"),
    "daymet": (*CORE, "solar", "vp"),
    "prism": (*CORE, "solar", "td", "vpdmin", "vpdmax"),
    "ghcn": tuple(v for v, _ in POINT.values()),
}


def screen(data):
    """Only the offending fields lose support. Keep the raw input intact."""
    bad = {}
    for name, v in data.items():
        assert v.shape == (N,) and not np.isinf(v).any()
        invalid = np.zeros(N, bool)
        if name in ("p", "solar", "wind", "vp", "vpdmin", "vpdmax"):
            invalid = v < 0
        if name == "sun_minutes":
            invalid = (v < 0) | (v > 1440)
        if name in ("rhmin", "rhmax", "rhavg"):
            invalid = (v < 0) | (v > 100)
        bad[name] = invalid
    for lo, hi in [("low", "high"), ("vpdmin", "vpdmax"), ("rhmin", "rhmax")]:
        if lo in data:
            inverted = data[lo] > data[hi]
            bad[lo] |= inverted
            bad[hi] |= inverted
    return bad


def monthly_sum(x):
    return np.add.reduceat(x, FIRST)


def bits(mask):
    return np.packbits(mask, bitorder="little").tobytes().hex()


def coverage(mask, expected):
    days = monthly_sum(mask)
    months = days == monthly_sum(expected)
    years = months.reshape(30, 12).all(axis=1)
    return {
        "days": int(days.sum()),
        "months": int(months.sum()),
        "years": int(years.sum()),
        "civil_months": int((days == LENGTH).sum()),
        "civil_years": int((days == LENGTH).reshape(30, 12).all(axis=1).sum()),
        "month_bits": bits(months),
        "year_bits": bits(years),
        "mask_sha256": sha256(np.packbits(mask, bitorder="little")).hexdigest(),
    }


def summarize(loc, values, flags=None, qc=None):
    source = loc["source"]
    expected = np.array(DAYMET) if source == "daymet" else np.ones(N, bool)
    flags = flags or {}
    qc = qc or {}
    if not values:
        values = {k: np.full(N, np.nan) for k in FIELDS[source]}
    assert tuple(values) == FIELDS[source]
    bad = screen(values)
    table = {"date": AXIS, "source_day": pa.array(expected)}
    for name, v in flags.items():
        table[name] = pa.array(v)
    clean, masks = {}, {}
    stats = {"par": loc["par"], "cell": loc["cell"], **qc}
    for name, v in values.items():
        if name in flags:
            raise ValueError(name)
        mask = np.isfinite(v) & ~bad[name]
        assert not (mask & ~expected).any()
        if source == "gridmet" and name != "solar":
            mask &= ~flags["nonpermanent"]
        masks[name] = mask
        clean[name] = np.where(mask, v, 0.0)
        table[name] = pa.array(v, mask=~mask)
    masks["joint"] = np.logical_and.reduce([masks[k] for k in CORE])
    if source == "ghcn":
        masks["linked_joint"] = masks["joint"] & flags["linked"]
    rows = []
    monthly = {}
    for key, mask in masks.items():
        base = coverage(mask, expected)
        rows.append(
            dict(
                par=loc["par"],
                cell=loc["cell"],
                field=key,
                available=int(np.isfinite(values[key]).sum())
                if key in values
                else None,
                invalid=int(bad[key].sum()) if key in bad else None,
                **base,
            )
        )
        if key in values:
            complete = monthly_sum(mask) == monthly_sum(expected)
            totals = monthly_sum(clean[key])
            metric = totals if key == "p" else totals / monthly_sum(expected)
            monthly[key] = pa.array(metric, mask=~complete)
    for key, flag in flags.items():
        stats[key] = int(flag.sum())
    p = masks["p"]
    pair = p[1:] & p[:-1]
    stats.update(pairs=int(pair.sum()))
    for label, wet in [("wet", values["p"] > 0), ("mm1", values["p"] >= 1)]:
        stats[label] = int((wet & p).sum())
        stats["pair_" + label] = int((wet[:-1] & pair).sum())
        stats[label + "_ww"] = int((wet[:-1] & wet[1:] & pair).sum())
        stats[label + "_dw"] = int((~wet[:-1] & wet[1:] & pair).sum())
        monthly[label] = pa.array(
            monthly_sum(wet & p), mask=monthly_sum(p) != monthly_sum(expected)
        )
    if "td" in values:
        stats["td_above_low"] = int(
            ((values["td"] > values["low"]) & masks["td"] & masks["low"]).sum()
        )
    suffix = loc["par"] + ("-" + loc["cell"] if source == "ghcn" else "")
    path = ROOT / "normalized" / source / suffix
    if loc["status"] == "sampled":
        pq.write_table(
            pa.table(table),
            str(path) + ".parquet",
            compression="zstd",
            use_dictionary=False,
        )
        pq.write_table(
            pa.table({"month_start": AXIS.take(FIRST), **monthly}),
            str(path) + ".monthly.parquet",
            compression="zstd",
        )
    return loc, rows, stats


def read_one(job):
    i, r, key = job
    if source == "ghcn":
        return summarize(*ghcn(r, key, epochs[r["par"]], meta))
    if source == "daymet":
        return summarize(*daymet(r))
    if source == "gridmet":
        lon, lat, x, y, z, inside = axes
        if inside[i]:
            elev = None if np.ma.is_masked(z[i]) else float(z[i])
            loc = support(r, source, f"r{y[i]}c{x[i]}", lon[x[i]], lat[y[i]], elev)
        else:
            loc = absent(r, source)
        data = {k: np.concatenate([a[i] for a in group]) for k, group in grid.items()}
        return summarize(loc, data, {"nonpermanent": nonpermanent & inside[i]})
    if source == "prism":
        if i not in prism:
            return summarize(absent(r, source), {})
        cell, lon, lat, z = prism[i]
        data = {
            k: np.concatenate([a[i, j] for a in annual])
            for j, k in enumerate(FIELDS[source])
        }
        return summarize(support(r, source, cell, lon, lat, z), data)
    raise ValueError(source)


def setup(rows):
    global epochs, meta, axes, grid, nonpermanent, prism, annual
    if source == "ghcn":
        epochs = defaultdict(list)
        for h in csv.DictReader((HERE / "epochs.csv").open()):
            epochs[h["par"]].append(h)
        meta = metadata()[0]
    if source == "gridmet":
        axes = geometry(catalog())
        grid = {
            name: [
                np.load(ROOT / "slices" / f"{v}_{year}.npy", mmap_mode="r")
                for year in YEARS
            ]
            for name, v in zip(FIELDS[source], GRID, strict=True)
        }
        limits = {
            r["file"]: int(r["permanent"])
            for r in csv.DictReader((HERE / "grid_files.csv").open())
            if r["permanent"]
        }
        assert limits == {f"{k}_2020.nc": 306 for k in GRID if k != "srad"}
        nonpermanent = np.arange(N) >= N - 60
    if source == "prism":
        from prism import prepare

        prism, annual = prepare(rows)


if __name__ == "__main__":
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    source = sys.argv[1]
    rows = list(csv.DictReader((HERE / "stations.csv").open()))
    assert [r["par"] for r in rows] == [r["par"] for r in catalog()]
    setup(rows)
    (ROOT / "normalized" / source).mkdir(exist_ok=True, parents=True)
    jobs = [
        (i, r, k)
        for i, r in enumerate(rows)
        for k in (r["ghcn"].split("|") if source == "ghcn" else [""])
    ]
    # Linux fork shares the read-only metadata and memory-mapped annual slices.
    with ProcessPoolExecutor(6) as pool:
        results = list(pool.map(read_one, jobs, chunksize=8))
    write(source + "_support.csv", [v[0] for v in results])
    write(source + "_coverage.csv", [row for v in results for row in v[1]])
    quality = [v[2] for v in results]
    if source == "ghcn":
        roles = {r["par"]: r["role"] for r in rows}
        for metrics in quality:
            if roles[metrics["par"]] != "fit":
                for key in metrics:
                    if "wet" in key or "mm1" in key or key in ("trace", "td_above_low"):
                        metrics[key] = None
    write(source + "_quality.csv", quality)
