"""Cross-source mask intersections and descriptive support summaries, with no fitted parameters."""

import json
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor
from itertools import combinations

import numpy as np
import pandas as pd
import pyarrow.parquet as pq
from audit import FIELDS, coverage
from calendar_check import DATES, DAYMET
from fetch import HERE, ROOT
from readers import CORE, N
from stations import write
from verify import ROLES, read

GRIDS = ("prism", "gridmet", "daymet")
EXPECTED = np.array(DAYMET)
DATE_AXIS = np.asarray(DATES, dtype="datetime64[D]")


def common(job):
    r, keys, sampled = job
    par = r["par"]
    data = {}
    for source in GRIDS:
        if source in sampled:
            table = pq.ParquetFile(
                ROOT / "normalized" / source / (par + ".parquet")
            ).read(columns=["date", *CORE, "solar"])
            assert np.array_equal(table["date"].to_numpy(), DATE_AXIS)
            data[source] = np.stack([table[v].to_numpy() for v in (*CORE, "solar")])
        else:
            data[source] = np.full((4, N), np.nan)
    joint = np.isfinite(np.stack(list(data.values()))).all(axis=0)
    masks = {k: joint[i] for i, k in enumerate((*CORE, "solar"))}
    masks["joint"] = joint[:3].all(axis=0)
    assert not masks["joint"][~EXPECTED].any()
    rows = []

    def add(scope, key, field, mask):
        rows.append(
            dict(
                par=par, scope=scope, cell=key, field=field, **coverage(mask, EXPECTED)
            )
        )

    for field, mask in masks.items():
        add("grids", "", field, mask)
    for key in keys:
        table = pq.ParquetFile(
            ROOT / "normalized" / "ghcn" / (par + "-" + key + ".parquet")
        ).read(columns=["date", *CORE, "linked"])
        assert np.array_equal(table["date"].to_numpy(), DATE_AXIS)
        valid = (
            np.stack([table[v].is_valid().to_numpy() for v in CORE])
            & table["linked"].to_numpy()
        )
        for j, field in enumerate(CORE):
            add("with_point", key, field, valid[j] & masks[field])
        add("with_point", key, "joint", valid.all(axis=0) & masks["joint"])
    # Do not score point observations, even in the fit role.
    contrast = []
    if r["role"] == "fit":
        for a, b in combinations(GRIDS, 2):
            for i, field in enumerate((*CORE, "solar")):
                mask = joint[i]
                if mask.any():
                    left, right = data[a][i, mask], data[b][i, mask]
                    contrast.append((a, b, field, float((left - right).mean())))
                    if field == "p":
                        for label, wet in [
                            ("wet_pp", lambda x: x > 0),
                            ("mm1_pp", lambda x: x >= 1),
                        ]:
                            contrast.append(
                                (
                                    a,
                                    b,
                                    label,
                                    float(100 * (wet(left).mean() - wet(right).mean())),
                                )
                            )
    return rows, contrast


def comparison(stations):
    sampled = defaultdict(set)
    for source in GRIDS:
        for r in read(source + "_support.csv"):
            if r["status"] == "sampled":
                sampled[r["par"]].add(source)
    jobs = [(r, r["ghcn"].split("|"), sampled[r["par"]]) for r in stations]
    with ProcessPoolExecutor(6) as pool:
        results = list(pool.map(common, jobs, chunksize=8))
    rows = [row for group, _ in results for row in group]
    write("common.csv", rows)
    diffs = defaultdict(list)
    for _, contrast in results:
        for a, b, k, value in contrast:
            diffs[a, b, k].append(value)
    write(
        "fit_differences.csv",
        [
            {
                "left": a,
                "right": b,
                "field": k,
                "stations": len(v),
                "median": np.median(v),
                "p95_absolute": np.quantile(np.abs(v), 0.95),
            }
            for (a, b, k), v in sorted(diffs.items())
        ],
    )
    return pd.DataFrame(rows)


