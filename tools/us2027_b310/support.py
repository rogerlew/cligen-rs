"""B3.11. Compare simultaneous grids and keep time in a separate channel."""

import csv
import json
import sys
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import model as m
import numpy as np
import pandas as pd
from adapter import column, file_units
from develop import save_json

VERSIONS = {"baseline": "2027.b6.2", "current": "2027.b6.3"}
FIELDS = list(m.RECORD)
CHARTS = "40897f5815c6d940c450a005506439886948bf95d79126c03ba5077a27434648"


def bands(spread, scale):
    return "".join(
        "S"
        if np.isnan(v)
        else "NMWV"[np.searchsorted([scale / 2, scale, scale * 2], v)]
        for v in spread
    )


def directions(change):
    return "".join(
        "?" if np.isnan(v) else "+" if v > 0 else "-" if v < 0 else "=" for v in change
    )


def window(grids, delta, axis):
    m.calendar = axis
    # Request split estimates on either calendar. The blend and odds stay fixed.
    m.updated = True
    result = np.full((12, 12, 5), np.nan)
    years = np.zeros((4, 12), int)
    for g, group in enumerate(m.GROUPS):
        estimated = m.estimate(grids, delta, group)
        if estimated is None:
            continue
        st, p, shift = estimated
        use = st.ok(24)
        years[g] = st.years
        spread = (
            np.ptp(st.adjusted(delta), axis=0)
            if len(st.ids) > 1
            else np.full_like(p, np.nan)
        )
        effect = (
            p - st.blend(delta, terrain=False) if group == "T" else np.zeros_like(p)
        )
        for j, key in enumerate(m.METRICS[group]):
            if key in FIELDS:
                result[FIELDS.index(key), use, :] = np.column_stack(
                    (
                        p[:, j],
                        spread[:, j],
                        shift[:, j],
                        effect[:, j],
                        np.full(12, len(st.ids)),
                    )
                )[use]
    return result.reshape(144, 5), years.ravel()


def station(i):
    key = snapshot.keys[i]
    _, grids, delta, point, reads = snapshot.load(key)
    assert point is None
    if m.catalog.unresolved(snapshot.stations[key]):
        return key, reads, None
    old = window(grids, delta, axes[0])
    m.shift_window(grids, extensions, i)
    return key, reads, (old, window(grids, delta, axes[1]))


def numeric(x):
    return [None if not np.isfinite(v) else round(float(v), 6) for v in x]


def summarize(name, rows, charts, out):
    version = VERSIONS[name]
    folder = m.PROOF if name == "current" else m.PROMOTION
    receipt = json.loads((folder / "releases.json").read_bytes())[version]
    stage = m.STORE / "stage" / version
    files = json.loads(m.verified(stage, "manifest.json", receipt["manifest"]))[
        "stations"
    ]
    rev = pd.read_csv(folder / "revision.csv").set_index("par")
    assert list(rev.index) == list(rows)
    counts = Counter()
    arrays = []
    with (out / (name + ".csv")).open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["par", "bands", "direction", "years"])
        for key, item in rows.items():
            flags = rev.at[key, "flags"]
            if item is None:
                assert flags == "U" * 144 and key not in files and key not in charts
                continue
            x, years = item[int(name == "current")]
            arrays.append(x)
            values, spread, delta, _, _ = x.T
            lines = m.verified(stage, key, files[key]["par"]).splitlines()
            eligible = np.isfinite(values)
            assert np.array_equal(eligible, [v not in "EU" for v in flags])
            for k, series in zip(FIELDS, values.reshape(12, 12), strict=True):
                line = lines[m.RECORD[k] - 1]
                for i, value in enumerate(series):
                    if np.isfinite(value):
                        start = 8 + i * 6
                        assert line[start : start + 6] == column(
                            file_units(k, value)
                        ), (key, k, i)
            codes = "".join(
                bands(v, m.SCALE[k])
                for k, v in zip(FIELDS, spread.reshape(12, 12), strict=True)
            )
            codes = "".join(
                c if ok else "E" for c, ok in zip(codes, eligible, strict=True)
            )
            counts.update(codes)
            w.writerow(
                [key, codes, directions(delta), "".join(f"{v:02}" for v in years)]
            )
            charts[key].setdefault("support", {})[version] = {
                "range": numeric(spread),
                "shift": numeric(delta),
            }
    assert set(files) == set(charts)
    a = np.stack(arrays)
    report = {
        "counts": dict(counts),
        "missing_halves": int((np.isfinite(a[:, :, 0]) & np.isnan(a[:, :, 2])).sum()),
    }
    if name == "current":
        report.update(audit(a, rev, receipt))
    return report


