"""Render the public notebook and attach only digest-approved release files."""

import csv
import json
from pathlib import Path

from agreement import WORK, sha, verified

A = WORK / "20261224-us-2027-b5a-b6/artifacts"
STATIC = Path(__file__).parent / "static"
REPO = "https://github.com/rogerlew/cligen-rs/blob/32c9e713f9fb4fd0e9cf037a7640f82309f51806/docs/work-packages"
STUDY = "fa5220f5cbdf21c6e09599832cc9b4f336ea3bb0572b70c3bc4256a5e764bc2b"


UPDATED = WORK / "20261224-us-2027-b310/artifacts"
PROMOTION = WORK / "20261224-us-2027-b38-promotion/artifacts"


def revisions(folder=A):
    # Keep the as-released B3.10 evidence intact. Only explorer grades change.
    if folder == UPDATED:
        folder = WORK / "20261224-us-2027-period-fix/artifacts"
    with (folder / "revision.csv").open() as f:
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


def inventory_tables(report):
    groups = []
    for role in ("fit", "calibration", "evaluation"):
        summary = report["summary"][role]
        count = sum(summary["daily"].values())
        normal = count - summary["norm81"].get("0", 0)
        daily = count - summary["daily"].get("0", 0)
        label = "Development" if role == "fit" else role.title()
        groups.append(
            f'<tr><th scope="row">{label}</th><td>{count}</td><td>{normal}</td><td>{daily}</td></tr>'
        )
    locations = []
    for name, site in report["sites"].items():
        changed = (
            ", ".join(
                grid
                for grid in ("PRISM", "Daymet", "gridMET")
                if site["cells"][grid.lower()] != site["ars_cells"][grid.lower()]
            )
            or "None"
        )
        locations.append(
            f'<tr><th scope="row">{name}</th><td>{site["ars"].upper()}</td><td>{site["offset_m"]:.1f}</td><td>{changed}</td></tr>'
        )
    return "".join(groups), "".join(locations)


