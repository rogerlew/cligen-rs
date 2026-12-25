"""Recompute only the reviewed sites and verify the original fit before replacing it."""

import csv
import json
import sys
import tarfile
from pathlib import Path

import model as m
import numpy as np
import pandas as pd
from comparisons import sources
from develop import save_json
from positive import PINS, revise
from relocate_grids import daymet_cells, gridmet_cells, prism_cells, screened
from relocate_inputs import REVIEW, TARGET, WORK, offsets, sites, terrain

PREVIOUS = m.STORE / "positive-events"
PRIOR = WORK / "20261225-us-2027-positive-events/artifacts"
ARCHIVE = "us-2015-2026.07.1.tar.gz"
ARCHIVE_HASH = "9de995df0fad23eb90cba02119147c7e4fd716155d41128d460bc7820c377d59"


def warnings(original, residual, offset):
    flags = original.split("|")
    if not offset and "offset" in flags:
        flags.remove("offset")
    if abs(residual) < 100:
        flags.remove("elevation")
    return "|".join(flags) or "candidate"


def metadata(rows, snap):
    assert m.sha(TARGET / ARCHIVE) == ARCHIVE_HASH
    terrain.ROOT = TARGET
    with REVIEW.open() as f:
        review = {r["par"]: r for r in csv.DictReader(f)}
    result = {}
    (TARGET / "us").mkdir(exist_ok=True)
    with tarfile.open(TARGET / ARCHIVE) as tar:
        for row in rows:
            key = row["par"]
            item = review[key]
            raw = tar.extractfile("./" + key).read()
            geo, alt = raw.splitlines()[1:3]
            assert (float(geo[6:13]), float(geo[19:26]), float(alt[12:18])) == (
                row["latitude"],
                row["longitude"],
                row["elevation"],
            )
            (TARGET / "us" / key).write_bytes(raw)
            dem = terrain.summary(row)
            assert dem["ned_pixels"] == 1296
            if item["offset"] == "1":
                assert dem["ned_center_m"] == float(item["ned_rounded_noaa_m"])
            else:
                assert dem["ned_center_m"] == float(snap.stations[key]["ned_center_m"])
            location = warnings(
                snap.stations[key]["location"],
                dem["reported_minus_ned_m"],
                max(float(item[k]) for k in ("inventory_km", "history_max_km")) >= 1,
            )
            result[key] = {
                **row,
                **dem,
                "location": location,
                "reported_m": row["elevation"] * 0.3048,
                "par_sha256": m.digest(raw),
            }
    return result


def fit(site, raw, grids, delta):
    slots, native = m.calculate(site, raw, grids, delta)
    comparison = sources(grids, m.calendar)
    sparse = {}
    rain = m.common_sample(grids, "P")
    if rain is not None:
        sample = rain[2]
        for j in np.flatnonzero(~sample.ok(24) & (sample.years >= 24)):
            changes, entry = revise(sample, j, site)
            sparse[str(j + 1)] = entry
            if changes is None:
                continue
            for col, (value, score, flag) in enumerate(zip(*changes, strict=True)):
                slot = slots[12 * col + j]
                assert slot["final_flag"] == "E" and slot["record"] == 4 + col
                slot.update(final_flag=flag, final_value=value, score=score)
                for name, values in zip(m.SOURCES, entry["sources"], strict=True):
                    comparison[name][12 * col + j] = values[col]
    return pd.DataFrame(slots), native, comparison, sparse


def load_prior():
    receipt = json.loads((PRIOR / "releases.json").read_bytes())["2027.b6.4"]["recipe"]
    folder = PREVIOUS / "science"
    for name, pin in {
        **PINS,
        "parameters.parquet": receipt["parameters"],
        "support.json": receipt["support_sha256"],
    }.items():
        assert m.sha(folder / name) == pin
    charts = json.loads(
        m.verified(
            PREVIOUS,
            "comparisons.json",
            "629fa9b47d9350eac121bf5273a979a037af7306154f66baaaa9eaea938a6b99",
        )
    )
    return (
        pd.read_parquet(folder / "parameters.parquet"),
        np.load(folder / "native.npy"),
        json.loads((folder / "support.json").read_bytes()),
        charts,
    )


