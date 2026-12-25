"""Render the public notebook and attach only digest-approved release files."""

import csv
import json
from pathlib import Path

from agreement import WORK, sha, verified

A = WORK / "20261224-us-2027-b5a-b6/artifacts"
STATIC = Path(__file__).parent / "static"
REPO = "https://github.com/rogerlew/cligen-rs/blob/32c9e713f9fb4fd0e9cf037a7640f82309f51806/docs/work-packages"
STUDY = "fa5220f5cbdf21c6e09599832cc9b4f336ea3bb0572b70c3bc4256a5e764bc2b"


DEW = WORK / "20261225-us-2027-dew-point/artifacts"
NATIVE = WORK / "20261225-us-2027-single-source/artifacts"
LOCATIONS = WORK / "20261225-us-2027-elevations/artifacts"
POSITIVE = WORK / "20261225-us-2027-positive-events/artifacts"
UPDATED = WORK / "20261224-us-2027-b310/artifacts"
PROMOTION = WORK / "20261224-us-2027-b38-promotion/artifacts"


STUDIES = (
    (
        "daymet",
        "Daymet precipitation",
        "Where does Daymet differ most from PRISM and gridMET? Map the annual differences and compare monthly estimates in the chart.",
    ),
    (
        "balance",
        "Monthly totals and wet days",
        "B3.3 brought monthly totals closer to gauge measurements. Why did the model still predict too many wet days?",
    ),
    (
        "persistence",
        "Rain after wet and dry days",
        "Which grids make wet spells last too long? See how the answer changes when a wet day requires at least 1 mm of rain.",
    ),
    (
        "continuation",
        "Shorter wet spells",
        "What happens if we leave gridMET out of just one estimate, the chance of rain after a wet day?",
    ),
    (
        "monthly",
        "Rainfall per wet day",
        "What changes when we estimate monthly rainfall from PRISM and gridMET, then divide by the number of wet days predicted by B3.5?",
    ),
    (
        "frequency",
        "How wet spells start",
        "Can PRISM improve the wet-day count if we keep the same chance of rain continuing?",
    ),
    (
        "joint",
        "Wet-day counts and spell length",
        "B3.8 changed both how often wet spells start and how long they last. Compare its estimates with the gauges.",
    ),
    (
        "independence",
        "Independent gauges",
        "Could gauges we set aside for testing have helped create the grids? See which stations appeared in PRISM’s records.",
    ),
    (
        "dewpoint",
        "Dew point and summer dryness",
        "Why does Daymet look so dry in the West? Compare the grids, then test two dew-point estimates and their blend against 41 NOAA stations.",
    ),
)


def study_links(page):
    links = ['<a href="investigations.html">All investigations</a>']
    for number, (slug, title, _) in enumerate(STUDIES, 1):
        label = f"{number:02} · {title}"
        current = ' aria-current="page"' if slug == page else ""
        links.append(
            f'<a href="{slug}.html" aria-label="{label}" title="{label}"{current}>{number:02}</a>'
        )
    return (
        '<div class="study-links" role="navigation" aria-label="Investigations">'
        + "".join(links)
        + "</div>"
    )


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
            **({"direct": r["direct"]} if "direct" in r else {}),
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


