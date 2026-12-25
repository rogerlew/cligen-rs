"""B5-1 access boundary. No directory discovery, path input or fallback."""

import csv
import hashlib
import io
import json
import os
import sys
from pathlib import Path

import duckdb
import numpy as np
import pyarrow.parquet as pq

if not __debug__:
    raise RuntimeError("Enable assertions")
ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "docs/work-packages"
A = WORK / "20261224-us-2027-b1-b2/artifacts"
B = WORK / "20261224-us-2027-b3a-b3b/artifacts"
Z = WORK / "20261224-us-2027-b4/artifacts"
D = WORK / "20261224-us-2027-b5/artifacts"
SPEC = ROOT / "docs/specifications"
STORE = Path.home() / ".local/share/cligen-rs"
HOME = STORE / "B5-1"
ARCHIVE = STORE / "B4-1/archive"
SNAP = STORE / "B12-1"
BIN = ROOT / "target/release/cligen"
GRIDS = ("prism", "gridmet", "daymet")
FIELDS = ("p", "high", "low")
POINT = ("date", "source_day", "linked", *FIELDS, "td")
MANIFEST = "1a1b11ea8330158811c3b61ec670d46b9c52af17b5bc7042f791539449c91e70"
IDENTITY = "caa3f85a4c5cca513d2d090d5b3c7a017f0b649bbfb6a4a299530e9c2364123f"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encode(obj):
    return json.dumps(
        obj, sort_keys=True, allow_nan=False, separators=(",", ":")
    ).encode()


def checked(path, digest):
    if path.resolve() != path or not path.is_file():
        raise ValueError("unexpected path")
    raw = path.read_bytes()
    if sha(raw) != digest:
        raise ValueError("input digest mismatch")
    return raw


def rows(raw):
    return {r["par"]: r for r in csv.DictReader(io.StringIO(raw.decode()))}


def selectors():
    audit = json.loads(
        checked(
            B / "coverage.json",
            "a036a4ed1de01e4ea9d827adb75769eb702c9d42dc258e2745321b55757abcca",
        )
    )["audit"]
    return {k: rows(checked(A / k, v)) for k, v in audit.items()}


def preflight():
    verified = json.loads(
        checked(
            Z / "verification.json",
            "0228c2899312525a3f3e1b0491ab69159d3c9b76bbd11fcd6147d335b83b5136",
        )
    )
    grades = rows(checked(Z / "summary.csv", verified["reports"]["summary.csv"]))
    checked(
        SPEC / "us-2027-agreement-v1.csv",
        "efbbb493159bfd53cdd8078be402a40ebbbf324515a5ceeefa12d6442607992e",
    )
    checked(
        B / "decision.json",
        "4acae919e15d6d24b93c8071b3f32ffd6bfef05aef6650211591b07c928315b3",
    )
    checked(
        B / "stations.csv",
        "f20267fe9c52fdfb75bb16f7f466426cf582a95fe5fa84f87203d24cecadc0df",
    )
    checked(
        B / "climate.py",
        "ae7862ef891e6db8139701b0a7687a6e046090d122c348bc05ef9d7b203081ee",
    )
    checked(
        B / "preflight.py",
        "e71bca6905f650f34d34531a646fb71572643c5d869915c88f5e09d5d77fbdf0",
    )
    checked(
        A / "calendar_check.py",
        "76bc672829a6e5b227ed022c99df10dea18c2745a77336bba315edf0c7d796fd",
    )
    sys.path.insert(0, str(B))
    from preflight import check

    assert check() == json.loads(
        checked(
            D / "preflight.json",
            "ac2939c9d48ed6bdf2a7882b62dc3d053f66844eeda4fb12a05f7e0cb5500e50",
        )
    )
    tables = selectors()
    stations = tables["stations.csv"]
    assert len(stations) == 2765 and stations.keys() == grades.keys()
    resolved = sorted(p for p, r in grades.items() if r["final_grade"] != "U")
    allowed = {
        p: r["ghcn"]
        for p, r in tables["partitions.csv"].items()
        if r["role"] == "evaluation"
    }
    assert (
        len(resolved) == 2673 and len(allowed) == 35 and allowed.keys() <= set(resolved)
    )
    assert allowed == {
        p: r["ghcn"] for p, r in stations.items() if r["role"] == "evaluation"
    }
    assert all(
        tables[g + "_support.csv"][p]["status"] == "sampled"
        for g in GRIDS
        for p in allowed
    )
    return tables, grades, resolved, allowed


