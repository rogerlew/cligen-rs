"""Reconstruct fixed ranks and compare all B3 inputs. Never called by the grader."""

import csv
import json
import sys
from fractions import Fraction
from pathlib import Path

import duckdb
import pyarrow.parquet as pq
from agreement import (
    B3,
    FIELDS,
    FIXTURE,
    ORDER,
    PASSES,
    RATIOS,
    REFERENCE,
    encode,
    inputs,
    sha,
    verified,
)
from archive import IDENTITY, PRIVATE, TABLES


def connect(folder):
    receipt = json.loads((folder / "identity.json").read_bytes())
    assert all(receipt[k] == v for k, v in IDENTITY.items())
    path = verified(folder / "stations.duckdb", receipt["database_sha256"])
    db = duckdb.connect(
        str(path),
        read_only=True,
        config={"threads": 1, "enable_external_access": False},
    )
    embedded = json.loads(db.execute("select manifest from identity").fetchone()[0])
    assert all(receipt[k] == v for k, v in embedded.items())
    assert (
        sha(
            encode(
                db.execute("select name, sha256 from sources order by name").fetchall()
            )
        )
        == receipt["sources_sha256"]
    )
    hashes = db.execute(
        "select par,parameter_sha256 from station_documents order by par"
    ).fetchall()
    assert len(hashes) == 2765 and sha(encode(hashes)) == receipt["documents_sha256"]
    return db, receipt


def ranks(values):
    values.sort()
    n = len(values)
    return [values[(p * n + 99) // 100 - 1] for p in (10, 30, 70, 90)]


def reference(db):
    # Exact rational D ratios derived from the original published flags.
    ratios = []
    with (B3 / "flags.csv").open() as f:
        for row in csv.DictReader(f):
            flags = "".join(row["final_" + k] for k in FIELDS)
            n = sum(flags.count(x) for x in "ABCD")
            if n:
                ratios.append(Fraction(flags.count("D"), n))
    assert ranks(ratios) == [Fraction(*r) for r in RATIOS]
    assert (ratios[1335] + ratios[1336]) / 2 == Fraction(11, 72)
    groups = db.execute("""select field,month,list(final_score) from candidate
         where final_flag in ('A','B','C','D') group by field,month""").fetchall()
    assert len(groups) == 144
    samples = {(k, m): xs for k, m, xs in groups}
    ties = [0] * 4
    with REFERENCE.open() as f:
        for row in csv.DictReader(f):
            values = samples[row["field"], int(row["month"])]
            assert len(values) == int(row["n"])
            for i, cut in enumerate(ranks(values)):
                assert cut == float(row[ORDER[i] + "_max"])
                ties[i] += values.count(cut)
    for v in PASSES:
        assert (
            db.execute(f"""select count(*) from primary_slots p join boundaries b using(field,month)
          where p.{v}_grade <> case when {v}_flag in ('E','U') then {v}_flag
          when {v}_score<=b.a then 'A' when {v}_score<=b.b then 'B'
          when {v}_score<=b.c then 'C' when {v}_score<=b.d then 'D' else 'F' end""").fetchone()
            == (0,)
        )
    assert (
        db.execute("""select count(*) from primary_slots where
        (first_error is null)<>(final_error is null) or (first_split is null)<>(final_split is null)
        or (first is null)<>(final is null) or (first_terrain is null)<>(final_terrain is null)""").fetchone()
        == (0,)
    )
    return {
        "station_reference": len(ratios),
        "median": "11/72",
        "boundaries": len(groups),
        "equal_at_cut": ties,
    }


def verify(folder):
    receipt = inputs()
    db, identity = connect(folder)
    for k, n in TABLES.items():
        filename = k + ".parquet"
        path = verified(PRIVATE / "B3-1/catalog" / filename, receipt["files"][filename])
        original = pq.read_table(path)
        restored = db.execute(f"select * from {k} order by rowid").fetch_arrow_table()
        if original.num_rows != n or not original.equals(restored):
            raise ValueError(f"{k} readback mismatch")
    result = reference(db)
    assert db.execute(
        "select count(*) from station_grades where denominator_changed"
    ).fetchone() == (0,)
    assert db.execute(
        "select count(*) from station_grades where change='coverage'"
    ).fetchone() == (0,)
    assert (
        dict(
            db.execute(
                "select final_grade,count(*) from station_grades group by 1"
            ).fetchall()
        )
        == FIXTURE["grades"]
    )
    result["input_rows"] = TABLES
    result["documents_sha256"] = identity["documents_sha256"]
    result["sources_sha256"] = identity["sources_sha256"]
    result["reports"] = {
        p.name: sha(p.read_bytes()) for p in sorted((folder / "reports").iterdir())
    }
    print(json.dumps(result, indent=2))
    db.close()


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