def dew_errors():
    stats = json.loads((DEW / "study.json").read_bytes())["monthly"]["Annual"]
    labels = {
        "PRISM": "PRISM",
        "gridMET q": "gridMET",
        "Daymet VP": "Daymet",
        "B3.8 blend": "Previous blend",
        "Selected": "75/25 blend",
    }
    rows = []
    for key, label in labels.items():
        row = stats[key]
        assert row["n"] == 492
        values = [f"{row['mean']:+.3f}", f"{row['mae']:.3f}", f"{row['rmse']:.3f}"]
        cells = "".join(f"<td>{v.replace('-', '−')}</td>" for v in values)
        rows.append(f'<tr><th scope="row">{label}</th>{cells}</tr>')
    return "".join(rows)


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
    files["windows.json"] = (NATIVE / "windows.json").read_bytes()
    files["normals.json"] = (PROMOTION / "normals.json").read_bytes()
    files["changes38.json"] = (PROMOTION / "comparison.json").read_bytes()
    files["dewpoint.json"] = (DEW / "plots.json").read_bytes()
    files["dewpoint.css"] = (STATIC / "dewpoint.css").read_bytes()
    scripts = {
        "dewpoint": "dewpoint",
        "regions": "regions",
        "independence": "independence",
        "joint": "balance",
        "balance": "balance",
        "persistence": "persistence",
        "continuation": "balance",
        "monthly": "monthly",
        "frequency": "frequency",
    }
    for script in sorted(set(scripts.values())):
        files[script + ".js"] = (STATIC / (script + ".js")).read_bytes()
    files["SOURCES.md"] = (A / "rights.md").read_bytes()
    releases = (
        json.loads((DEW / "releases.json").read_bytes())
        | json.loads((NATIVE / "releases.json").read_bytes())
        | json.loads((LOCATIONS / "releases.json").read_bytes())
        | json.loads((POSITIVE / "releases.json").read_bytes())
        | json.loads((UPDATED / "releases.json").read_bytes())
        | json.loads((PROMOTION / "releases.json").read_bytes())
        | json.loads(files["releases.json"])
    )
    files["releases.json"] = json.dumps(releases, indent=2).encode()
    changes = {
        "2027.b6.7": "Switched dew point to 75% PRISM and 25% gridMET, with Daymet as a fallback.",
        "2027.b6.6": "Used full grid records and labeled single-source estimates S.",
        "2027.b6.5": "Corrected elevations and resampled the grids at 65 revised locations.",
        "2027.b6.4": "Removed the 30-event minimum for dry months.",
        "2027.b6.3": "Updated the 30-year normals from 1991–2020 to 1996–2025.",
        "2027.b6.2": "Estimated monthly precipitation totals and wet-day frequency separately.",
        "2027.b6.1": "Excluded Daymet from precipitation estimates.",
        "2027.b4.1": "Established the 1991–2020 reference using all three precipitation grids.",
    }
    release_rows = "".join(
        f'<tr><th scope="row">{version}</th><td>{r["reconciliation"]}</td>'
        f"<td>{changes[version]}</td></tr>"
        for version, r in sorted(releases.items(), key=lambda item: -item[1]["revision"])
    )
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
            if version == "2027.b6.7"
            else "Three-source dew point"
            if version == "2027.b6.6"
            else "Reviewed station locations, before single-source grading"
            if version == "2027.b6.5"
            else "Before the station location corrections"
            if version == "2027.b6.4"
            else "Earlier 1996–2025 snapshot with the 30-event cutoff"
            if version == "2027.b6.3"
            else descriptions[r["reconciliation"]]
        )
        downloads += f"""<article><h2>{version} · {r["reconciliation"]}</h2>
        <p>{period} · {description} · <a href="{link}">View New Meadows</a></p>
        <p>{status}</p><p>SHA-256<br><code>{r["archive"]}</code></p></article>"""
    template = (STATIC / "index.html").read_text()
    header = template[template.index("<header>") : template.index("</header>") + 9]
    studies = "".join(
        f'<article><h2><a href="{slug}.html">{number:02} · {title}</a></h2><p>{summary}</p></article>'
        for number, (slug, title, summary) in enumerate(STUDIES, 1)
    )
    study_pages = {slug for slug, _, _ in STUDIES}
    dew_table = dew_errors()
    stylesheet = sha((STATIC / "atlas.css").read_bytes())
    daymet_style = sha((STATIC / "daymet.css").read_bytes())
    for page, title in [
        ("about", "About the US 2027 station collection"),
        ("guide", "Station guide"),
        ("regions", "Regional climate normals"),
        ("investigations", "Investigations"),
        *((slug, title) for slug, title, _ in STUDIES),
        ("observations", "Observations and fit errors"),
        ("decisions", "Decision log"),
        ("releases", "Versions and replay"),
    ]:
        name = "guide.htm" if page == "guide" else page + ".html"
        active = "investigations.html" if page in study_pages else name
        if page == "observations":
            active = "guide.htm"
        current = "page" if active == name else "location"
        nav = header.replace(
            f'href="{active}"', f'aria-current="{current}" href="{active}"'
        )
        body = (
            (STATIC / name)
            .read_text()
            .replace("@REPO@", REPO)
            .replace("@DEW_ERRORS@", dew_table)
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
            .replace("@RELEASE_ROWS@", release_rows)
            .replace("@DOWNLOADS@", downloads)
            .replace("@ERRORS@", error_rows(json.loads(files["errors.json"])))
        )
        if page in study_pages:
            body = body.replace("@STUDY_LINKS@", study_links(page))
        elif page == "investigations":
            body = body.replace("@STUDIES@", studies)
        extra = (
            f'<link rel="stylesheet" href="daymet.css?v={daymet_style}"><script defer src="map.js"></script><script defer src="daymet.js"></script>'
            if page == "daymet"
            else ""
        )
        if page in scripts:
            extra = f'<script defer src="{scripts[page]}.js"></script>'
        if page == "dewpoint":
            extra += '<link rel="stylesheet" href="dewpoint.css">'
        if page in ("monthly", "frequency"):
            extra += '<script defer src="balance.js"></script>'
        files[name] = f"""<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title} · CLIGEN</title>
<link rel="icon" href="data:,"><link rel="stylesheet" href="atlas.css?v={stylesheet}">{extra}</head>
<body data-study="{STUDY}" data-catalog="{catalog}"><a class="skip" href="#main">Skip to content</a>
{nav}{body}</body></html>""".encode()
    return files