def run(run, control=False):
    rows = sites()
    moved = [r for r in rows if r["par"] in offsets()]
    m.updated = m.agreement_only = True
    m.calendar = m.Calendar(True)
    snap = m.Snapshot(False)
    ext = m.load_extensions()
    frame, native, support, charts = load_prior()
    meta = metadata(rows, snap)
    files = {ARCHIVE: ARCHIVE_HASH}
    if not control:
        replacements = [
            dict(fn(moved, files)) for fn in (prism_cells, gridmet_cells, daymet_cells)
        ]
    for key, info in meta.items():
        i = snap.keys.index(key)
        old = snap.stations[key]
        raw, grids, delta, point, _ = snap.load(key)
        assert point is None
        m.shift_window(grids, ext, i)
        sel = frame.index[i * 144 : (i + 1) * 144]
        assert frame.loc[sel, "par"].eq(key).all()
        previous, ref, chart, sp = fit(old, raw, grids, delta)
        pd.testing.assert_frame_equal(
            previous,
            frame.loc[sel, previous.columns].reset_index(drop=True),
            check_exact=True,
        )
        np.testing.assert_array_equal(ref, native[i])
        assert chart == charts[key].get(
            "2027.b6.4", charts[key]["2027.b6.3"]
        ) and sp == support.get(key, {})
        if control:
            continue
        site = {**old, **info}
        corrected = m.verified(TARGET / "us", key, info["par_sha256"])
        evidence = {}
        for j, series in grids.items():
            if key in replacements[j]:
                cell, height, x = replacements[j][key]
                x = screened(x, j == 2)
                grids[j] = {name: x[k] for k, name in enumerate(m.FIELDS[: len(x)])}
                if j == 1 and cell == snap.grids[j][key]["cell"]:
                    for name, v in series.items():
                        np.testing.assert_array_equal(grids[j][name], v)
            else:
                assert key not in replacements[2]
                cell = snap.grids[j][key]["cell"]
                height = float(snap.grids[j][key]["elevation_m"])
            delta[j] = site["reported_m"] - height
            evidence[m.SOURCES[j]] = {
                "cell": cell,
                "height": height,
                "valid": {
                    name: int(np.isfinite(v).sum()) for name, v in grids[j].items()
                },
            }
        info["grids"] = evidence
        new, native[i], chart, sp = fit(site, corrected, grids, delta)
        for col in new:
            frame.loc[sel, col] = new[col].to_numpy()
        support.pop(key, None)
        if sp:
            support[key] = sp
        charts[key]["2027.b6.5"] = chart
    print("Original records reproduced", len(meta))
    if control:
        return
    out = run / "science"
    out.mkdir(parents=True)
    save_json(out / "locations.json", meta)
    save_json(
        out / "grid_reads.json",
        {
            "parent": PINS["grid_reads.json"],
            "replacement_inputs": files,
            "location_sha256": m.sha(out / "locations.json"),
        },
    )
    save_json(out / "support.json", support)
    np.save(out / "native.npy", native)
    frame.to_parquet(out / "parameters.parquet", index=False, compression="zstd")
    compact = {
        k: {
            month: {f: x for f, x in entry.items() if f != "sources"}
            for month, entry in months.items()
        }
        for k, months in support.items()
    }
    save_json(run / "sparse.json", compact)
    bundle = run / "comparisons.json"
    bundle.write_text(json.dumps(charts, separators=(",", ":"), allow_nan=False))
    print(m.sha(bundle))


if __name__ == "__main__":
    run(Path(sys.argv[1]), "--control" in sys.argv)
