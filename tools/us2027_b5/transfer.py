"""Authorized transfer only. Save private matched masks, denominators and errors."""

import argparse
import csv
import io
from collections import defaultdict

import boundary as b
import numpy as np
import pandas as pd

COVERAGE = {
    "ghcn": "dc7897edfb1ec91976de1a1736a68c0607f030d8115a37fb324e17e4cfc52532",
    "prism": "adc44e8b0031f9736b7ad766b5d428183fe10d6327c451030170af3054543e23",
    "gridmet": "370fc7ae894a4e91306863215e62397d99b70f152f9b687445c074399920a25e",
    "daymet": "cdf70fa0a5a62b1ee97d8fbbd5963695b27f19e220efc21dc66ae6493bf6196e",
}
GROUPS = [("P", "positive"), ("P", "mm1"), ("T", "native"), ("H", "native")]


def verified_series(reader):
    """Check B1 mask pins before calculating weather statistics."""
    series = defaultdict(dict)
    for source, h in COVERAGE.items():
        raw = b.checked(b.A / (source + "_coverage.csv"), h)
        masks = {
            (r["par"], r["field"]): r
            for r in csv.DictReader(io.StringIO(raw.decode()))
            if r["par"] in reader.allowed
        }
        for p in sorted(reader.allowed):
            data = reader.load(p, source)
            for k, x in data.items():
                if k == "linked":
                    assert x.dtype == bool
                    continue
                mask = np.isfinite(x)
                rec = masks[p, k]
                assert int(mask.sum()) == int(rec["days"])
                assert (
                    b.sha(np.packbits(mask, bitorder="little").tobytes())
                    == rec["mask_sha256"]
                )
            series[p][source] = data
    reader.finish()
    return series


def archived(db, keys):
    data = defaultdict(dict)
    result = db.execute(
        """select d.par,d.field,d.month,d.threshold,d.reason,d.historical,d.first,d.final,
    d.first_flag,d.final_flag,d.spread,d.first_terrain,d.final_terrain,d.first_split,d.final_split,
    case when d.threshold!='mm1' then g.first_grade end as first_grade,
    case when d.threshold!='mm1' then g.final_grade end as final_grade,d.first_error,d.final_error,d.years,d.bits
    from details d left join grades g on d.par=g.par and d.field=g.field and d.month=g.month
    where d.par in (select unnest(?))""",
        [keys],
    )
    columns = [r[0] for r in result.description]
    for row in result.fetchall():
        rec = dict(zip(columns, row, strict=True))
        assert rec["first_error"] is None and rec["final_error"] is None
        data[row[0]][row[1:4]] = rec
    assert len(data) == 35 and all(len(r) == 252 for r in data.values())
    return data


def reason(st, m, archive):
    if st.years[m] < 10:
        return "short_matched"
    if not st.ok(10)[m]:
        return "event_count_or_variance"
    if archive["reason"] != "estimate":
        return "archive_" + archive["reason"]
    return "eligible"


def component(rec, arm):
    terms = {
        "spread": rec["spread"],
        "period": rec[arm + "_split"],
        "terrain": rec[arm + "_terrain"],
    }
    return max(
        (k for k, v in terms.items() if v is not None), key=lambda k: abs(terms[k])
    )


def station(p, series, tables, archive, grade):
    import climate as c

    site = tables["stations.csv"][p]
    grids = {i: series[g] for i, g in enumerate(b.GRIDS)}
    delta = np.array(
        [
            float(tables[g + "_support.csv"][p]["reported_minus_product_m"])
            for g in b.GRIDS
        ]
    )
    lon = float(site["longitude"])
    detail = []
    masks = []
    for group, threshold in GROUPS:
        st = c.stats(grids, group, series["ghcn"], threshold == "mm1")
        # A transition on day one can change when only the previous month
        # loses support. Reproduce the archive on its full native masks.
        original = c.stats(grids, group, mm1=threshold == "mm1")
        reference = {
            "first": original.blend(delta),
            "final": original.blend(delta, "rain" if group == "P" else "family"),
        }
        first = st.blend(delta)
        final = st.blend(delta, "rain") if group == "P" else first
        fields = c.GROUPS[group]
        for m in range(12):
            arch = archive[fields[0], m + 1, threshold]
            why = reason(st, m, arch)
            mask = {
                "par": p,
                "group": group,
                "threshold": threshold,
                "month": m + 1,
                "days": int(st.days[m]),
                "bits": int(st.bits[m]),
                "years": int(st.years[m]),
                "reason": why,
                "archive_years": arch["years"],
                "archive_bits": arch["bits"],
                "counts": st.counts[:, m, :5].astype(int).tolist()
                if group == "P"
                else None,
            }
            masks.append(mask)
            if why != "eligible":
                continue
            assert st.bits[m] & ~arch["bits"] == 0
            for j, k in enumerate(fields):
                rec = archive[k, m + 1, threshold]
                assert rec["reason"] == "estimate" and rec["bits"] == arch["bits"]
                v = {
                    "par": p,
                    "month": m + 1,
                    "season": c.SEASON[m],
                    "group": group,
                    "threshold": threshold,
                    "field": k,
                    "scale": c.SCALE[k],
                    "block": site["block"],
                    "region": "west"
                    if lon < -110
                    else ("central" if lon < -90 else "east"),
                    "terrain": "high" if float(site["ned_relief_m"]) >= 100 else "low",
                    "support": "24+" if st.years[m] >= 24 else "10-23",
                    "observed": st.values[-1, m, j],
                    "historical": rec["historical"],
                    "common_first": first[m, j],
                    "common_final": final[m, j],
                }
                for arm in ("first", "final"):
                    v["archive_" + arm] = rec[arm]
                    v[arm + "_flag"] = rec[arm + "_flag"]
                    v[arm + "_station"] = grade[arm + "_grade"]
                    v[arm + "_monthly"] = rec[arm + "_grade"]
                    v[arm + "_driver"] = component(rec, arm)
                    assert rec[arm + "_flag"] in tuple("ABCD")
                    assert (rec[arm + "_grade"] is None) == (
                        threshold == "mm1" or k not in c.RECORD
                    )
                    assert original.bits[m] == arch["bits"]
                    assert abs(rec[arm] - reference[arm][m, j]) < 1e-10
                    if arch["bits"] == int(st.bits[m]) and k not in ("ww", "wd"):
                        assert abs(rec[arm] - v["common_" + arm]) < 1e-10
                detail.append(v)
    return detail, masks


def transfer(out, log):
    reader = b.Evaluation(log)
    series = verified_series(reader)
    _, grades, _, _ = b.preflight()
    with b.database(log) as db:
        data = archived(db, sorted(series))
    masks = []
    detail = []
    for p in sorted(series):
        rows, support = station(p, series[p], reader.tables, data[p], grades[p])
        masks.extend(support)
        detail.extend(rows)
    assert len(masks) == 35 * 12 * 4
    (out / "masks.json").write_bytes(b.encode(masks))
    pd.DataFrame(detail).to_csv(out / "matched.csv", index=False)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("name", choices=["transfer", "recheck"])
    args = parser.parse_args()
    out = b.HOME / args.name
    out.mkdir()
    with (out / "reads.jsonl").open("xb") as log:
        transfer(out, log)
    for file in ("matched.csv", "masks.json", "reads.jsonl"):
        digest = b.sha((out / file).read_bytes())
        if args.name == "recheck":
            b.checked(b.HOME / "transfer" / file, digest)
        print(file, digest)
