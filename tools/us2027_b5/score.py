"""Summarize paired transfer without disclosing sparse observations."""

import argparse
import json

import boundary as b
import numpy as np
import pandas as pd

METHODS = (
    "historical",
    "archive_first",
    "archive_final",
    "common_first",
    "common_final",
)
AXES = ["season", "region", "support", "terrain", "block"]


def split(df, axes):
    yield "all", "all", df
    for axis in axes:
        for label, g in df.groupby(axis):
            yield axis, label, g


def counts(g):
    return {
        "stations": g.par.nunique(),
        "blocks": g.block.nunique(),
        "cells": len(g),
        "sparse_blocks": g.block.nunique() < 3,
    }


def disclose(row):
    return row["stations"] >= 3 and row["cells"] >= 10


def scores(df):
    for (threshold, field), cells in df.groupby(["threshold", "field"]):
        valid = [k for k in METHODS if cells[k].notna().all()]
        assert valid == list(METHODS) or (
            valid == list(METHODS[1:]) and cells.historical.isna().all()
        )
        for axis, label, g in split(cells, AXES):
            for method in valid:
                error = g[method] - g.observed
                ae = error.abs()
                row = {
                    "threshold": threshold,
                    "field": field,
                    "axis": axis,
                    "label": label,
                    "method": method,
                    **counts(g),
                    "bias": error.mean(),
                    "mae": ae.mean(),
                    "p95": ae.quantile(0.95),
                    "block_mae": ae.groupby(g.block).mean().mean(),
                }
                for ref, key in [
                    ("historical", "history"),
                    (method.replace("final", "first"), "first"),
                ]:
                    if (
                        ref != method
                        and ref in valid
                        and (ref == "historical" or method.endswith("final"))
                    ):
                        delta = ae - (g[ref] - g.observed).abs()
                        row["worse_vs_" + key] = int((delta > 0).sum())
                        row["better_vs_" + key] = int((delta < 0).sum())
                        row["max_increase_vs_" + key] = delta.max()
                yield row


def verdict(before, after, mae_bad, tail_bad):
    wins = int((after < before).sum())
    gain = after.mean() <= 0.98 * before.mean()
    passed = bool(gain and wins > len(before) / 2 and not mae_bad and not tail_bad)
    return {
        "blocks": len(before),
        "wins": wins,
        "before": float(before.mean()),
        "after": float(after.mean()),
        "mae_regressions": mae_bad,
        "tail_regressions": tail_bad,
        "decision": "insufficient"
        if len(before) < 4
        else ("pass" if passed else "mixed"),
    }


def rain_gate(df):
    import climate as c

    results = {}
    for threshold in ("positive", "mm1"):
        v = df[df.threshold == threshold]
        for target in ("archive", "common"):
            errors = []
            for arm in ("first", "final"):
                abs_error = (v[target + "_" + arm] - v.observed).abs()
                grouped = (
                    (abs_error / v.scale).groupby([v.block, v.field]).mean().unstack()
                )
                assert set(grouped) == set(c.P) and grouped.notna().all().all()
                errors.append(
                    (
                        grouped.mean(axis=1),
                        grouped.mean(),
                        abs_error.groupby(v.field).quantile(0.95),
                    )
                )
            before, after = errors
            bad = [
                sorted(after[i].index[after[i] > limit * before[i]])
                for i, limit in [(1, 1.05), (2, 1.10)]
            ]
            results[threshold + "_" + target] = verdict(before[0], after[0], *bad)
    return results