def notebook(catalog, packages=None):
    verified(STATIC / "daymet.json", STUDY)
    files = {
        name: (A / name).read_bytes()
        for name in ("comparison.json", "errors.json", "releases.json")
    }
    for asset in ("balance.json", "diagnosis.json"):
        files[asset] = (WORK / "20261224-us-2027-b33/artifacts" / asset).read_bytes()
    files["persistence.json"] = (
        WORK / "20261224-us-2027-b34/artifacts/persistence.json"
    ).read_bytes()
    for asset in ("continuation.json", "sensitivity.json"):
        files[asset] = (WORK / "20261224-us-2027-b35/artifacts" / asset).read_bytes()
    for asset in ("monthly.json", "by_month.json"):
        files[asset] = (WORK / "20261224-us-2027-b36/artifacts" / asset).read_bytes()
    study37 = WORK / "20261224-us-2027-b37/artifacts"
    files["frequency.json"] = (study37 / "frequency.json").read_bytes()
    files["onset.json"] = (study37 / "diagnosis.json").read_bytes()
    for asset in ("joint.json", "contrast.json"):
        files[asset] = (WORK / "20261224-us-2027-b38/artifacts" / asset).read_bytes()
    report = json.loads(
        (WORK / "20261224-us-2027-b39/artifacts/screen.json").read_bytes()
    )
    matches, locations = inventory_tables(report)
    files["independence.json"] = json.dumps(
        {k: report[k] for k in ("summary", "sites")}, sort_keys=True
    ).encode()
    files["windows.json"] = (UPDATED / "windows.json").read_bytes()
    files["normals.json"] = (PROMOTION / "normals.json").read_bytes()
    files["changes38.json"] = (PROMOTION / "comparison.json").read_bytes()
    investigations = {
        "regions": "regions",
        "independence": "independence",
        "joint": "balance",
        "balance": "balance",
        "persistence": "persistence",
        "continuation": "balance",
        "monthly": "monthly",
        "frequency": "frequency",
    }
    for script in sorted(set(investigations.values())):
        files[script + ".js"] = (STATIC / (script + ".js")).read_bytes()
    files["SOURCES.md"] = (A / "rights.md").read_bytes()
    releases = (
        json.loads((UPDATED / "releases.json").read_bytes())
        | json.loads((PROMOTION / "releases.json").read_bytes())
        | json.loads(files["releases.json"])
    )
    files["releases.json"] = json.dumps(releases, indent=2).encode()
    descriptions = {
        "B3.8": "Comparison baseline",
        "B3.1": "Reference with Daymet",
        "B3.2": "Experiment without Daymet precipitation",
    }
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
        period = r.get("normal_period", "1991-2020").replace("-", "–")
        description = (
            "Updated 30-year normals"
            if version == "2027.b6.3"
            else descriptions[r["reconciliation"]]
        )
        downloads += f"""<article><h2>{version} · {r["reconciliation"]}</h2>
        <p>{period} · {description} · <a href="{link}">View New Meadows</a></p>
        <p>{status}</p><p>SHA-256<br><code>{r["archive"]}</code></p></article>"""
    template = (STATIC / "index.html").read_text()
    header = template[template.index("<header>") : template.index("</header>") + 9]
    for page, title in [
        ("regions", "Regional climate normals"),
        ("daymet", "Daymet precipitation"),
        ("balance", "Monthly precipitation constraint"),
        ("persistence", "Rain after wet and dry days"),
        ("continuation", "Changing rain after a wet day"),
        ("monthly", "Monthly precipitation and wet days"),
        ("frequency", "Wet-day frequency and persistence"),
        ("joint", "Wet-day frequency and persistence together"),
        ("independence", "Independent precipitation evidence"),
        ("observations", "Observations and fit errors"),
        ("decisions", "Decision log"),
        ("releases", "Versions and replay"),
    ]:
        name = page + ".html"
        active = "daymet.html" if page in investigations and page != "regions" else name
        if page == "observations":
            active = "./#guide"
        current = "page" if active == name else "location"
        nav = header.replace(
            f'href="{active}"', f'aria-current="{current}" href="{active}"'
        )
        body = (
            (STATIC / name)
            .read_text()
            .replace("@REPO@", REPO)
            .replace(
                "@B33@",
                "https://github.com/rogerlew/cligen-rs/blob/80b38871f5c0c8a6018a7a3b5d52769cd5645752/docs/work-packages/20261224-us-2027-b33/artifacts",
            )
            .replace(
                "@B34@",
                "https://github.com/rogerlew/cligen-rs/blob/511671903a3bc6452baee6bc12828a9be77b51c5/docs/work-packages/20261224-us-2027-b34/artifacts",
            )
            .replace(
                "@B35@",
                "https://github.com/rogerlew/cligen-rs/blob/6ac97c61823d556f089c4903118631eefc1e68d7/docs/work-packages/20261224-us-2027-b35/artifacts",
            )
            .replace(
                "@B36@",
                "https://github.com/rogerlew/cligen-rs/blob/b8c09a3c042b35189489be7901806754e8332056/docs/work-packages/20261224-us-2027-b36/artifacts",
            )
            .replace(
                "@B37@",
                "https://github.com/rogerlew/cligen-rs/blob/56ace2480decffb64b092ab2290c25fb292d5c3e/docs/work-packages/20261224-us-2027-b37/artifacts",
            )
            .replace(
                "@B38@",
                "https://github.com/rogerlew/cligen-rs/blob/fe237a271641425734dff908db0eb8d631a0b9be/docs/work-packages/20261224-us-2027-b38/artifacts",
            )
            .replace(
                "@B39@",
                "https://github.com/rogerlew/cligen-rs/blob/3cb2c873e6ec09b7799ee8f1686d16518a3919a5/docs/work-packages/20261224-us-2027-b39/artifacts",
            )
            .replace("@MATCHES@", matches)
            .replace("@LOCATIONS@", locations)
            .replace("@DOWNLOADS@", downloads)
            .replace("@ERRORS@", error_rows(json.loads(files["errors.json"])))
        )
        extra = (
            '<link rel="stylesheet" href="daymet.css"><script defer src="map.js"></script><script defer src="daymet.js"></script>'
            if page == "daymet"
            else ""
        )
        if page in investigations:
            extra = f'<script defer src="{investigations[page]}.js"></script>'
        if page in ("monthly", "frequency"):
            extra += '<script defer src="balance.js"></script>'
        files[name] = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title} · CLIGEN</title>
<link rel="icon" href="data:,"><link rel="stylesheet" href="atlas.css">{extra}</head>
<body data-study="{STUDY}" data-catalog="{catalog}"><a class="skip" href="#main">Skip to content</a>
{nav}{body}</body></html>""".encode()
    return files
