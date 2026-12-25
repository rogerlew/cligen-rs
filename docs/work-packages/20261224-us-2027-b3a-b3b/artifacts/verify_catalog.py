"""Verify private detail, publish compact field and station dispositions, no daily values."""

import csv
import json
import sys
from collections import Counter
from pathlib import Path

import numpy as np
import pandas as pd
from catalog import GRADES, TRIALS, unresolved
from climate import GROUPS, RECORD, SEASON, P, T, convert
from develop import save_json
from inputs import MANIFEST, SELECTORS, SOURCES, Snapshot, digest, point_name, selector


def verify_reads(fit, app, snap):
    expected = {f"us/{key}": site["par_sha256"] for key, site in snap.stations.items()}
    fitted = {}
    for key in snap.keys:
        if key in snap.fit:
            fitted["us/" + key] = expected["us/" + key]
            name = point_name(snap.fit, key)
            fitted[name] = snap.hashes[name]
        for src, g in zip(SOURCES, snap.grids):
            if g[key]["status"] == "sampled":
                name = f"normalized/{src}/{key}.parquet"
                expected[name] = snap.hashes[name]
                if key in snap.fit:
                    fitted[name] = snap.hashes[name]
    assert json.loads((fit / "fit_reads.json").read_bytes()) == fitted
    assert json.loads((app / "grid_reads.json").read_bytes()) == expected
    return {
        "fit_inputs": len(fitted),
        "catalog_inputs": len(expected),
        "point_files": len(snap.fit),
        "nonfit_point_files": 0,
    }


def verify_detail(df, old, meta, snap):
    assert list(meta.par) == snap.keys and meta.sha256.tolist() == [
        s["par_sha256"] for s in snap.stations.values()
    ]
    assert np.array_equal(old.par, np.repeat(meta.par, 79))
    assert np.array_equal(old.record, np.tile(np.arange(4, 83), len(meta)))
    assert np.isfinite(old.iloc[:, :12].values).all()
    expected = [(k, t, m) for g, t in TRIALS for k in GROUPS[g] for m in range(1, 13)]
    assert np.array_equal(df.par, np.repeat(meta.par, len(expected)))
    for col, values in zip(["field", "threshold", "month"], zip(*expected)):
        assert np.array_equal(df[col], np.tile(values, len(meta)))
    assert df.years.eq(df.bits.map(int.bit_count)).all()
    assert df.record.eq(df.field.map(RECORD).fillna(0)).all()
    assert (
        not df.loc[~df.par.isin(snap.fit), ["fit_years", "first_error", "final_error"]]
        .notna()
        .any()
        .any()
    )
    for k, r in RECORD.items():
        row = df[(df.field == k) & (df.threshold != "mm1")]
        original = old[old.record == r].iloc[:, :12].values.ravel()
        np.testing.assert_array_equal(row.historical, convert(k, original))
    for src in SOURCES:
        raw = df[src].to_numpy()
        adjusted = df[src + "_adjusted"].to_numpy()
        delta = df[src + "_dz"].to_numpy()
        expected = np.where(
            df.field.isin(T[:2]), raw - 0.003 * np.clip(delta, -200, 200), raw
        )
        np.testing.assert_allclose(adjusted, expected, atol=1e-12)
    ok = df.reason.eq("estimate")
    assert (df.loc[ok, "years"] >= 24).all()
    vals = df[[s + "_adjusted" for s in SOURCES]].values
    assert df.loc[df.grids < 2, "spread"].isna().all()
    for v in ("first", "final"):
        pred = df[v].values
        assert np.array_equal(np.isfinite(pred), ok)
        assert np.array_equal(df[v + "_flag"].isin(list("ABCD")), ok)
        assert np.array_equal(
            df[v + "_flag"].eq("E"),
            ~ok
            & df.historical.notna()
            & ~df.par.isin(meta.loc[meta.header_grade.eq("U"), "par"]),
        )
        for col in ("mass", "weight"):
            w = df[[v + "_" + col + "_" + s for s in SOURCES]].values
            assert (w >= 0).all()
            np.testing.assert_allclose(w.sum(1), ok.astype(float), atol=1e-12)
            assert not ((w > 0) & ~np.isfinite(vals)).any()
        linear = ok & ~df.field.isin(["p_sd", "p_skew"])
        np.testing.assert_allclose(
            np.nansum(w * vals, axis=1)[linear], pred[linear], atol=1e-11
        )
        prob = df.field.isin(["ww", "wd", "wet"]) & ok
        assert df.loc[prob, v].between(0, 1).all()
        for t in ("positive", "mm1"):
            rain = df[df.threshold == t][v].values.reshape(len(meta), 7, 12)
            assert (np.isfinite(rain) == np.isfinite(rain[:, 0:1])).all()
            np.testing.assert_allclose(rain[:, 0] * rain[:, 5], rain[:, 6], atol=1e-12)
        assert (
            df.loc[df.field == "tmax", v].fillna(0).values
            >= df.loc[df.field == "tmin", v].fillna(0).values
        ).all()
    other = ~df.field.isin(P)
    np.testing.assert_array_equal(df.loc[other, "first"], df.loc[other, "final"])


