"""B12-1 read boundary. Pin public selectors before constructing any private path."""

import csv
import hashlib
import io
import json
from pathlib import Path

import numpy as np
import pyarrow.parquet as pq
from preflight import AUDIT, AXIS, DAYS, HERE, check

ROOT = Path.home() / ".local/share/cligen-rs/B12-1"
SOURCES = ("prism", "gridmet", "daymet")
SELECTORS = {
    "stations.csv": "aa389448812a90dbf3ae03e1c27fab0cbc815327ef0cbde9692cf956a07b02a4",
    "partitions.csv": "7116b144a63ca1954bdbf0a24badf18bc8aa1c874bb229b0911c009bc8520a5c",
    "prism_support.csv": "c14c90075200a72a7704f3cbdb5d655ca5f594c52e7755f96146911fd7b3d559",
    "gridmet_support.csv": "39a76b192afefe28c3b8d287c089a634d32c9bfa76926b85d2f95a86d5d82c83",
    "daymet_support.csv": "3b09f8539d0c2227c111b693d9c4e5201c82da0ad015d2a658540832f2aced25",
}
MANIFEST = "1a1b11ea8330158811c3b61ec670d46b9c52af17b5bc7042f791539449c91e70"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verified(base, name, sha):
    path = base / name
    if path.resolve() != base.resolve() / name:
        raise ValueError(f"unexpected link {name}")
    data = path.read_bytes()
    if digest(data) != sha:
        raise ValueError(f"digest mismatch {name}")
    return data


def selector(name):
    raw = verified(AUDIT, name, SELECTORS[name])
    return {r["par"]: r for r in csv.DictReader(io.StringIO(raw.decode()))}


def point_name(allowed, par):
    if par not in allowed:
        raise PermissionError(par)
    return f"normalized/ghcn/{par}-{allowed[par]}.parquet"


class Snapshot:
    def __init__(self, fit):
        assert check() == json.loads((HERE / "preflight.json").read_bytes())
        self.stations = selector("stations.csv")
        roles = selector("partitions.csv")
        self.fit = {p: r["ghcn"] for p, r in roles.items() if r["role"] == "fit"}
        assert len(self.fit) == 298 and self.fit == {
            p: r["ghcn"] for p, r in self.stations.items() if r["role"] == "fit"
        }
        self.allowed = self.fit if fit else {}
        self.grids = [selector(s + "_support.csv") for s in SOURCES]
        lines = verified(ROOT, "normalized.sha256", MANIFEST).decode().splitlines()
        self.hashes = {v[66:]: v[:64] for v in lines}
        self.keys = list(self.fit if fit else self.stations)

    def load(self, par):
        if par not in self.keys:
            raise PermissionError(par)
        site = self.stations[par]
        reads = {}
        original = verified(ROOT, "us/" + par, site["par_sha256"])
        reads["us/" + par] = site["par_sha256"]

        def daily(name, columns, daymet=False):
            data = verified(ROOT, name, self.hashes[name])
            reads[name] = self.hashes[name]
            table = pq.ParquetFile(io.BytesIO(data)).read(
                columns=["date", "source_day", *columns], use_threads=False
            )
            assert np.array_equal(table["date"].to_numpy(), AXIS)
            assert np.array_equal(
                table["source_day"].to_numpy(), DAYS if daymet else np.ones_like(DAYS)
            )
            return {k: table[k].to_numpy() for k in columns}

        grids = {}
        delta = np.zeros(3)
        for i, s in enumerate(SOURCES):
            r = self.grids[i][par]
            if r["status"] == "sampled":
                delta[i] = float(r["reported_minus_product_m"])
                grids[i] = daily(
                    f"normalized/{s}/{par}.parquet",
                    ["p", "high", "low", "solar"] + (["td"] if i == 0 else []),
                    i == 2,
                )
        point = None
        if self.allowed:
            point = daily(
                point_name(self.allowed, par), ["linked", "p", "high", "low", "td"]
            )
        return original, grids, delta, point, reads
