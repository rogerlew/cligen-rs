"""Reconstruct donor eligibility, draw, output, and end state from the sealed files."""

from datetime import date
import json
from math import isqrt
import sys

import numpy as np
import pyarrow.parquet as pq

from control import packed, read
from preflight import BASE, CASES, HERE, check, companion, sha, solar


def audit(folder, i, manifest, meta, donors):
    baseline, identity = read(folder, i)
    file = folder / "joint.study.parquet"
    check(sha(file.read_bytes()) == manifest["parquet_sha256"], "study digest")
    check(
        manifest["algorithm_sha256"] == sha((HERE / "joint.py").read_bytes()),
        "algorithm drift",
    )
    data = pq.read_table(file)
    bound = data.schema.metadata[b"a4c.study"]
    check(
        sha(bound) == manifest["run_id"]
        and json.loads(bound).items() <= manifest.items(),
        "study identity",
    )
    check(
        identity["process_sha256"] == manifest["process_sha256"]
        and identity["parent"] == manifest["parent"],
        "parent drift",
    )
    check(
        manifest["fit_sha256"] == meta["logical_sha256"]
        and manifest["seed"] == 20261224 + i,
        "method binding",
    )
    maxima = solar()
    components = meta["components"]
    res = np.array([[v["residual_" + c] for c in components] for v in donors])
    std = res.std(axis=0)
    periods = np.array([v["date"].month for v in donors])
    rain = np.array([v["rain_mm"] for v in donors])
    ok = np.array([v["lag_index"] is not None for v in donors])
    centers = {(c["month"], c["wet"]): c["center"] for c in meta["support"]}
    rank = np.array([v["wet_rank"] or 0.0 for v in donors])
    rng = np.random.PCG64(20261224 + i)
    draws = rng.random_raw(len(baseline))
    check(rng.state == manifest["stream_end"], "draws")
    prior = None
    chosen = set()
    for j, (row, src) in enumerate(zip(data.to_pylist(), baseline, strict=True)):
        check(
            packed(src) == packed(row)
            and row["station_parameter_set_sha256"]
            == src["station_parameter_set_sha256"],
            f"protected {j}",
        )
        check(
            row["run_id"] == manifest["run_id"]
            and row["generation_profile"] == "a4c_prism_joint_v1"
            and not row["source_observed"]
            and row["humidity_method"] == "linear_vpd_v1"
            and row["rhmin_pct"] is None
            and row["rhmax_pct"] is None,
            "output semantics",
        )
        m = row["month"]
        p = row["precip_mm"]
        wet = p > 0
        group = (periods == m) & ((rain > 0) == wet)
        pool = np.flatnonzero(group & ok if j else group)
        scores = np.zeros(len(pool))
        category = "dry"
        if wet:
            wet_depths = rain[group]
            category = (
                "below"
                if p < wet_depths.min()
                else "above"
                if p > wet_depths.max()
                else "within"
            )
            count = np.count_nonzero(wet_depths == p)
            q = (
                np.count_nonzero(wet_depths < p) + ((count + 1) / 2 if count else 0)
            ) / len(wet_depths)
            scores += 12 * (q - rank[pool]) ** 2
        check(category == row["depth_category"], "depth flag")
        if j:
            # Every admitted lag is the preceding row in the date-ordered companion.
            scores += np.sum(((res[pool - 1] - prior) / std) ** 2, axis=1) / 6
        nearest = pool[np.lexsort((pool, scores))]
        limit = len(pool) if not j and not wet else 1 + isqrt(len(pool) - 1)
        d = row["donor_index"]
        check(d == nearest[int(draws[j]) * limit // 2**64], f"draw mismatch {j}")
        chosen.add(d)
        center = centers[m, wet]
        mid, dtr, ratio, td, a, b = res[d] + center
        ordinal = (
            date(row["year"], m, row["day_of_month"]) - date(row["year"], 1, 1)
        ).days + 1
        actual = (
            row["tmin_c"],
            row["tmax_c"],
            row["solar_langley_day"],
            row["tdew_c"],
            row["vpdmin_pa"],
            row["vpdmax_pa"],
            row["unbounded_ratio"],
        )
        check(
            actual
            == (
                mid - dtr / 2,
                mid + dtr / 2,
                min(1.0, ratio) * maxima[ordinal] / 0.04184,
                td,
                a,
                b,
                ratio,
            ),
            "reconstruction",
        )
        prior = res[d].copy()
        prior[2] = min(1.0, ratio) - center[2]
    return dict(
        days=len(draws),
        distinct_donors=len(chosen),
        protected_sha256=identity["protected_sha256"],
        mismatches=0,
    )


if __name__ == "__main__":
    seal = json.loads((HERE / "seal.json").read_bytes())
    meta, donors = companion()
    results = {
        case: audit(BASE / sys.argv[1] / case, i, seal[case], meta, donors)
        for i, case in enumerate(CASES)
    }
    print(json.dumps(results, indent=2))
