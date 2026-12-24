"""Render the public notebook and attach only digest-approved release files."""

import csv
import json
from pathlib import Path

from agreement import WORK, sha, verified

A = WORK / "20261224-us-2027-b5a-b6/artifacts"
STATIC = Path(__file__).parent / "static"
REPO = "https://github.com/rogerlew/cligen-rs/blob/32c9e713f9fb4fd0e9cf037a7640f82309f51806/docs/work-packages"
STUDY = "fa5220f5cbdf21c6e09599832cc9b4f336ea3bb0572b70c3bc4256a5e764bc2b"


def revisions():
    with (A / "revision.csv").open() as f:
        rows = list(csv.DictReader(f))
    summaries = {
        r["par"]: {
            "grade": r["grade"],
            "counts": [int(r[k]) for k in "dneu"],
            "cells": r["cells"],
            "flags": r["flags"],
            "change": r["change"],
        }
        for r in rows
    }
    assert len(rows) == len(summaries) == 2765
    return summaries


def error_rows(report):
    labels = {
        "p_mean": "Wet-day mean (mm)",
        "p_sd": "Wet-day standard deviation (mm)",
        "p_skew": "Wet-day skew",
        "ww": "Wet after wet (fraction)",
        "wd": "Wet after dry (fraction)",
        "wet": "Wet-day frequency (fraction)",
        "yield_mm": "Precipitation per calendar day (mm)",
    }
    rows = []
    for field, label in labels.items():
        values = []
        for key in ("common_positive", "common_mm1"):
            old, new = report["tests"][key]["errors"][field]
            values.append(f"<td>{old[1]:.4f} → {new[1]:.4f}</td>")
        rows.append(f'<tr><th scope="row">{label}</th>{"".join(values)}</tr>')
    return "".join(rows)


def notebook(catalog, packages=None):
    verified(STATIC / "daymet.json", STUDY)
    files = {
        name: (A / name).read_bytes()
        for name in ("comparison.json", "errors.json", "releases.json")
    }
    files["SOURCES.md"] = (A / "rights.md").read_bytes()
    releases = json.loads(files["releases.json"])
    downloads = ""
    for version, r in releases.items():
        name = version + ".tar.gz"
        assert r["sources"] == sha(files["SOURCES.md"])
        if packages:
            files[name] = verified(packages / name, r["archive"]).read_bytes()
            status = f'<a href="{name}" download>Download {version} (.tar.gz)</a>'
        else:
            status = "Archive staged for review. Download unavailable in this build."
        link = f"stations/?collection=us-2027&amp;version={version}&amp;station=id106388.par"
        downloads += f"""<article><h2>{version} · {r["reconciliation"]}</h2>
        <p>{"Reference with Daymet" if r["revision"] == 1 else "Experiment without Daymet precipitation"} · <a href="{link}">View New Meadows</a></p>
        <p>{status}</p><p>SHA-256<br><code>{r["archive"]}</code></p></article>"""
    template = (STATIC / "index.html").read_text()
    header = template[template.index("<header>") : template.index("</header>") + 9]
    for page, title in [
        ("daymet", "Daymet precipitation"),
        ("decisions", "Decision log"),
        ("releases", "Versions and replay"),
    ]:
        name = page + ".html"
        nav = header.replace(f'href="{name}"', f'aria-current="page" href="{name}"')
        body = (
            (STATIC / name)
            .read_text()
            .replace("@REPO@", REPO)
            .replace("@DOWNLOADS@", downloads)
            .replace("@ERRORS@", error_rows(json.loads(files["errors.json"])))
        )
        extra = (
            '<link rel="stylesheet" href="daymet.css"><script defer src="map.js"></script><script defer src="daymet.js"></script>'
            if page == "daymet"
            else ""
        )
        files[name] = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title} · CLIGEN</title>
<link rel="icon" href="data:,"><link rel="stylesheet" href="atlas.css">{extra}</head>
<body data-study="{STUDY}" data-catalog="{catalog}"><a class="skip" href="#main">Skip to content</a>
{nav}{body}</body></html>""".encode()
    return files
