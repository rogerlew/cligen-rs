"""A4c offline study profile. No validation source in this generation path."""

from bisect import bisect_left, bisect_right
from collections import Counter
from datetime import date
import json
import math
from pathlib import Path
import sys

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

from control import packed, read
from preflight import BASE, CASES, HERE, check, companion, sha, solar

PROFILE = "a4c_prism_joint_v1"
SEED = 20261224


def rank(depths, p):
    if p == 0:
        return None, "dry"
    check(p > 0 and math.isfinite(p) and len(depths) > 0, "wet support")
    if p < depths[0]:
        return 0.0, "below"
    if p > depths[-1]:
        return 1.0, "above"
    lft, rgt = bisect_left(depths, p), bisect_right(depths, p)
    return ((lft + 1 + rgt) / 2 if rgt > lft else lft) / len(depths), "within"


def order(query, ranks, prior, history, scale):
    distance = np.zeros(len(ranks))
    if prior is not None:
        distance += np.mean(((history - prior) / scale) ** 2, axis=1)
    if query is not None:
        distance += 12 * (ranks - query) ** 2
    return np.argsort(distance, kind="stable")


def realized(ratio):
    return min(1.0, ratio)


class Bank:
    def __init__(self):
        meta, donors = companion()
        self.digest = meta["logical_sha256"]
        self.centers = {
            (s["month"], s["wet"]): np.asarray(s["center"]) for s in meta["support"]
        }
        self.maxima = solar()
        self.residual = np.array(
            [[r["residual_" + name] for name in meta["components"]] for r in donors]
        )
        self.scale = self.residual.std(axis=0)
        check(np.all(self.scale > 0), "constant feature")
        self.depths = {}
        self.pool = {}
        for m, w in self.centers:
            idx = [
                i for i, r in enumerate(donors) if (r["date"].month, r["wet"]) == (m, w)
            ]
            if w:
                self.depths[m] = sorted(donors[i]["rain_mm"] for i in idx)
            for lag in (False, True):
                ids = [i for i in idx if not lag or donors[i]["lag_index"] is not None]
                check(len(ids) > 0, "empty context")
                previous = (
                    self.residual[[donors[i]["lag_index"] for i in ids]]
                    if lag
                    else None
                )
                self.pool[m, w, lag] = (
                    ids,
                    np.array([donors[i]["wet_rank"] for i in ids]),
                    previous,
                )

    def project(self, src, prior, word):
        m = src["month"]
        day = date(src["year"], m, src["day_of_month"])
        q, category = rank(self.depths[m], src["precip_mm"])
        wet = q is not None
        ids, ranks, prev = self.pool[m, wet, prior is not None]
        ordered = order(q, ranks, prior, prev, self.scale)
        k = len(ids) if prior is None and not wet else math.ceil(math.sqrt(len(ids)))
        i = ids[ordered[(word * k) >> 64]]
        center = self.centers[m, wet]
        mid, spread, ratio, td, a, b = center + self.residual[i]
        lo, hi = mid - spread / 2, mid + spread / 2
        energy = realized(ratio) * self.maxima[day.timetuple().tm_yday]
        check(
            all(map(math.isfinite, [lo, hi, ratio, energy, td, a, b]))
            and -237.3 < lo <= hi
            and td > -237.3
            and energy >= 0
            and 0 <= a <= b,
            "physical domain",
        )
        out = dict(
            src,
            generation_profile=PROFILE,
            tmin_c=lo,
            tmax_c=hi,
            tdew_c=td,
            solar_langley_day=energy / 0.04184,
            humidity_method="linear_vpd_v1",
            rhmin_pct=None,
            rhmax_pct=None,
            vpdmin_pa=a,
            vpdmax_pa=b,
            source_observed=False,
            donor_index=i,
            unbounded_ratio=ratio,
            depth_category=category,
        )
        prior = self.residual[i].copy()
        prior[2] = realized(ratio) - center[2]
        return out, prior


def encode(obj):
    return json.dumps(
        obj, sort_keys=True, separators=(",", ":"), allow_nan=False
    ).encode()


def run(bank, folder, index):
    rows, parent = read(folder, index)
    seed = SEED + index
    identity = dict(
        profile=PROFILE,
        parent=parent["parent"],
        parent_sha256=parent["parent_sha256"],
        process_sha256=parent["process_sha256"],
        fit_sha256=bank.digest,
        seed=seed,
        rng="NumPy 1.26.0 PCG64",
        algorithm_sha256=sha(Path(__file__).read_bytes()),
    )
    run_id = sha(encode(identity))
    stream = np.random.PCG64(seed)
    output = []
    prior = None
    for row in rows:
        new, prior = bank.project(row, prior, int(stream.random_raw()))
        new["run_id"] = run_id
        output.append(new)
    source = pq.read_schema(folder / "weather.cli.parquet")
    schema = pa.schema(
        [pa.field(f.name, f.type, f.nullable) for f in source]
        + [
            pa.field("donor_index", pa.int32(), False),
            pa.field("unbounded_ratio", pa.float64(), False),
            pa.field("depth_category", pa.string(), False),
        ],
        metadata={b"a4c.study": encode(identity)},
    )
    table = pa.Table.from_pylist(output, schema=schema)
    path = folder / "joint.study.parquet"
    check(not path.exists(), "existing output")
    pq.write_table(table, path, compression="zstd")
    stored = pq.read_table(path)
    check(
        stored.schema.equals(schema, check_metadata=True)
        and stored.to_pylist() == output,
        "readback",
    )
    for j, (before, after) in enumerate(zip(rows, stored.to_pylist(), strict=True)):
        check(packed(before) == packed(after), f"protected change day {j + 1}")
    return dict(
        **identity,
        run_id=run_id,
        parquet_sha256=sha(path.read_bytes()),
        days=len(rows),
        protected_sha256=parent["protected_sha256"],
        stream_end=stream.state,
        depth_counts=dict(Counter(r["depth_category"] for r in output)),
        solar_limit=sum(int(r["unbounded_ratio"] > 1) for r in output),
    )


def fixtures():
    v = json.loads((HERE / "fixtures.json").read_bytes())
    check(np.__version__ == "1.26.0", "numpy version")
    for p, q, c in v["queries"]:
        check(rank(v["depths"], p) == (q, c), "rank fixture")
    stream = np.random.PCG64(SEED)
    check(
        [int(stream.random_raw()) for _ in range(4)] == v["first_words"],
        "stream fixture",
    )
    idx = order(
        0.5,
        np.array(v["wet_ranks"]),
        np.array(v["prior"]),
        np.array(v["predecessors"]),
        np.ones(6),
    )
    check(list(idx) == v["unit_scale_order_at_half_rank"], "distance fixture")
    check(realized(v["solar_limit"][0]) == v["solar_limit"][1], "bound fixture")
    try:
        rank([], 1)
    except ValueError:
        return
    raise AssertionError("empty support accepted")


if __name__ == "__main__":
    fixtures()
    bank = Bank()
    out = BASE / sys.argv[1]
    summary = {name: run(bank, out / name, i) for i, name in enumerate(CASES)}
    (out / "seal.json").write_text(json.dumps(summary, sort_keys=True, indent=2) + "\n")
