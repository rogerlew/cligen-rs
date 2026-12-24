"""Offline A4b-X1 fit and independent read-back checks. Fit inputs only."""

from bisect import bisect_left, bisect_right
from collections import defaultdict
from datetime import date, timedelta
from hashlib import sha256
import json
import sys

import pyarrow as pa
import pyarrow.parquet as pq
from scipy.stats import rankdata

from acquire import BASE, HERE, PILOT
from contract import COMPONENTS, SCHEMA, digest, encode, solar, check_binding
from preflight import check
from review import load

DAY = timedelta(days=1)
CELLS = [(m, w) for m in range(1, 13) for w in (False, True)]


def centers(vectors):
    totals = [0.0] * 6
    for row in vectors:
        for j, x in enumerate(row):
            totals[j] += x
    return [x / len(vectors) for x in totals] if vectors else None


def build(days, maxima):
    vectors = {}
    groups = defaultdict(list)
    for day, (rain, lo, hi, srad, td, a, b) in days.items():
        denom = maxima[day.timetuple().tm_yday]
        vectors[day] = [(hi + lo) / 2, hi - lo, srad / denom, td, a, b]
        groups[day.month, rain > 0].append(day)
    ranks = {}
    support = {}
    for cell in CELLS:
        month, wet = cell
        dates = groups[cell]
        vals = [vectors[d] for d in dates]
        amounts = sorted(days[d][0] for d in dates)
        if wet:
            for d in dates:
                x = days[d][0]
                ranks[d] = (bisect_left(amounts, x) + 1 + bisect_right(amounts, x)) / (
                    2 * len(dates)
                )
        support[cell] = dict(
            month=month,
            wet=wet,
            days=len(dates),
            years=len({d.year for d in dates}),
            lags=sum(d - DAY in days for d in dates),
            center=centers(vals),
            singleton=len(dates) == 1,
            constant=[
                COMPONENTS[i]
                for i, col in enumerate(zip(*vals))
                if min(col) == max(col)
            ],
            ge1=sum(x >= 1 for x in amounts),
            ge10=sum(x >= 10 for x in amounts),
            rank_ge095=sum(ranks.get(d, 0) >= 0.95 for d in dates),
            ratio_gt1=sum(x[2] > 1 for x in vals),
        )
    rows = []
    for i, (d, v) in enumerate(vectors.items()):
        rain = days[d][0]
        c = support[d.month, rain > 0]["center"]
        rows.append(
            [
                d.isoformat(),
                rain,
                rain > 0,
                ranks.get(d),
                i - 1 if d - DAY in days else None,
                maxima[d.timetuple().tm_yday],
                *(x - y for x, y in zip(v, c, strict=True)),
            ]
        )
    return list(support.values()), rows


def row_hash(rows):
    return sha256(b"".join(map(encode, rows))).hexdigest()


def verify(file, days, meta, maxima):
    table = pq.read_table(file)
    check(table.schema == SCHEMA and len(table) == len(days), "schema/count")
    ranks = {}
    for m in range(1, 13):
        wet = {d: x[0] for d, x in days.items() if d.month == m and x[0] > 0}
        if wet:
            ranks.update(
                zip(
                    wet,
                    rankdata(list(wet.values()), method="average") / len(wet),
                    strict=True,
                )
            )
    cells = {(s["month"], s["wet"]): s for s in meta["support"]}
    errors = {c: [0.0] * 7 if cells[c]["days"] else None for c in CELLS}
    last = None
    rows = []
    for i, ((d, x), stored) in enumerate(
        zip(days.items(), table.to_pylist(), strict=True)
    ):
        day, rain, wet, rank, lag, den, *res = [stored[k] for k in SCHEMA.names]
        expected = i - 1 if last and day - last == DAY else None
        check(
            (day, rain, wet, rank, lag) == (d, x[0], x[0] > 0, ranks.get(d), expected),
            "identity/rank/lag",
        )
        check(den == maxima[(d - date(d.year, 1, 1)).days + 1], "solar denominator")
        cell = (d.month, wet)
        mid, spread, q, td, a, b = [
            u + v for u, v in zip(cells[cell]["center"], res, strict=True)
        ]
        decoded = [rain, mid - spread / 2, mid + spread / 2, q * den, td, a, b]
        for j, (before, after) in enumerate(zip(x, decoded, strict=True)):
            err = abs(before - after)
            check(err <= 1e-9, "reconstruction")
            errors[cell][j] = max(errors[cell][j], err)
        rows.append([day.isoformat(), rain, wet, rank, lag, den, *res])
        last = day
    check(row_hash(rows) == meta["logical_sha256"], "readback hash")
    return [dict(**cells[c], max_abs_error=errors[c]) for c in CELLS]