def ranges(values):
    values = values.dropna().abs()
    return {
        "n": len(values),
        "median": round(float(values.median()), 3),
        "p95": round(float(values.quantile(0.95)), 3),
        "ge100": int((values >= 100).sum()),
    }


def summarize(stations, common_rows):
    frame = pd.DataFrame(stations).set_index("par")
    report = {
        "terrain": {
            v: ranges(pd.to_numeric(frame[v]))
            for v in ("ned_relief_m", "reported_minus_ned_m")
        },
        "grids": {},
        "point_screen": {},
    }
    fields = []
    for source in FIELDS:
        a = pd.read_csv(HERE / (source + "_coverage.csv"))
        # One record per distinct series. Reagan has two catalog keys.
        if source == "ghcn":
            a = a.drop_duplicates(["cell", "field"])
        for field, g in a.groupby("field"):
            fields.append(
                {
                    "source": source,
                    "field": field,
                    "series": len(g),
                    "any_days": int((g.days > 0).sum()),
                    "days": int(g.days.sum()),
                    "months": int(g.months.sum()),
                    "years": int(g.years.sum()),
                    "every_month": int((g.months == 360).sum()),
                    "at_least_24_years": int((g.years >= 24).sum()),
                    "every_year": int((g.years == 30).sum()),
                    "civil_30": int((g.civil_years == 30).sum()),
                }
            )
        b = pd.read_csv(HERE / (source + "_support.csv"))
        if source in GRIDS:
            full = b.dropna(subset=["distance_km"])
            report["grids"][source] = {
                "centers": len(full),
                "cells": int(full.cell.nunique()),
                "median_km": round(float(full.distance_km.median()), 3),
                "p95_km": round(float(full.distance_km.quantile(0.95)), 3),
                "abs_elevation_m": ranges(b.reported_minus_product_m),
            }
        else:
            linked = a[a.field == "linked_joint"].set_index("par")
    write("fields.csv", fields)
    hits = pd.read_csv(HERE / "normal_inputs.csv").pivot(
        index="par", columns="field", values="hits"
    )
    assert len(hits) == len(frame)
    roles = []
    for role in ROLES:
        sites = frame[frame.role == role]
        g = linked.loc[sites.index]
        overlap = (
            common_rows[
                (common_rows.scope == "with_point") & (common_rows.field == "joint")
            ]
            .set_index("par")
            .loc[sites.index]
        )
        exposure = hits.loc[sites.index, ["ppt", "tmin", "tmax"]]
        report["point_screen"][role] = {
            "stations": len(sites),
            "blocks": int(sites.block.nunique()),
            "full_history": int((sites.homr_link_days == "10958").sum()),
            "single_position": int((sites.homr_locations == "1").sum()),
            "supported_24": int((g.years >= 24).sum()),
            "supported_30": int((g.years == 30).sum()),
            "normal_overlap": int((exposure.max(axis=1) > 0).sum()),
            "shared_24": int((overlap.years >= 24).sum()),
            "shared_30": int((overlap.years == 30).sum()),
            "independent": 0,
        }
        for par, row in sites.iterrows():
            roles.append(
                {
                    "par": par,
                    "block": row.block,
                    "role": role,
                    "ghcn": row.ghcn,
                    "history_days": row.homr_link_days,
                    "positions": row.homr_locations,
                    "linked_years": g.loc[par, "years"],
                    "common_years": overlap.loc[par, "years"],
                    "prism_p": exposure.loc[par, "ppt"],
                    "prism_low": exposure.loc[par, "tmin"],
                    "prism_high": exposure.loc[par, "tmax"],
                    "independent": "unproven",
                }
            )
    write("partitions.csv", roles)
    (HERE / "summary.json").write_text(
        json.dumps(report, indent=2, sort_keys=True, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    stations = read("stations.csv")
    summarize(stations, comparison(stations))
