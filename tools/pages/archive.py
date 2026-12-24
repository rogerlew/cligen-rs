"""Build the local, private B4 DuckDB once. Only the summary directory is portable."""

import csv
import json
import os
import sys
from collections import Counter
from pathlib import Path

import duckdb
import pyarrow as pa
from agreement import (
    AUDIT,
    B3,
    COLLECTION,
    COMMIT,
    FIELDS,
    FIXTURE,
    PASSES,
    PINS,
    POLICY,
    REFERENCE,
    ROOT,
    SOURCES,
    VERSION,
    boundaries,
    cell,
    encode,
    inputs,
    movement,
    sha,
    summarize,
    verified,
)
from preflight import check

PRIVATE = Path.home() / ".local/share/cligen-rs"
TABLES = {"details": 696780, "history": 218435, "metadata": 2765}
IDENTITY = {
    "collection": COLLECTION,
    "version": VERSION,
    "database_revision": 1,
    "reconciliation": "B3.1",
    "agreement": POLICY,
    "reference_commit": COMMIT,
    "boundaries_sha256": PINS[REFERENCE.relative_to(ROOT)],
}
METRICS = ("score", "error", "split", "terrain")


def private_target(out):
    if (
        out.absolute() != out.resolve()
        or not out.resolve().is_relative_to(PRIVATE)
        or out.resolve().is_relative_to(ROOT)
    ):
        raise ValueError("Use a fresh, private user-data directory")
    out.mkdir(mode=0o700, exist_ok=False)


def unit_dictionary(db):
    # SPEC-PAR file units are distinct from the B3 comparison units.
    records = [
        ("p_mean", "inch"),
        ("p_sd", "inch"),
        ("p_skew", "dimensionless"),
        ("ww", "fraction"),
        ("wd", "fraction"),
        ("tmax", "°F"),
        ("tmin", "°F"),
        ("sdmax", "°F"),
        ("sdmin", "°F"),
        ("solar", "Langley/day"),
        ("solar_sd", "Langley/day"),
        ("half_hour_intensity", "inch/hour"),
        ("dew", "°F"),
        ("time_to_peak", "fraction"),
    ]
    for sector in [
        "N",
        "NNE",
        "NE",
        "ENE",
        "E",
        "ESE",
        "SE",
        "SSE",
        "S",
        "SSW",
        "SW",
        "WSW",
        "W",
        "WNW",
        "NW",
        "NNW",
    ]:
        for field, unit in [
            ("frequency", "percent"),
            ("mean", "m/s"),
            ("sd", "m/s"),
            ("skew", "dimensionless"),
        ]:
            records.append((sector + "_" + field, unit))
    records.append(("calm", "percent"))
    db.execute(
        "create table history_fields(record integer primary key,field varchar,file_unit varchar,axis varchar)"
    )
    db.executemany(
        "insert into history_fields values (?,?,?,?)",
        [
            (r, k, u, "bin" if r == 17 else "month")
            for r, (k, u) in enumerate(records, 4)
        ],
    )
    db.execute("create table header_fields(record integer,field varchar,unit varchar)")
    db.executemany(
        "insert into header_fields values (?,?,?)",
        [
            (1, "name", "text"),
            (1, "state", "code"),
            (1, "station", "code"),
            (1, "wind_et", "code"),
            (2, "latitude", "degrees north"),
            (2, "longitude", "degrees east"),
            (2, "length", "years"),
            (2, "storm", "code"),
            (3, "elevation", "feet"),
            (3, "tp6", "inch"),
            (83, "station_names", "text"),
            (83, "weights", "dimensionless"),
        ],
    )


