"""Produce only the monthly comparison lines for private B3.8 chart review."""

import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import model
import numpy as np
from develop import save_json


def series(values):
    return [None if np.isnan(v) else round(float(v), 6) for v in values.flat]


def sources(grids, calendar):
    model.calendar = calendar
    values = np.full((3, len(model.RECORD), 12), np.nan)
    for group in model.GROUPS:
        result = model.common_sample(grids, group)
        if result is None:
            continue
        _, _, sample = result
        use = sample.ok(24)
        for metric, name in enumerate(model.METRICS[group]):
            if name in model.RECORD:
                field = list(model.RECORD).index(name)
                for row, source in enumerate(sample.ids):
                    values[source, field, use] = sample.values[row, use, metric]
    return {name: series(v) for name, v in zip(model.SOURCES, values, strict=True)}


def station(i):
    key = snapshot.keys[i]
    raw, grids, _, point, reads = snapshot.load(key)
    assert point is None
    if model.catalog.unresolved(snapshot.stations[key]):
        return key, reads, None
    historical = series(np.array(list(model.legacy(raw).values())))
    baseline = sources(grids, calendars[0])
    model.shift_window(grids, extensions, i)
    return (
        key,
        reads,
        {
            "historical": historical,
            "2027.b6.2": baseline,
            "2027.b6.3": sources(grids, calendars[1]),
        },
    )


def run(out):
    global snapshot, extensions, calendars
    if not __debug__ or not out.resolve().is_relative_to(model.HOME):
        raise ValueError("Enable assertions and write under private user data")
    assert model.preflight() == json.loads(
        (model.PROOF / "preflight.json").read_bytes()
    )
    out.mkdir(mode=0o700)
    snapshot = model.Snapshot(False)
    extensions = model.load_extensions()
    calendars = [model.Calendar(updated) for updated in (False, True)]
    reads, rows = {}, {}
    with ProcessPoolExecutor(6) as pool:
        for key, access, row in pool.map(
            station, range(len(snapshot.keys)), chunksize=6
        ):
            reads.update(access)
            if row:
                rows[key] = row
    save_json(out / "grid_reads.json", reads)
    assert model.sha(out / "grid_reads.json") == model.OLD["recipe"]["grid_reads.json"]
    bundle = out / "comparisons.json"
    bundle.write_text(json.dumps(rows, allow_nan=False, separators=(",", ":")))
    print(model.sha(bundle), len(rows), len(reads))


if __name__ == "__main__":
    run(Path(sys.argv[1]))
