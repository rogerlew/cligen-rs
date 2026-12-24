"""Measure station overlap in PRISM normal inputs without inferring daily assimilation."""

import csv
import os
from pathlib import Path

from fetch import HERE, digest
from stations import write

NORMALS = Path(os.getenv("PRISM_NORMALS", "/home/geodata/prism/202402"))
FIELDS = ("ppt", "tmin", "tmax", "tdmean", "vpdmin", "vpdmax", "soltotal")


def inputs():
    sites = {
        r["par"]: {("COOP", r["coop"])}
        for r in csv.DictReader((HERE / "stations.csv").open())
    }
    for h in csv.DictReader((HERE / "epochs.csv").open()):
        for field, network in (
            ("coop_at_time", "COOP"),
            ("wban", "WBAN"),
            ("icao", "ASOS"),
        ):
            if h[field]:
                sites[h["par"]].add((network, h[field]))
    overlap, sources = [], []
    for field in FIELDS:
        membership = {par: [] for par in sites}
        for m in range(1, 13):
            (path,) = (NORMALS / field).glob(f"*_{m:02d}_bil.stn.csv")
            info = path.with_suffix("").with_suffix(".info.txt")
            xml = info.with_suffix("").with_suffix(".xml")
            meta = xml.read_text(encoding="latin1")
            assert "1991" in meta and "2020" in meta
            with path.open(encoding="latin1") as f:
                assert "provided input data" in next(f)
                keys = {(r["Network"], r["Station"]) for r in csv.DictReader(f)}
            sources.append(
                {
                    "file": path.name,
                    "sha256": digest(path),
                    "info_sha256": digest(info),
                    "xml_sha256": digest(xml),
                    "version": info.read_text().splitlines()[3].split(":")[-1].strip(),
                }
            )
            for par, ids in sites.items():
                membership[par].append(sorted(ids & keys))
        for par, months in membership.items():
            matches = {f"{net}/{key}" for group in months for net, key in group}
            overlap.append(
                {
                    "par": par,
                    "field": field,
                    "months": "".join("1" if group else "0" for group in months),
                    "hits": sum(map(bool, months)),
                    "matched": "|".join(sorted(matches)),
                }
            )
    write("normal_files.csv", sources)
    write("normal_inputs.csv", overlap)


if __name__ == "__main__":
    inputs()