def record(log, *event):
    log.write(encode(event) + b"\n")
    log.flush()


def read(log, path, digest):
    record(log, "attempt", str(path.relative_to(STORE)), digest)
    raw = checked(path, digest)
    record(log, "verified", str(path.relative_to(STORE)), digest)
    return raw


def database(log):
    meta = json.loads(read(log, ARCHIVE / "identity.json", IDENTITY))
    path = ARCHIVE / "stations.duckdb"
    read(log, path, meta["database_sha256"])
    return duckdb.connect(
        str(path),
        read_only=True,
        config={"threads": 1, "enable_external_access": False},
    )


def original(log, par, sites, resolved):
    if par not in resolved:
        raise PermissionError("unresolved or unknown")
    return read(log, SNAP / "us" / par, sites[par]["par_sha256"])


def permission(allowed):
    return {
        "protocol": sha((SPEC / "SPEC-US-2027-B5.md").read_bytes()),
        "scope": "B5-1 geographic transfer and exact replay only",
        "keys": sha(encode(allowed)),
        "columns": list(POINT),
        "candidates": 35,
    }


def authorize(path, allowed):
    if (
        path.resolve() != path
        or not path.is_file()
        or path.stat().st_mode & 0o077
        or path.stat().st_uid != os.getuid()
    ):
        raise PermissionError("private operator approval required")
    if json.loads(path.read_bytes()) != permission(allowed):
        raise PermissionError("wrong operator approval scope")


def projected(source):
    if source == "ghcn":
        return POINT
    if source not in GRIDS:
        raise PermissionError("unknown source")
    return ("date", "source_day", *FIELDS, *(("td",) if source == "prism" else ()))


def daily_path(allowed, par, source):
    if par not in allowed:
        raise PermissionError("not evaluation")
    projected(source)
    key = par + "-" + allowed[par] if source == "ghcn" else par
    return f"normalized/{source}/{key}.parquet"


class Evaluation:
    def __init__(self, log):
        tables, _, _, allowed = preflight()
        authorize(HOME / "approval.json", allowed)
        self.log = log
        self.allowed = allowed
        self.tables = tables
        self.seen = set()
        self.paths = {
            daily_path(allowed, p, s) for p in allowed for s in (*GRIDS, "ghcn")
        }
        lines = read(log, SNAP / "normalized.sha256", MANIFEST).decode().splitlines()
        self.hashes = {r[66:]: r[:64] for r in lines if r[66:] in self.paths}
        assert self.paths == self.hashes.keys() and len(self.paths) == 140

    def load(self, par, source):
        from preflight import AXIS, DAYS

        name = daily_path(self.allowed, par, source)
        if name in self.seen:
            raise PermissionError("duplicate read")
        columns = projected(source)
        record(self.log, "project", name, columns)
        raw = read(self.log, SNAP / name, self.hashes[name])
        table = pq.ParquetFile(io.BytesIO(raw)).read(
            columns=list(columns), use_threads=False
        )
        assert tuple(table.column_names) == columns
        assert np.array_equal(table["date"].to_numpy(), AXIS)
        assert np.array_equal(
            table["source_day"].to_numpy(),
            DAYS if source == "daymet" else np.ones_like(DAYS),
        )
        self.seen.add(name)
        return {k: table[k].to_numpy() for k in columns[2:]}

    def finish(self):
        assert self.seen == self.paths


if __name__ == "__main__":
    _, _, resolved, allowed = preflight()
    print(
        json.dumps(
            {
                "approval_scope": permission(allowed),
                "simulation_keys": sha(encode(resolved)),
            },
            indent=2,
        )
    )