def sensitivity(df, out):
    """Compare paired station-months only. Both thresholds must pass."""
    rain = df[df.field.isin(P)]
    rows = []
    for v in ("first", "final"):
        paired = rain.pivot(
            index=["par", "month", "field"], columns="threshold", values=v
        )
        for k, s in paired.groupby(level="field"):
            diff = (s.mm1 - s.positive).dropna()
            rows.append(
                {
                    "pass": v,
                    "field": k,
                    "positive": s.positive.count(),
                    "mm1": s.mm1.count(),
                    "paired": len(diff),
                    "median_change": diff.median(),
                    "p95_abs_change": diff.abs().quantile(0.95),
                }
            )
    pd.DataFrame(rows).to_csv(out / "sensitivity.csv", index=False)


def summaries(df, meta, snap, out):
    sensitivity(df, out)
    primary = df[(df.record > 0) & (df.threshold != "mm1")].copy()
    assert len(primary) == len(meta) * 144
    # Every field record carries 12 flags. Historical records inherit E/U.
    observed = primary.sort_values(["par", "record", "month"])
    ordered = sorted(RECORD, key=RECORD.get)
    assert observed.par.unique().tolist() == sorted(snap.keys)
    results = {}
    for v in ("first", "final"):
        results[v] = observed[v + "_flag"].values.reshape(len(meta), 12, 12)
    summaries = []
    flags = []
    for idx, par in enumerate(sorted(snap.keys)):
        site = snap.stations[par]
        issue = unresolved(site)
        default = "U" if issue else "E"
        row = {
            "par": par,
            "role": site["role"],
            "location": site["location"],
            "header": default,
            "reason": issue or "preserved_metadata",
            "independent": "unproven",
        }
        entry = {"par": par, "other_records": default}
        for v, values in results.items():
            codes = values[idx]
            counts = Counter(codes.ravel())
            counts[default] += 67 * 12
            row.update({v + "_" + c: counts[c] for c in GRADES})
            weak = []
            for k, c in zip(ordered, codes):
                entry[v + "_" + k] = "".join(c)
                if "D" in c:
                    weak.append(k)
            row[v + "_D_fields"] = "|".join(weak)
            row[v + "_weakest"] = "|".join(
                k for k, c in zip(ordered, codes) if codes.max() in c
            )
            row[v + "_weakest_grade"] = codes.max()
        flags.append(entry)
        summaries.append(row)
    stations = pd.DataFrame(summaries)
    stations.to_csv(out / "stations.csv", index=False)
    pd.DataFrame(flags).to_csv(out / "flags.csv", index=False)
    primary.groupby(["field", "reason", "first_flag", "final_flag"]).size().reset_index(
        name="slots"
    ).to_csv(out / "changes.csv", index=False)
    primary["season"] = np.array(SEASON)[primary.month - 1]
    relief = {
        k: (
            "unknown"
            if not r["ned_relief_m"]
            else "high"
            if float(r["ned_relief_m"]) >= 100
            else "low"
        )
        for k, r in snap.stations.items()
    }
    primary["relief"] = primary.par.map(relief)
    primary.groupby(
        ["field", "season", "relief", "grids", "final_flag"]
    ).size().reset_index(name="slots").to_csv(out / "patterns.csv", index=False)
    diag = []
    for (k, t), g in df[df.reason.eq("estimate")].groupby(["field", "threshold"]):
        for name in ("spread", "final_terrain", "final_split", "final_error"):
            x = g[name].abs().dropna()
            diag.append(
                [
                    k,
                    t,
                    name,
                    len(g),
                    len(x),
                    len(g) - len(x),
                    x.median() if len(x) else None,
                    x.quantile(0.95) if len(x) else None,
                ]
            )
    pd.DataFrame(
        diag,
        columns=[
            "field",
            "threshold",
            "diagnostic",
            "estimated",
            "available",
            "missing",
            "median_abs",
            "p95_abs",
        ],
    ).to_csv(out / "uncertainty.csv", index=False)
    return {
        "stations": len(stations),
        "monthly_and_cdf_slots": len(stations) * 948,
        "candidate_slots": len(primary),
        "diagnostic_slots": len(df) - len(primary),
        "unresolved_sites": int((stations.header == "U").sum()),
        "fields": ordered,
        **{
            v: {
                "all": {c: int(stations[v + "_" + c].sum()) for c in GRADES},
                "candidate": dict(Counter(primary[v + "_flag"])),
            }
            for v in results
        },
        "stations_with_D": int((stations.final_D > 0).sum()),
        "worse_flags": int((primary.final_flag > primary.first_flag).sum()),
        "better_flags": int((primary.final_flag < primary.first_flag).sum()),
    }


