"""Apply a committed decision to grid predictors. Matched fit errors annotate flags only."""

import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import pandas as pd
import pyarrow as pa
import pyarrow.parquet as pq
from climate import GROUPS, RECORD, SCALE, SEASON, P, T, legacy, stats, weights
from develop import save_json
from inputs import SOURCES, Snapshot, verified
from preflight import HERE

GRADES = "ABCDEU"
MONTHS = np.arange(1, 13)
MISSING = np.full(12, np.nan)
ZERO = np.zeros(12, int)
TRIALS = [
    ("P", "positive"),
    ("P", "mm1"),
    ("T", "native"),
    ("S", "native"),
    ("H", "native"),
]


def unresolved(site):
    issues = set(site["location"].split("|")) & {
        "duplicate",
        "identity",
        "header",
        "terrain",
        "no_epoch",
    }
    if float(site["ghcn_max_km"]) >= 10:
        issues.add("distance")
    return "|".join(sorted(issues))


def grade(score, years, limited, elevation):
    return np.select(
        [
            (score > 2) | elevation,
            (score > 1) | limited,
            (score <= 0.5) & (years >= 24),
        ],
        ["D", "C", "A"],
        default="B",
    )


def local_errors(fit, choice):
    frame = pd.read_parquet(fit / "matched.parquet")
    selected = frame.group.eq("P") & choice["rain"]
    selected |= frame.field.isin(T[:2]) & choice["temperature"]
    errors = {}
    for (par, k, threshold), g in frame.assign(
        first_error=frame["first"] - frame.point,
        final_error=frame.trial.where(selected, frame["first"]) - frame.point,
    ).groupby(["par", "field", "threshold"]):
        values = g.set_index("month")[["years", "first_error", "final_error"]].reindex(
            MONTHS
        )
        errors[par, k, threshold] = values.to_numpy().T
    return errors


def split(grids, group, mm1, delta, kind):
    left, right = [stats(grids, group, mm1=mm1, half=i) for i in (0, 1)]
    enough = left.ok(8, 10) & right.ok(8, 10)
    result = right.blend(delta, kind) - left.blend(delta, kind)
    result[~enough] = np.nan
    return result


def effective(st, w, k):
    mass = np.repeat(w[:, None], 12, axis=1)
    if k in P[:5]:
        col = 0 if k in P[:3] else (1 if k == "ww" else 2)
        mass *= st.counts[:, :, col]
        total = mass.sum(0)
        mass /= np.where(total > 0, total, 1)
    return mass


def group_rows(site, grids, delta, hist, group, threshold):
    par = site["par"]
    conflict = unresolved(site)
    mm1 = threshold == "mm1"
    st = stats(grids, group, mm1=mm1)
    ids = st.ids if st else []
    ok = st.ok(24) if st else np.zeros(12, bool)
    use = ok & (not conflict)
    if st:
        adjusted = st.adjusted(delta)
        spread = np.ptp(adjusted, axis=0) if len(ids) > 1 else None
        years, days, bits = st.years, st.days, st.bits
        why = np.where(years < 24, "short_record", "rain_denominator_or_variance")
    else:
        spread = None
        years = days = bits = ZERO
        why = np.full(12, "no_direct_grid")
    unsupported = np.full(12, conflict) if conflict else why
    versions = {}
    for version in ("first", "final"):
        kind = (
            "rain"
            if version == "final" and group == "P" and choice["rain"]
            else "family"
        )
        if st:
            prediction = st.blend(delta, kind)
            terrain = prediction - st.blend(delta, kind, False)
            if version == "final" and group == "T":
                prediction[:, :2] += np.array([choice["shifts"][s] for s in SEASON])[
                    :, None
                ]
            versions[version] = (
                weights(ids, kind),
                prediction,
                terrain,
                split(grids, group, mm1, delta, kind),
            )
    for j, k in enumerate(GROUPS[group]):
        original = k in hist and not mm1
        fallback = "E" if original and not conflict else "U"
        fit_y, first_err, final_err = errors.get((par, k, threshold), (MISSING,) * 3)
        width = spread[:, j] if spread is not None else MISSING
        rec = {
            "par": np.repeat(par, 12),
            "field": np.repeat(k, 12),
            "month": MONTHS,
            "threshold": np.repeat(threshold, 12),
            "record": np.full(12, RECORD.get(k, 0)),
            "reason": np.where(use, "estimate", unsupported),
            "years": years,
            "bits": bits,
            "days": days,
            "grids": np.full(12, len(ids)),
            "historical": hist[k] if original else MISSING,
            "spread": width,
            "fit_years": fit_y,
        }
        for i, name in enumerate(SOURCES):
            supplied = i in ids
            idx = ids.index(i) if supplied else None
            rec[name] = st.values[idx, :, j] if supplied else MISSING
            rec[name + "_adjusted"] = adjusted[idx, :, j] if supplied else MISSING
            rec[name + "_dz"] = np.full(12, delta[i]) if supplied else MISSING
            for col, label in enumerate(["wet", "prior_wet", "prior_dry"]):
                rec[name + "_" + label] = (
                    st.counts[idx, :, col] if supplied and group == "P" else MISSING
                )
        for version, residual in [("first", first_err), ("final", final_err)]:
            if st:
                base, prediction, terrain, variation = versions[version]
                w = effective(st, base, k)
                shift = terrain[:, j]
                change = variation[:, j]
                pred = prediction[:, j]
            else:
                shift = change = pred = MISSING
            for i, name in enumerate(SOURCES):
                index = ids.index(i) if i in ids else None
                rec[version + "_mass_" + name] = (
                    np.where(use, base[index], 0.0) if i in ids else ZERO
                )
                rec[version + "_weight_" + name] = (
                    np.where(use, w[index], 0.0) if i in ids else ZERO
                )
            score = np.fmax.reduce(np.abs([shift, change, width, residual])) / SCALE[k]
            limited = (
                (len(ids) < 2) | (site["location"] != "candidate") | np.isnan(change)
            )
            elevation = "elevation" in site["location"].split("|")
            flag = grade(score, fit_y, limited, elevation)
            rec[version + "_flag"] = np.where(use, flag, fallback)
            rec[version] = np.where(use, pred, np.nan)
            rec[version + "_score"] = np.where(use, score, np.nan)
            rec[version + "_error"] = residual
            rec[version + "_split"] = change
            rec[version + "_terrain"] = shift
        yield rec


