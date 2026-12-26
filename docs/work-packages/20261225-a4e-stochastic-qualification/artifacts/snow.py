"""Replay the phase decision before pack mixing and verify against Forest."""

import shutil
import subprocess
from concurrent.futures import ProcessPoolExecutor

import numpy as np
import pandas as pd
import pyarrow.parquet as pq
from common import X, digest, save
from forest import ARMS, DATES, DAYS, HILLS, MODES, validate

AXIS = pd.DatetimeIndex(DATES)
WY = AXIS.year + (AXIS.month >= 10)


def calendar(table):
    assert len(table) == DAYS
    assert np.array_equal(table.year, AXIS.year) and np.array_equal(
        table.julian, AXIS.dayofyear
    )
    assert np.array_equal(table.month, AXIS.month) and np.array_equal(
        table.day_of_month, AXIS.day
    )


def tests():
    row = "  1  1  1980 130.6 13.56 0.00   1.01   3.7  -6.6 262.  0.2  176.  -8.1"
    validate(row, row, "control")
    table = pd.DataFrame(
        {
            "year": AXIS.year,
            "julian": AXIS.dayofyear,
            "month": AXIS.month,
            "day_of_month": AXIS.day,
        }
    )
    for op in (
        lambda: calendar(table.iloc[1:]),
        lambda: calendar(table.iloc[[0] + list(range(DAYS - 1))]),
        lambda: validate(row.replace("130.6", "130.5"), row, "center"),
    ):
        try:
            op()
        except AssertionError:
            continue
        raise ValueError("unexpected acceptance")


def annual(values, flow):
    rows = []
    for year in range(1981, 2026):
        ix = WY == year
        swe = values[ix, 1]
        peak = swe.argmax()
        depleted = np.flatnonzero(swe[peak + 1 :] <= 1.0)
        rows.append(
            {
                "year": year,
                "peak": float(swe[peak]),
                "peak_day": int(peak + 1),
                "march": float(
                    values[ix & (AXIS.month == 3) & (AXIS.day == 31), 1].item()
                ),
                "depletion_day": int(peak + 2 + depleted[0])
                if len(depleted) and swe[peak] > 1
                else None,
                "runoff": float(flow[ix].sum()),
                "snow": float(values[ix, 3].sum()),
            }
        )
    return rows


def results(job):
    folder, h = job

    def extract(mode, kind, names):
        path = folder / mode / "out/interchange" / f"H.{kind}.parquet"
        df = pq.read_table(path, columns=["wepp_id", *names]).to_pandas()
        assert set(df.wepp_id) == set(HILLS)
        return df[df.wepp_id == h]

    n = 1 if h == 195 else 2
    matrices = []
    flows = []
    for mode in MODES:
        dates = ["year", "julian", "month", "day_of_month"]
        df = extract(mode, "wat", [*dates, "OFE", "Area", "P", "Snow-Water", "RM"])
        assert set(df.OFE) == set(range(1, n + 1))
        planes = [df[df.OFE == i] for i in range(1, n + 1)]
        for row in planes:
            calendar(row)
        areas = np.array([t.Area.iloc[0] for t in planes], float)
        assert all((t.Area == v).all() for t, v in zip(planes, areas))
        cover = extract(mode, "element", ["OFE", "Cancov"]).groupby("OFE").Cancov
        assert (cover.nunique() == 1).all()
        if not matrices:
            area = areas
            canopy = cover.first().to_numpy() / 100
        assert np.array_equal(area, areas) and np.array_equal(
            canopy, cover.first().to_numpy() / 100
        )
        matrices.append(
            np.stack([t[["P", "Snow-Water", "RM"]].to_numpy(float) for t in planes])
        )
        passed = extract(mode, "pass", [*dates, "runvol"])
        calendar(passed)
        flows.append(passed.runvol.to_numpy(float) * 1000 / area.sum())
    ref = np.stack(matrices, axis=1)
    opening = np.zeros(ref.shape[:-1], dtype="u1")
    opening[:, :, 1:] = ref[:, :, :-1, 1] > 0
    stem = folder / f"p{h}"
    for ext in (".slp", ".sol"):
        shutil.copy(folder / "D" / (stem.name + ext), stem.with_suffix(ext))
    cli = folder / "tahoe.cli"
    shutil.copy(cli, stem.with_suffix(".cli"))
    raw = subprocess.check_output(
        [X / "probe/probe", stem, "-1.5", "0", *map(str, canopy)],
        input=opening.tobytes(),
    )
    a = np.frombuffer(raw, "<f8").reshape(n, 4, DAYS, 11)
    assert np.isfinite(a).all() and (a[..., 3:] >= 0).all()
    assert np.array_equal(a[..., :3], ref), (
        folder,
        h,
        np.max(abs(a[..., :3] - ref), axis=(0, 2)),
    )
    np.save(stem, a)
    total = sum(float(s[12:18]) for s in cli.read_text().splitlines()[15 : 15 + DAYS])
    # Normalize first to preserve exact ties for equal-area planes.
    weighted = (a * (area / area.sum())[:, None, None, None]).sum(axis=0)
    out = []
    for j, (mode, v, flow) in enumerate(zip(MODES, weighted, flows, strict=True)):
        p, swe, rm, snow, rain, trace, *_, pending = a[:, j].transpose(2, 0, 1)
        errors = {
            "source": float(abs(total - p.sum(1) - pending[:, -1]).max()),
            "phase": float(abs(p - snow - rain - trace).max()),
            "pack": float(abs((p - trace - rm).sum(1) - swe[:, -1]).max()),
        }
        years = annual(v, flow)
        save(folder / mode / f"years-{h}.json", years)
        mean = pd.DataFrame(years).drop(columns="year").mean().to_dict()
        out.append(
            {
                "case": int(folder.parent.name),
                "arm": folder.name,
                "hill": h,
                "mode": mode,
                "errors": errors,
                "cli_mm": total,
                "received": float(v[:, 0].sum()),
                "rain": float(v[:, 4].sum()),
                "snow": float(v[:, 3].sum()),
                "omitted": float(v[:, 5].sum()),
                "near_snow": float(v[:, 6].sum()),
                "near_rain": float(v[:, 7].sum()),
                "near_hours": float(v[:, 8].sum()),
                "near_supersaturated": float(v[:, 9].sum()),
                "pending": float(v[-1, 10]),
                "mean": mean,
                "depletions": sum(y["depletion_day"] is not None for y in years),
                "annual": digest(folder / mode / f"years-{h}.json"),
                "probe": digest(stem.with_suffix(".npy")),
            }
        )
    return out


if __name__ == "__main__":
    tests()
    reports = []
    for name in ("first", "second"):
        root = X / name / "forest"
        jobs = [
            (root / str(idx) / arm, h)
            for idx in (136, 137)
            for arm in ARMS
            for h in HILLS
        ]
        with ProcessPoolExecutor(6) as pool:
            rows = [r for result in pool.map(results, jobs) for r in result]
        save(root / "snow.json", rows)
        reports.append(rows)
    assert reports[0] == reports[1]
    maximum = {
        k: max(row["errors"][k] for row in rows) for k in ("source", "phase", "pack")
    }
    print(maximum)
    assert (
        maximum["source"] <= 0.1
        and maximum["phase"] <= 0.001
        and maximum["pack"] <= 0.1
    )