def grades(df):
    data = df[df.first_monthly.notna()].copy()
    rows = []
    tests = []
    patterns = []
    for arm in ("first", "final"):
        data["ae"] = (data["archive_" + arm] - data.observed).abs()
        data["scaled"] = data.ae / data.scale
        for level in ("station", "monthly"):
            key = arm + "_" + level
            data["band"] = data[key].map(
                {"A": "AB", "B": "AB", "C": "C", "D": "DF", "F": "DF"}
            )
            assert data.band.notna().all()
            identity = {"level": level, "arm": arm}
            for (field, letter), g in data.groupby(["field", key]):
                rows.append(
                    {
                        **identity,
                        "field": field,
                        "grade": letter,
                        **counts(g),
                        "mae": g.ae.mean(),
                        "p95": g.ae.quantile(0.95),
                    }
                )
            means = []
            valid = True
            for band in ("AB", "C", "DF"):
                g = data[data.band == band]
                mean = g.groupby("par").scaled.mean().mean()
                row = {**identity, "band": band, **counts(g)}
                valid &= disclose(row) and row["blocks"] >= 2
                means.append(mean)
                tests.append({**row, "scaled_mae": mean})
            label = (
                "insufficient"
                if not valid
                else (
                    "increasing" if means[0] < means[1] < means[2] else "not_increasing"
                )
            )
            for r in tests[-3:]:
                r["gradient"] = label
            for axis, k in [
                ("field", "field"),
                ("season", "season"),
                ("terrain", "terrain"),
                ("flag", arm + "_flag"),
                ("driver", arm + "_driver"),
            ]:
                for value, g in data.groupby(k):
                    poor = g[g.band == "DF"]
                    patterns.append(
                        {
                            **identity,
                            "axis": axis,
                            "label": value,
                            "total": len(g),
                            **counts(poor),
                            "scaled_mae": poor.groupby("par").scaled.mean().mean(),
                        }
                    )
    return rows, tests, patterns


def suppress(table, name, metrics):
    sparse = (table.stations < 3) | (table.cells < 10)
    # Do not expose a small block by subtracting all other blocks from
    # the overall result. Keep block counts in the public report.
    if name == "errors":
        sparse |= table.axis == "block"
        # Two differently weighted means can identify one small block.
        table.loc[(table.axis != "all") | (table.blocks < 3), "block_mae"] = np.nan
        table.drop(
            columns=[k for k in table if k.startswith("max_increase_vs_")], inplace=True
        )
        metrics = [k for k in metrics if k in table]
        keys = ["threshold", "field", "axis", "method"]
    elif name == "grade_errors":
        keys = ["level", "arm", "field"]
    else:
        keys = ["level", "arm"] + (["axis"] if name == "poor" else [])
    for _, group in table.groupby(keys):
        hidden = sparse.loc[group.index]
        if hidden.sum() == 1 and len(group) > 1:
            sparse.loc[group.loc[~hidden, "cells"].idxmin()] = True
    table.loc[sparse, metrics] = np.nan


def summarize(out):
    b.authorize(b.HOME / "approval.json", b.preflight()[3])
    import io

    raw = b.checked(
        out / "matched.csv",
        "d5539034b5316b022d2c83912dd2633514417799da4c7011c5d8483dcac26836",
    )
    df = pd.read_csv(io.BytesIO(raw), float_precision="round_trip")
    masks = pd.DataFrame(
        json.loads(
            b.checked(
                out / "masks.json",
                "ecac1458a0ee2f6f7dca2ead3e8f07786af07bea7a507528e1887034e2e09a08",
            )
        )
    )
    assert not df.duplicated(["par", "threshold", "field", "month"]).any()
    support = []
    for (group, t, why), v in masks.groupby(["group", "threshold", "reason"]):
        support.append(
            {
                "group": group,
                "threshold": t,
                "reason": why,
                "cells": len(v),
                "stations": v.par.nunique(),
            }
        )
    records, tests, patterns = grades(df)
    for name, rows, metrics in [
        (
            "errors",
            list(scores(df)),
            [
                "bias",
                "mae",
                "p95",
                "block_mae",
                *[
                    k + "_vs_" + r
                    for k in ("worse", "better", "max_increase")
                    for r in ("history", "first")
                ],
            ],
        ),
        ("grade_errors", records, ["mae", "p95"]),
        ("gradient", tests, ["scaled_mae"]),
        ("poor", patterns, ["scaled_mae"]),
        ("eligibility", support, []),
    ]:
        table = pd.DataFrame(rows)
        table.to_csv(out / (name + ".private.csv"), index=False)
        if metrics:
            suppress(table, name, metrics)
        table.to_csv(out / (name + ".csv"), index=False, float_format="%.9g")
    results = rain_gate(df)
    (out / "gates.json").write_text(
        json.dumps(results, indent=2, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("name", choices=["transfer", "recheck"])
    summarize(b.HOME / parser.parse_args().name)
