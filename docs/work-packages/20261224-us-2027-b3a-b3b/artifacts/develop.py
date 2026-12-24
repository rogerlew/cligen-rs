"""Compare fixed rules and test two corrections only on held-out fit blocks."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd
from climate import GROUPS, SCALE, SEASON, P, T, legacy, stats
from inputs import SOURCES, Snapshot, digest

BASELINES = [
    "historical",
    *SOURCES,
    "median",
    "equal",
    "family",
    "terrain_equal",
    "first",
]
METHODS = BASELINES + ["trial"]
ENDPOINT = ["group", "threshold", "field"]


def matched(site, original, grids, delta, point):
    hist = legacy(original)
    rows = []
    for group, threshold in [
        ("P", "positive"),
        ("P", "mm1"),
        ("T", "native"),
        ("H", "native"),
    ]:
        st = stats(grids, group, point, threshold == "mm1")
        if st is None:
            continue
        v = st.values[:-1]
        methods = {
            **{SOURCES[i]: raw for i, raw in zip(st.ids, v)},
            "median": np.median(v, axis=0),
            "equal": st.blend(delta, "equal", False),
            "family": st.blend(delta, terrain=False),
            "terrain_equal": st.blend(delta, "equal"),
            "first": st.blend(delta),
        }
        if group == "P":
            methods["trial"] = st.blend(delta, "rain")
        for m in np.flatnonzero(st.ok(10)):
            for j, k in enumerate(GROUPS[group]):
                rows.append(
                    dict(
                        par=site["par"],
                        block=site["block"],
                        group=group,
                        field=k,
                        month=m + 1,
                        season=SEASON[m],
                        threshold=threshold,
                        terrain="high" if float(site["ned_relief_m"]) >= 100 else "low",
                        support="24+" if st.years[m] >= 24 else "10-23",
                        years=st.years[m],
                        bits=st.bits[m],
                        days=st.days[m],
                        point=st.values[-1, m, j],
                        historical=hist[k][m]
                        if k in hist and threshold != "mm1"
                        else None,
                        **{name: value[m, j] for name, value in methods.items()},
                    )
                )
    return rows


def correction(train):
    if len(train) < 10:
        return 0.0
    return float(np.clip(-0.5 * np.median(train), -0.5, 0.5))


def crossfit(frame, blocks):
    temp = frame[frame.field.isin(T[:2])]
    errors = (temp["first"] - temp.point).groupby([temp.season, temp.block]).mean()
    shifts = {}
    audit = []
    for season in sorted(set(SEASON)):
        group = errors.loc[season]
        for block in [*blocks, "deploy"]:
            train = group.drop(index=block, errors="ignore")
            shift = correction(train.values)
            audit.append(
                {
                    "season": season,
                    "held_out": block,
                    "training": "|".join(train.index),
                    "blocks": len(train),
                    "shift": shift,
                }
            )
            shifts[season, block] = shift
    frame.loc[temp.index, "trial"] = temp["first"] + [
        shifts[s, b] for s, b in zip(temp.season, temp.block)
    ]
    return pd.DataFrame(audit)


def summarize(part, name):
    pred = part[name]
    err = (pred - part.point).dropna()
    if err.empty:
        return {}
    block = err.abs().groupby(part.block).mean()
    return {
        "method": name,
        "n": len(err),
        "sites": part.loc[err.index, "par"].nunique(),
        "blocks": len(block),
        "mae": err.abs().mean(),
        "block_mae": block.mean(),
        "bias": err.mean(),
        "p95": err.abs().quantile(0.95),
    }


def report(df):
    rows = []
    for strata in ([], ["season"], ["terrain"], ["support"]):
        for key, group in df.groupby(ENDPOINT + strata):
            for name in METHODS if not strata else ["first", "trial"]:
                rec = summarize(group, name)
                if rec:
                    rows.append(dict(zip(ENDPOINT + strata, key), **rec))
    return pd.DataFrame(rows)


def trial_stats(part, keys):
    change = part.assign(
        before=(part["first"] - part.point).abs(), after=(part.trial - part.point).abs()
    )
    change["worse"] = change.after > change.before
    change["better"] = change.after < change.before
    change["delta"] = change.after - change.before
    return change.groupby(keys, as_index=False).agg(
        n=("par", "size"),
        before=("before", "mean"),
        after=("after", "mean"),
        worse=("worse", "sum"),
        better=("better", "sum"),
        worst_delta=("delta", "max"),
    )


def decide(part, fields):
    assert set(part.field) == set(fields) and part.trial.notna().all()
    b = trial_stats(part, ["field", "block"])
    first = b.groupby("field").before.mean()
    trial = b.groupby("field").after.mean()
    base = (first / pd.Series(SCALE)[first.index]).mean()
    new = (trial / pd.Series(SCALE)[trial.index]).mean()
    gain = 1 - new / base
    change = (b.after - b.before) / b.field.map(SCALE)
    wins = change.groupby(b.block).mean() < 0
    tail = lambda name: (
        (part[name] - part.point).abs().groupby(part.field).quantile(0.95)
    )
    mae_limit = trial > first * 1.05
    tail_limit = tail("trial") > tail("first") * 1.1
    ok = (
        b.groupby("field").size().min() >= 10
        and gain >= 0.02
        and wins.mean() > 0.5
        and not (mae_limit | tail_limit).any()
    )
    return {
        "pass_gate": bool(ok),
        "blocks": len(wins),
        "won": int(wins.sum()),
        "scaled_before": base,
        "scaled_after": new,
        "relative_gain": gain,
        "mae_regressions": list(first.index[mae_limit]),
        "tail_regressions": list(first.index[tail_limit]),
    }


def decisions(df, audit):
    trials = {}
    for name, fields in [("positive", P), ("mm1", P), ("native", T[:2])]:
        part = df[df.field.isin(fields) & (df.threshold == name)]
        trials[name] = decide(part, fields)
    use = trials["native"]["pass_gate"]
    offsets = {
        r.season: r.shift if use else 0.0
        for r in audit.itertuples()
        if r.held_out == "deploy"
    }
    return {
        "version": "B3.1",
        "trials": trials,
        "rain": all(trials[k]["pass_gate"] for k in ("positive", "mm1")),
        "temperature": use,
        "shifts": offsets,
    }


def save_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, allow_nan=False) + "\n")


def run(out):
    snap = Snapshot(True)
    out.mkdir(parents=True, exist_ok=False)
    rows = []
    reads = {}
    for par in snap.keys:
        raw, grids, delta, point, access = snap.load(par)
        rows.extend(matched(snap.stations[par], raw, grids, delta, point))
        reads.update(access)
    df = pd.DataFrame(rows)
    blocks = sorted({snap.stations[p]["block"] for p in snap.keys})
    assert len(blocks) == 42
    audit = crossfit(df, blocks)
    for r in audit.itertuples():
        assert r.held_out not in r.training.split("|")
    audit.to_csv(out / "training.csv", index=False)
    df.to_parquet(out / "matched.parquet", index=False, compression="zstd")
    report(df).to_csv(out / "scores.csv", index=False)
    changed = df[df.trial.notna()]
    trial_stats(changed, ENDPOINT + ["block"]).to_csv(out / "blocks.csv", index=False)
    trial_stats(changed, ENDPOINT + ["season", "terrain", "support"]).to_csv(
        out / "strata.csv", index=False
    )
    choice = decisions(df, audit)
    save_json(out / "decision.json", choice)
    save_json(out / "fit_reads.json", reads)
    save_json(
        out / "fit_receipt.json",
        {
            "fit": len(snap.fit),
            "blocks": len(blocks),
            "compared": df.par.nunique(),
            "rows": len(df),
            "read_files": len(reads),
            "digests": {p.name: digest(p.read_bytes()) for p in sorted(out.iterdir())},
        },
    )
    print(json.dumps(choice, indent=2))


if __name__ == "__main__":
    run(Path(sys.argv[1]))