def verify_public(out):
    original = selector("stations.csv")
    rows = list(csv.DictReader((out / "stations.csv").open()))
    stations = {r["par"]: r for r in rows}
    assert len(rows) == len(stations) and stations.keys() == original.keys()
    summary = json.loads((out / "coverage.json").read_bytes())
    assert summary["audit"] == SELECTORS and summary["manifest"] == MANIFEST
    assert summary["fields"] == sorted(RECORD, key=RECORD.get)
    counts = {v: Counter() for v in ("first", "final")}
    seen = set()
    for row in csv.DictReader((out / "flags.csv").open()):
        key = row["par"]
        assert key not in seen
        seen.add(key)
        station = stations[key]
        assert (
            station["role"] == original[key]["role"]
            and station["independent"] == "unproven"
        )
        assert (
            row["other_records"]
            == station["header"]
            == ("U" if unresolved(original[key]) else "E")
        )
        for v, total in counts.items():
            values = "".join(row[v + "_" + k] for k in summary["fields"])
            assert len(values) == 144 and set(values) <= set(GRADES)
            if original[key]["role"] != "fit":
                assert "A" not in values
            if row["other_records"] == "U":
                assert values == "U" * 144
            total.update(values)
            values += row["other_records"] * 804
            assert all(
                int(stations[key][v + "_" + c]) == values.count(c) for c in GRADES
            )
    assert seen == stations.keys() and len(seen) == 2765
    for v, total in counts.items():
        assert total == summary[v]["candidate"]
        assert summary[v]["all"] == {
            c: sum(int(s[v + "_" + c]) for s in rows) for c in GRADES
        }
        assert sum(summary[v]["all"].values()) == 2765 * 948


def run(fit, app, out):
    snap = Snapshot(False)
    reads = verify_reads(fit, app, snap)
    df = pd.read_parquet(app / "details.parquet")
    old = pd.read_parquet(app / "history.parquet")
    meta = pd.read_parquet(app / "metadata.parquet")
    verify_detail(df, old, meta, snap)
    out.mkdir(parents=True, exist_ok=False)
    summary = summaries(df, meta, snap, out)
    save_json(
        out / "coverage.json",
        {
            **summary,
            **reads,
            "manifest": MANIFEST,
            "audit": SELECTORS,
            "files": {p.name: digest(p.read_bytes()) for p in sorted(app.iterdir())},
        },
    )
    verify_public(out)
    print(summary)


if __name__ == "__main__":
    run(*(Path(a) for a in sys.argv[1:]))