def audit(a, rev, receipt):
    path = m.STORE / "run1/science/parameters.parquet"
    assert m.sha(path) == receipt["recipe"]["parameters"]
    frame = pd.read_parquet(path)
    frame = frame[frame.final_flag != "U"]
    assert list(frame.par.unique()) == list(rev.index[rev.grade != "U"])
    assert list(frame.field[:144:12]) == FIELDS and list(frame.month[:12]) == list(
        range(1, 13)
    )
    scale = np.repeat([m.SCALE[k] for k in FIELDS], 12)
    cuts = pd.read_csv(
        m.ROOT / "docs/specifications/us-2027-agreement-v1.csv"
    ).set_index(["field", "month"])
    limits = np.array([cuts.at[(k, i), "D_max"] for k in FIELDS for i in range(1, 13)])
    predicted, spread, shift, effect, n = a.transpose(2, 0, 1)
    other = np.fmax(spread, abs(effect)) / scale
    score = np.fmax(other, abs(shift) / scale)
    np.testing.assert_array_equal(
        predicted.ravel(), frame.final_value.where(frame.score.notna())
    )
    np.testing.assert_array_equal(score.ravel(), frame.score)
    old = score > limits
    assert np.array_equal(
        old.ravel(), np.array(list("".join(rev.cells[rev.grade != "U"]))) == "F"
    )
    alone = old & (other <= limits)
    result = {}
    for label, mask in (
        ("all", n >= 1),
        ("multiple", n >= 2),
        ("October high", np.arange(144) == 69),
    ):
        result[label] = {
            "F": int((old & mask).sum()),
            "shift_only": int((alone & mask).sum()),
        }
    per_field = {}
    for j, k in enumerate(FIELDS):
        vals = spread[:, 12 * j : 12 * j + 12]
        v = vals[np.isfinite(vals)]
        per_field[k] = {
            "comparisons": int(v.size),
            "scale": m.SCALE[k],
            "over_half": int(sum(v > m.SCALE[k] / 2)),
            "over_one": int(sum(v > m.SCALE[k])),
            "over_two": int(sum(v > 2 * m.SCALE[k])),
        }
    return {"legacy": result, "sensitivity": per_field}


def run(out, bundle):
    global snapshot, extensions, axes
    if not __debug__ or not out.resolve().is_relative_to(m.HOME):
        raise ValueError("Use private user data with assertions enabled")
    assert m.preflight() == json.loads((m.PROOF / "preflight.json").read_bytes())
    assert m.sha(bundle) == CHARTS
    out.mkdir(mode=0o700)
    snapshot = m.Snapshot(False)
    extensions = m.load_extensions()
    axes = [m.Calendar(False), m.Calendar(True)]
    rows, reads = {}, {}
    with ProcessPoolExecutor(6) as pool:
        for key, access, value in pool.map(
            station, range(len(snapshot.keys)), chunksize=6
        ):
            rows[key] = value
            reads.update(access)
    save_json(out / "grid_reads.json", reads)
    assert m.sha(out / "grid_reads.json") == m.OLD["recipe"]["grid_reads.json"]
    charts = json.loads(bundle.read_bytes())
    report = {k: summarize(k, rows, charts, out) for k in VERSIONS}
    save_json(out / "audit.json", report)
    path = out / "review.json"
    path.write_text(json.dumps(charts, allow_nan=False, separators=(",", ":")))
    save_json(out / "pins.json", {p.name: m.sha(p) for p in sorted(out.iterdir())})
    print(report)


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