def station(par):
    site = snapshot.stations[par]
    raw, grids, delta, point, reads = snapshot.load(par)
    assert point is None
    hist = legacy(raw)
    chunks = [
        r
        for group, threshold in TRIALS
        for r in group_rows(site, grids, delta, hist, group, threshold)
    ]
    cols = {k: np.concatenate([r[k] for r in chunks]) for k in chunks[0]}
    lines = raw.splitlines()
    assert not lines[82].strip()
    orig = np.array(
        [
            [float(line[j : j + 6].replace(b" ", b"")) for j in range(8, 80, 6)]
            for line in lines[3:82]
        ]
    )
    assert orig.shape == (79, 12) and np.isfinite(orig).all()
    conflict = unresolved(site)
    metadata = {
        "par": par,
        "sha256": site["par_sha256"],
        "header_grade": "U" if conflict else "E",
        "header_reason": conflict or "preserved_metadata",
        **{f"record_{i}": lines[i - 1] for i in (1, 2, 3, 83)},
    }
    return cols, orig, metadata, reads


def run(fit, out):
    global snapshot, choice, errors
    snapshot = Snapshot(False)
    receipt = json.loads((HERE / "fit_receipt.json").read_bytes())
    for name, sha in receipt["digests"].items():
        verified(fit, name, sha)
    assert (fit / "decision.json").read_bytes() == (HERE / "decision.json").read_bytes()
    choice = json.loads((HERE / "decision.json").read_bytes())
    errors = local_errors(fit, choice)
    assert {key[0] for key in errors} <= set(snapshot.fit)
    out.mkdir(parents=True, exist_ok=False)
    history = []
    metadata = []
    reads = {}
    batch = []
    writer = None
    # Linux fork shares the checked manifest and fit-only diagnostic lookup.
    with ProcessPoolExecutor(6) as pool:
        for n, (cols, orig, station_info, access) in enumerate(
            pool.map(station, snapshot.keys, chunksize=4), 1
        ):
            history.append(orig)
            metadata.append(station_info)
            reads.update(access)
            batch.append(cols)
            if len(batch) == 32 or n == len(snapshot.keys):
                table = pa.table(
                    {
                        k: pa.array(
                            np.concatenate([r[k] for r in batch]), from_pandas=True
                        )
                        for k in cols
                    }
                )
                if writer is None:
                    writer = pq.ParquetWriter(
                        out / "details.parquet", table.schema, compression="zstd"
                    )
                writer.write_table(table)
                batch.clear()
    writer.close()
    old = pd.DataFrame(np.vstack(history), columns=[f"slot_{i}" for i in MONTHS])
    old["par"] = np.repeat(snapshot.keys, 79)
    old["record"] = np.tile(np.arange(4, 83), len(snapshot.keys))
    old.to_parquet(out / "history.parquet", index=False, compression="zstd")
    pd.DataFrame(metadata).to_parquet(
        out / "metadata.parquet", index=False, compression="zstd"
    )
    save_json(out / "grid_reads.json", reads)
    print(len(history), "stations", len(reads), "verified application inputs")


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]))
