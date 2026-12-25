"""Create immutable opt-in station snapshots and verify both readers."""

import gzip
import io
import json
import sqlite3
import subprocess
import sys
import tarfile
from collections import defaultdict
from pathlib import Path

import numpy as np
import pandas as pd
from revise import (
    COVER,
    FIX,
    HOME,
    RECORD,
    ROOT,
    A,
    details,
    digest,
    save_json,
    selector,
    verified,
)

sys.path.insert(0, str(ROOT / "tools/us2027_b5"))
from adapter import render
from prepare import PARAMS, binary
from wepppy.climates.cligen.cligen import Station, StationMeta, _query_station_db

BIN = ROOT / "target/release/cligen"
SOURCE = HOME / "B12-1"
FIELDS = [
    "state",
    "desc",
    "par",
    "latitude",
    "longitude",
    "years",
    "type",
    "elevation",
    "tp5",
    "tp6",
]


def frames(science, receipt=A):
    receipt = json.loads((receipt / "science.json").read_bytes())
    rain = pd.read_parquet(
        io.BytesIO(verified(science, "rain.parquet", receipt["rain.parquet"]))
    )
    keys = ["par", "record", "month"]

    def primary(d):
        return (
            d[(d.record > 0) & (d.threshold != "mm1")]
            .sort_values(keys)
            .reset_index(drop=True)
        )

    old = primary(details())
    new = primary(pd.concat([old[old.record > 8][rain.columns], rain]))
    assert (
        len(new) == 398160
        and new[keys].equals(old[keys])
        and not new.duplicated(keys).any()
    )
    for df in (old, new):
        df["final_value"] = df.final.where(df.final_flag != "E", df.historical)
        yield df


def transport(folder, par, slots, site, loss, *, source=SOURCE):
    raw = verified(source, "us/" + par, site["par_sha256"])
    data, changes = render(raw, slots)
    (folder / par).write_bytes(data)
    doc = par[:-4] + ".station.json"
    subprocess.run(
        [BIN, "stations", "convert", par, doc],
        cwd=folder,
        check=True,
        stdout=subprocess.DEVNULL,
    )
    blob = (folder / doc).read_bytes()
    obj = json.loads(blob)
    assert (
        obj["lineage"]["source_sha256"] == digest(data)
        and obj["station_schema_version"] == 1
    )
    params = obj["parameters"]
    arrays = [params[g][k] for g, names in PARAMS.items() for k in names] + [
        params["temperature"]["dew_point_mean"]
    ]
    lines = data.splitlines()
    expected = np.array(
        [
            [float(lines[r - 1][i : i + 6].replace(b" ", b"")) for i in range(8, 80, 6)]
            for r in RECORD.values()
        ]
    )
    assert np.array_equal(np.array(arrays, np.float32), expected.astype(np.float32))
    station = Station(str(folder / par))
    for index, name in zip(
        (0, 1, 3, 4, 5, 6),
        ("ppts", "pstds", "pwws", "pwds", "tmaxs", "tmins"),
        strict=True,
    ):
        assert np.array_equal(getattr(station, name), expected[index])
    for k, v in changes.items():
        loss[k].extend(v)
    return {"par": digest(data), "document": digest(blob)}, float(
        station.monthly_ppts.sum()
    )


def catalog(folder, rows):
    path = folder / "stations.db"
    with sqlite3.connect(path) as db:
        db.execute(
            "CREATE TABLE stations (state text, desc text, par text PRIMARY KEY, latitude real, longitude real, years real, type integer, elevation real, tp5 real, tp6 real, annual_ppt real)"
        )
        db.executemany("insert into stations values(?,?,?,?,?,?,?,?,?,?,?)", rows)
        db.execute("CREATE TABLE states (state_code text PRIMARY KEY, state_name text)")
        db.execute(
            "insert into states select distinct state,state from stations order by state"
        )
    db.close()
    records, states = _query_station_db(str(path), None)
    assert len(records) == len(rows) == FIX["resolved"] and states
    for row, r in zip(records, rows, strict=True):
        station = StationMeta(*row, station_root=str(folder))
        assert (
            station.par == r[2]
            and Path(station.parpath) == folder / r[2]
            and row[-1] == r[-1]
        )
    return digest(path.read_bytes())


