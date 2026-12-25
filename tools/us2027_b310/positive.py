"""Extend B3.8 precipitation support across the entire current catalog."""

import json
import sys
from pathlib import Path

import model as m
import numpy as np
import pandas as pd

VERSION = "2027.b6.4"
PRIOR = "2027.b6.3"
RAIN = list(m.RECORD)[:5]
# Pinned agreement-only replay of b6.3. The release inputs remain immutable.
PINS = {
    "parameters.parquet": "775bf9c926406d69e263a86790c3f12278894640fcbcedbd424315188f2f1cad",
    "native.npy": "a36f97eb37631ffe0e9fc102a1d7653db04b64dc42a1291db0f2efcbbd8d9ac9",
    "grid_reads.json": m.OLD["recipe"]["grid_reads.json"],
}


def estimate(s, j):
    if s.years[j] < 24 or not s.counts[:, j, 0].any():
        return None
    base = s.blend(np.zeros(3), "rain")
    y = m.parameters(base, s.counts, s.values, m.ODDS)[j]
    # PRISM and Daymet may have no wet predecessor. Use the observed
    # conditional rate from gridMET only when it is the sole evidence.
    only_gridmet = not s.counts[[0, 2], j, 1].any()
    if only_gridmet:
        y[3] = m.joint.adjust(s.values[1, j, 3], m.ODDS[0])
        y[5] = y[4] / (1 - y[3] + y[4])
        y[0] = y[6] / y[5]
    constant = s.counts[:, j, 0].sum() == 1 or y[1] == 0
    if constant:
        y[1:3] = 0
    if not np.isfinite(y).all():
        raise ValueError("undefined pooled precipitation parameters")
    m.joint.valid(*y[[3, 4, 5, 0]], 0)
    np.testing.assert_allclose(y[0] * y[5], y[6], rtol=1e-13)
    return y, bool(only_gridmet), bool(constant)


def revise(s, j, site):
    counts = s.counts[:, j, 0].astype(int).tolist()
    result = estimate(s, j)
    if result is None:
        return None, {"counts": counts}
    y, only_gridmet, constant = result
    sources = s.values[:, j, :5]
    valid = np.isfinite(sources)
    scores = []
    for col, field in enumerate(RAIN):
        values = sources[valid[:, col], col]
        scores.append(np.ptp(values) / m.SCALE[field] if len(values) >= 2 else np.nan)
    scores = np.array(scores)
    # The original split-sample screen already cautions on low support.
    flags = m.catalog.grade(
        scores, np.zeros(5), True, "elevation" in site["location"].split("|")
    )
    return (y[:5], scores, flags), {
        "counts": counts,
        "gridmet_ww": only_gridmet,
        "constant": constant,
        "direct": valid.sum(0).tolist(),
        "sources": [
            [round(float(v), 6) if np.isfinite(v) else None for v in r] for r in sources
        ],
    }


def run(previous, out):
    if not __debug__ or not out.resolve().is_relative_to(m.STORE):
        raise ValueError("private B310 output required")
    assert m.preflight() == json.loads((m.PROOF / "preflight.json").read_bytes())
    for name, pin in PINS.items():
        assert m.sha(previous / name) == pin
    out.mkdir()
    for name in ("native.npy", "grid_reads.json"):
        (out / name).write_bytes((previous / name).read_bytes())
    df = pd.read_parquet(previous / "parameters.parquet")
    m.calendar = m.Calendar(True)
    snap = m.Snapshot(False)
    ext = m.load_extensions()
    assert list(df.par.unique()) == snap.keys
    # All already-estimated months use the identical pooled equations.
    # Revisit every retained month meeting the unchanged coverage rule.
    eligible = df.field.isin(RAIN) & df.final_flag.eq("E") & df.years.ge(24)
    support = {}
    for key, rows in df[eligible].groupby("par"):
        _raw, grids, _, point, reads = snap.load(key)
        assert point is None and len(reads) == 4
        m.shift_window(grids, ext, snap.keys.index(key))
        _, _, s = m.common_sample(grids, "P")
        support[key] = {}
        for month, block in rows.groupby("month"):
            j = month - 1
            assert block.field.tolist() == RAIN and (block.bits == s.bits[j]).all()
            changes, entry = revise(s, j, snap.stations[key])
            support[key][str(month)] = entry
            if changes:
                for col, values in zip(
                    ("final_value", "score", "final_flag"), changes, strict=True
                ):
                    df.loc[block.index, col] = values
    df.to_parquet(out / "parameters.parquet", index=False, compression="zstd")
    (out / "support.json").write_text(
        json.dumps(support, allow_nan=False, sort_keys=True)
    )
    print(df.final_flag.value_counts())


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