def load(db, receipt):
    unit_dictionary(db)
    root = PRIVATE / "B3-1/catalog"
    for name, h in receipt["files"].items():
        verified(root / name, h)
    manifest = {
        **{"catalog/" + k: v for k, v in receipt["files"].items()},
        **{"audit/" + k: v for k, v in receipt["audit"].items()},
        **{"reference/" + p.name: h for p, h in PINS.items()},
        "normalized.sha256": receipt["manifest"],
    }
    identity = {**IDENTITY, "sources_sha256": sha(encode(sorted(manifest.items())))}
    db.execute("create table sources(name varchar primary key, sha256 varchar)")
    db.executemany("insert into sources values (?,?)", sorted(manifest.items()))
    db.execute(
        "create table identity as select ? as manifest", [encode(identity).decode()]
    )
    for name, n in TABLES.items():
        path = root / (name + ".parquet")
        db.execute(f"create table {name} as select * from read_parquet(?)", [str(path)])
        assert db.execute(f"select count(*) from {name}").fetchone() == (n,)
    for name in ("stations", *(s + "_support" for s in SOURCES)):
        db.execute(
            f"create table {name} as select * from read_csv_auto(?,all_varchar=true)",
            [str(AUDIT / (name + ".csv"))],
        )
    db.execute(
        "create table fields(field varchar primary key,label varchar,unit varchar,record integer)"
    )
    db.executemany(
        "insert into fields values (?,?,?,?)", [(k, *v) for k, v in FIELDS.items()]
    )
    db.execute(
        "insert into fields values ('wet','Wet frequency','fraction',0), ('yield_mm','Unconditional wet depth','mm/day',0)"
    )
    db.execute(
        "create table boundaries(field varchar,month integer,n integer,a double,b double,c double,d double,primary key(field,month))"
    )
    db.executemany(
        "insert into boundaries values (?,?,?,?,?,?,?)",
        [(k, m, *v) for (k, m), v in boundaries().items()],
    )
    db.execute("""create view candidate as select * from details
                    where record>0 and threshold<>'mm1'""")
    assert db.execute(
        "select count(*),count(distinct (par,field,month)) from candidate"
    ).fetchone() == (398160, 398160)
    return identity