def bundle(folder):
    path = folder.parent / (folder.name + ".tar.gz")
    with (
        path.open("xb") as stream,
        gzip.GzipFile(filename="", mode="wb", fileobj=stream, mtime=0) as gz,
        tarfile.open(mode="w", fileobj=gz, format=tarfile.USTAR_FORMAT) as tar,
    ):
        for p in sorted(folder.iterdir()):
            data = p.read_bytes()
            entry = tarfile.TarInfo(p.name)
            entry.size = len(data)
            tar.addfile(entry, io.BytesIO(data))
    with tarfile.open(path) as tar:
        assert tar.getnames() == sorted(p.name for p in folder.iterdir())
        for member in tar:
            assert (
                member.isfile()
                and tar.extractfile(member).read()
                == (folder / member.name).read_bytes()
            )
    return digest(path.read_bytes())


def run(out, science, promotion=None):
    if not out.resolve().is_relative_to(HOME):
        raise ValueError("private root required")
    out.mkdir(mode=0o700)
    sites = selector("stations.csv")
    index = json.loads(
        verified(
            HOME / "B5-1/inputs",
            "index.json",
            "89bc6f16e1c62b4eb498fead2d25843c9574ebdbe608c9eacc548b3ed9a60a40",
        )
    )
    exe = binary()
    assert exe == index["binary"]
    result = {}
    if promotion:
        _, candidate = frames(science, promotion)
        versions = [(3, "2027.b6.2", "B3.8", candidate)]
    else:
        versions = [
            (i, version, f"B3.{i}", df)
            for i, (version, df) in enumerate(
                zip(FIX["upgrade"], frames(science), strict=True), 1
            )
        ]
    for i, version, model, df in versions:
        folder = out / version
        folder.mkdir()
        inputs = {}
        rows = []
        loss = defaultdict(list)
        for par, part in df.groupby("par"):
            if par not in index["inputs"]:
                assert part.final_flag.eq("U").all()
                continue
            site = sites[par]
            values = part[
                ["field", "month", "record", "historical", "final_flag", "final_value"]
            ].to_dict("records")
            inputs[par], annual = transport(folder, par, values, site, loss)
            if i == 1:
                assert inputs[par]["par"] == index["inputs"][par]["2027"]
            row = [site[k] for k in FIELDS]
            row[0] = par[:2].upper()
            rows.append([*row, annual])
        assert sorted(inputs) == sorted(index["inputs"])
        db = catalog(folder, rows)
        (folder / "SOURCES.md").write_bytes((A / "rights.md").read_bytes())
        identity = {
            "collection": "us-2027",
            "version": version,
            "revision": i,
            "reconciliation": model,
            "database": db,
            "source_manifest": COVER["manifest"],
            "binary": exe,
            "document_schema": 1,
            "par_format": "cligen_par_5_32_3",
            "sources": digest((folder / "SOURCES.md").read_bytes()),
            "provisional": True,
        }
        if promotion:
            identity["recipe"] = json.loads((promotion / "science.json").read_bytes())
        save_json(folder / "manifest.json", {**identity, "stations": inputs})
        result[version] = {
            **identity,
            "stations": len(rows),
            "excluded": len(sites) - len(rows),
            "manifest": digest((folder / "manifest.json").read_bytes()),
            "max_roundtrip_error": {k: max(v) for k, v in loss.items()},
            "updated": sum(map(len, loss.values())),
            "archive": bundle(folder),
        }
        print(version, "cross-reader checks passed", flush=True)
    save_json(out / "releases.json", result)


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]))
