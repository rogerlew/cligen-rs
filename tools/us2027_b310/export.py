"""Stage one immutable 1996–2025 snapshot with the B6 readers and writer."""

import json
import sys
from collections import defaultdict
from pathlib import Path

import pandas as pd
from model import OLD, PROOF, SOURCES, STORE, digest, sha

# isort: split
from develop import save_json
from inputs import selector
from positive import PRIOR, VERSION

import release


def run(science, out):
    assert out.resolve().is_relative_to(STORE)
    positive = (science / "support.json").exists()
    locations = science / "locations.json"
    reviewed = json.loads(locations.read_bytes()) if locations.exists() else {}
    available = science / "available.json"
    extended = available.exists()
    dew = science / "dew.json"
    paired = dew.exists()
    version = (
        "2027.b6.7"
        if paired
        else "2027.b6.6"
        if extended
        else "2027.b6.5"
        if reviewed
        else VERSION
        if positive
        else PRIOR
    )
    folder = out / version
    folder.mkdir(parents=True)
    sites = selector("stations.csv")
    df = pd.read_parquet(science / "parameters.parquet")
    assert len(df) == 2765 * 144 and not df.duplicated(["par", "month", "field"]).any()
    inputs, rows, loss = {}, [], defaultdict(list)
    for par, part in df.groupby("par"):
        if part.final_flag.eq("U").all():
            continue
        site = sites[par] | reviewed.get(par, {})
        inputs[par], annual = release.transport(
            folder,
            par,
            part.to_dict("records"),
            site,
            loss,
            source=STORE / "elevations" if par in reviewed else release.SOURCE,
        )
        row = [site[k] for k in release.FIELDS]
        row[0] = par[:2].upper()
        rows.append([*row, annual])
    assert len(rows) == OLD["stations"]
    db = release.catalog(folder, rows)
    credits = (release.A / "rights.md").read_bytes()
    (folder / "SOURCES.md").write_bytes(credits)
    sources = {
        "B12-1": OLD["source_manifest"],
        **{s: json.loads((PROOF / (s + ".json")).read_bytes()) for s in SOURCES},
    }
    if reviewed:
        sources["reviewed_locations"] = sha(locations)
        sources["grid_replacements"] = sha(science / "grid_reads.json")
    save_json(out / "inputs.json", sources)
    recipe = {k: OLD["recipe"][k] for k in ("odds_ww", "odds_wd", "training_blocks")}
    recipe.update(
        fit_period="1991-2020",
        parameters=sha(science / "parameters.parquet"),
        grid_reads=sha(science / "grid_reads.json"),
    )
    if positive:
        recipe.update(
            precipitation_support="positive_events",
            support_sha256=sha(science / "support.json"),
        )
    if reviewed:
        recipe.update(station_revision="us-2015@2026.07.1")
    if extended:
        recipe.update(
            precipitation_support="available_grids",
            series="1996-2025_native_full",
            dew_point="prism_gridmet_sph_daymet_vp_family",
            availability_sha256=sha(available),
        )
    if paired:
        recipe["dew_point"] = json.loads(dew.read_bytes())
    identity = {
        "collection": "us-2027",
        "version": version,
        "revision": 8
        if paired
        else 7
        if extended
        else 6
        if reviewed
        else 5
        if positive
        else 4,
        "reconciliation": "B3.8",
        "normal_period": "1996-2025",
        "recipe": recipe,
        "database": db,
        "source_manifest": sha(out / "inputs.json"),
        "binary": release.binary(),
        "document_schema": 1,
        "par_format": "cligen_par_5_32_3",
        "sources": digest(credits),
        "provisional": True,
    }
    save_json(folder / "manifest.json", {**identity, "stations": inputs})
    receipt = {
        **identity,
        "stations": len(rows),
        "excluded": len(sites) - len(rows),
        "manifest": sha(folder / "manifest.json"),
        "max_roundtrip_error": {k: max(v) for k, v in loss.items()},
        "updated": sum(map(len, loss.values())),
        "archive": release.bundle(folder),
    }
    assert (
        receipt["updated"]
        == json.loads((science / "coverage.json").read_bytes())[
            "estimated" if extended else "graded"
        ]
    )
    save_json(out / "releases.json", {version: receipt})
    print(version, receipt["updated"], receipt["archive"])


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