def fit_partition(r, days, out):
    check_binding(r["window"], PILOT["windows"][0])
    maxima, vector = solar(r["site"])
    check(
        vector
        == json.loads((HERE / "vectors.json").read_bytes())["solar"][r["site"]["id"]],
        "solar drift",
    )
    support, rows = build(days, maxima)
    check(
        sum(s["days"] for s in support) == r["joint"]
        and sum(s["lags"] for s in support) == r["pairs"],
        "counts",
    )
    u = "Pa" if r["product"] == "prism" else "%"
    meta = dict(
        schema_version=1,
        experiment=r["experiment"],
        site=r["site"],
        product=r["product"],
        lineage=r["lineage"],
        window=r["window"],
        source=r["source"],
        method=r["source"]["method"],
        raw_sha256=r["raw_sha256"],
        normalized_sha256=r["normalized_sha256"],
        receipt_sha256=digest(r),
        components=COMPONENTS,
        units=["degC", "degC", "1", "degC", u, u],
        support=support,
        solar_sha256=vector["sha256"],
        logical_sha256=row_hash(rows),
    )
    out.mkdir(parents=True, exist_ok=False)
    file = out / "station.weather.parquet"
    table = pa.Table.from_arrays([list(days), *list(zip(*rows))[1:]], schema=SCHEMA)
    pq.write_table(table, file, compression="zstd")
    sidecar = out / "station.weather.json"
    sidecar.write_bytes(encode(meta))
    restored = json.loads(sidecar.read_bytes())
    check(restored == meta, "metadata mismatch")
    return dict(
        receipt_sha256=digest(r),
        logical_sha256=meta["logical_sha256"],
        metadata_sha256=digest(meta),
        parquet_sha256=sha256(file.read_bytes()).hexdigest(),
        support=verify(file, days, restored, maxima),
    )


def test():
    # Real split, synthetic days, arbitrary mutations to all validation fields and labels.
    fixture = {
        date(2010, 12, d): [p, 0, 1, 3, -4, 1, 2]
        for d, p in [(27, 1), (28, 1), (30, 2), (31, 0)]
    }

    def training(combined):
        return build(
            {d: v for d, v in combined.items() if d < date(2011, 1, 1)},
            [None] + [2.0] * 366,
        )

    expected = training(fixture)
    for day in (date(2011, 1, 1), date(2020, 12, 31)):
        for v in ([99] * 7, [-777] * 7):
            check(training({**fixture, day: v}) == expected, "validation leak")
    cells, rows = expected
    check(
        [r[4] for r in rows] == [None, 0, None, 2]
        and [r[3] for r in rows] == [0.5, 0.5, 1.0, None],
        "rank/lag",
    )
    check(
        cells[0]["center"] is None
        and cells[-2]["singleton"]
        and len(cells[-1]["constant"]) == 6,
        "support",
    )


if __name__ == "__main__":
    test()
    phase, run = sys.argv[1:]
    out = BASE / "runs" / phase / run
    result = {
        k: fit_partition(r, days, out / k) for k, (r, days) in load(phase, "0").items()
    }
    (out / "seal.json").write_text(
        json.dumps(result, sort_keys=True, indent=2, allow_nan=False) + "\n"
    )