def grade(db):
    cuts = boundaries()
    flags = {}
    with (B3 / "flags.csv").open() as f:
        for r in csv.DictReader(f):
            flags[r["par"]] = r
    q = db.execute("""select par,field,month,first_flag,first_score,final_flag,final_score
                    from candidate order by par,record,month""")
    slots = []
    summaries = []
    for par in sorted(flags):
        rows = q.fetchmany(144)
        assert len(rows) == 144
        r = flags[par]
        letters = [[], []]
        warnings = [[], []]
        for index, (key, k, m, f1, x1, f2, x2) in enumerate(rows):
            assert key == par and k == list(FIELDS)[index // 12] and m == index % 12 + 1
            for i, (flag, x) in enumerate(((f1, x1), (f2, x2))):
                assert flag == r[PASSES[i] + "_" + k][m - 1]
                warnings[i].append(flag)
                letters[i].append(cell(flag, x, cuts[k, m][1:]))
            a, b = letters[0][-1], letters[1][-1]
            slots.append((key, k, m, a, b, movement(a, b)))
        first, final = [summarize(v, r["other_records"] == "U") for v in warnings]
        summaries.append(
            (
                par,
                *first,
                *final,
                movement(first[0], final[0]),
                first[2] != final[2],
                *("".join(v) for v in letters),
            )
        )
    assert not q.fetchone()
    names = ["par", "field", "month", "first_grade", "final_grade", "change"]
    data = pa.Table.from_arrays([pa.array(c) for c in zip(*slots)], names=names)
    db.register("batch", data)
    db.execute("create table grades as select * from batch")
    db.unregister("batch")
    names = [
        "par",
        *(v + "_" + k for v in PASSES for k in ("grade", "d", "n", "e", "u")),
        "change",
        "denominator_changed",
        "first_cells",
        "final_cells",
    ]
    data = pa.Table.from_arrays([pa.array(c) for c in zip(*summaries)], names=names)
    db.register("batch", data)
    db.execute("create table station_grades as select * from batch")
    db.unregister("batch")
    db.execute("""create view primary_slots as select c.*,g.first_grade,g.final_grade,g.change,
          case when first_flag='E' then historical else c.first end as first_value,
          case when final_flag='E' then historical else c.final end as final_value
          from candidate c join grades g using(par,field,month)""")
    assert Counter(r[6] for r in summaries) == FIXTURE["grades"]
    assert Counter(r[11] for r in summaries) == Counter(FIXTURE["changes"])


def counts(db, table):
    return {
        v: dict(
            db.execute(
                f"select {v}_grade,count(*) from {table} group by 1 order by 1"
            ).fetchall()
        )
        for v in PASSES
    } | {
        "changes": dict(
            db.execute(
                f"select change,count(*) from {table} group by 1 order by 1"
            ).fetchall()
        )
    }


def reports(db, where):
    where.mkdir()
    with (where / "summary.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        q = db.execute("select * from station_grades order by par")
        writer.writerow([x[0] for x in q.description])
        writer.writerows(q.fetchall())
    result = {
        "stations": counts(db, "station_grades"),
        "slots": counts(db, "grades"),
        "changed_denominators": db.execute(
            "select count(*) from station_grades where denominator_changed"
        ).fetchone()[0],
        "common_support": True,
        "months": [],
    }
    # Both versions share one B3 mask, count coverage separately from grade movement.
    for k, m in boundaries():
        result["months"].append({"field": k, "month": m})
    by_key = {(r["field"], r["month"]): r for r in result["months"]}
    for (
        k,
        m,
        a,
        b,
        change,
        n,
    ) in db.execute("""select field,month,first_grade,final_grade,change,count(*)
                              from grades group by all order by all""").fetchall():
        row = by_key[k, m]
        for label, key in (("first", a), ("final", b), ("changes", change)):
            bucket = row.setdefault(label, {})
            bucket[key] = bucket.get(key, 0) + n
    pairs = ",".join(
        f"count(first_{k}),avg(abs(first_{k})),avg(abs(final_{k}))" for k in METRICS
    )
    for k, m, *vals in db.execute(f"""select field,month,{pairs} from primary_slots
         where first_grade in ('A','B','C','D','F') and final_grade in ('A','B','C','D','F')
         and (first_error is null)=(final_error is null)
         and (first_split is null)=(final_split is null) group by field,month""").fetchall():
        # Do not disclose individual fit errors from sparse groups.
        by_key[k, m]["absolute"] = {
            name: [v[0], *(v[1:] if v[0] >= 10 else (None, None))]
            for i, name in enumerate(METRICS)
            if (v := vals[3 * i : 3 * i + 3])
        }
    (where / "national.json").write_bytes(encode(result) + b"\n")
    return result


def documents(db, identity):
    db.execute(
        "create table station_documents(par varchar primary key, parameter_sha256 varchar, payload blob)"
    )
    reader = db.cursor()
    sources = {
        s: dict(
            reader.execute(
                f"select par,struct_pack(cell:=cell,status:=status,elevation:=elevation_m,distance:=distance_km) from {s}_support"
            ).fetchall()
        )
        for s in SOURCES
    }
    meta = {
        p: [sha256, flag, why, *[v.decode("latin1") for v in lines]]
        for p, sha256, flag, why, *lines in reader.execute(
            "select * from metadata"
        ).fetchall()
    }
    history = reader.execute(
        "select par,record,* exclude(par,record) from history order by par,record"
    )
    q = db.cursor().execute(
        "select * exclude(par),par from primary_slots order by par,record,month"
    )
    columns = [c[0] for c in q.description[:-1]]
    docs = []
    hashes = []
    for i, p in enumerate(sorted(meta), 1):
        old = history.fetchmany(79)
        rows = q.fetchmany(144)
        assert (
            all(r[0] == p and r[1] == idx for idx, r in enumerate(old, 4))
            and len(old) == 79
        )
        assert len(rows) == 144 and all(r[-1] == p for r in rows)
        doc = {
            "schema": "b4-research-1",
            "identity": identity,
            "par": p,
            "header": meta[p],
            "history": [r[2:] for r in old],
            "grids": [sources[s][p] for s in SOURCES],
            "columns": columns,
            "slots": [r[:-1] for r in rows],
        }
        payload = encode(doc)
        h = sha(payload)
        hashes.append([p, h])
        docs.append((p, h, payload))
        if len(docs) == 64 or i == len(meta):
            data = pa.Table.from_arrays(
                [pa.array(c) for c in zip(*docs)], names=["par", "digest", "payload"]
            )
            db.register("batch", data)
            db.execute("insert into station_documents select * from batch")
            db.unregister("batch")
            docs.clear()
    q.close()
    reader.close()
    return sha(encode(hashes))


def main(out):
    os.umask(0o077)
    assert check() == json.loads(
        (
            Path(__file__).resolve().parents[2]
            / "docs/work-packages/20261224-us-2027-b4/artifacts/preflight.json"
        ).read_bytes()
    )
    receipt = inputs()
    private_target(out)
    path = out / "stations.duckdb"
    with duckdb.connect(
        str(path), config={"threads": 1, "enable_external_access": True}
    ) as db:
        identity = load(db, receipt)
        grade(db)
        summary = reports(db, out / "reports")
        db.execute("checkpoint")
        db.execute("begin transaction")
        logical = documents(db, identity)
        db.execute("commit")
    envelope = {
        **identity,
        "documents_sha256": logical,
        "database_sha256": sha(path.read_bytes()),
        "duckdb": duckdb.__version__,
    }
    (out / "identity.json").write_bytes(encode(envelope) + b"\n")
    print("Agreement verified", summary["stations"], summary["slots"])


if __name__ == "__main__":
    main(Path(sys.argv[1]))
