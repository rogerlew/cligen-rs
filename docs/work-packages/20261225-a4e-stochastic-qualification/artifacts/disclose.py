"""Build private per-climate quality disclosures and shareable summaries."""

import csv
import json

import numpy as np
import pandas as pd
from common import HERE, KEYS, D, X, digest, read, save
from forest import ARMS, DAYS, MODES
from probe import BIN
from weather import FIELDS, additional, normals, targets

SCHEMA = "a4e_quality_disclosure_v1"
STAGES = ["original", "rescore", "station", "refit", "center", "balance"]
LABELS = ["tmin_c", "tmax_c", "td_c", "solar_mj"]
NOTES = {
    "control": "A4a control. Scalar dew under constant pressure gives RH bounded at saturation. VPD is absent.",
    "center": "Conditional temperatures, solar energy and dew point. Storms and wind retain the parent values. The joint change cannot isolate humidity.",
    "dew": "Dew-point sensitivity only. Apply the conditional depression to the control midpoint. Dew affects both phase and melt.",
}


def csv_file(path, rows):
    with path.open("w") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def printed(path):
    rows = np.array(
        [
            list(map(float, line.split()))
            for line in path.read_text().splitlines()[15 : 15 + DAYS]
        ]
    )
    assert rows.shape == (DAYS, 13)
    result = normals(
        pd.DataFrame(
            rows[:, [1, 8, 7, 12, 9]],
            columns=["month", "tmin_c", "tmax_c", "tdew_c", "solar_langley_day"],
        ),
        3,
    )

    result["td_above_tmin"] = int((rows[:, 12] > rows[:, 8]).sum())
    return result


def lines(q):
    p = q["forcing"]
    rows = [
        f"# Tahoe · {p['profile']} · case {p['index']}",
        "",
        *q["limits"],
        "",
        f"Use tahoe.cli in the copied Blackwood decks. The {p['parent_profile']} parent used Fourier interpolation, burn 17 and faithful QC. It reached the retry cap {q['retry_cap']} times.",
        "",
        "## Mean absolute error against 2027.b6.7",
        "",
        "Each of the twelve calendar months has equal weight. Change is printed minus the corresponding printed control error.",
        "",
        "| Field | Full precision | Printed | Change |",
        "|---|---:|---:|---:|",
    ]
    for j, k in enumerate(FIELDS):
        rows.append(
            f"| {k} | {q['study']['mae'][j]:.3f} | {q['text']['mae'][j]:.3f} | {q['text_delta'][j]:+.3f} |"
        )
    rows.extend(
        [
            "",
            "## Signed printed departures",
            "",
            "| Month | Tmin °C | Tmax °C | Dew °C | Solar MJ/m²/day |",
            "|---|---:|---:|---:|---:|",
        ]
    )
    for j, v in enumerate(q["text"]["departure"], 1):
        rows.append(f"| {j} | " + " | ".join(f"{n:+.3f}" for n in v) + " |")
    rain = q["precipitation"]
    rows.extend(
        [
            "",
            "## Storm support",
            "",
            f"Printed annual precipitation averaged {rain['generated_mm']:.1f} mm against a station expectation of {rain['target_mm']:.1f} mm. The control and this climate share every printed storm. This comparison measures transfer to generated weather, without an observed gauge comparison.",
        ]
    )
    if q["support"]:
        rows.append(
            f"Of {rain['wet_days']} wet days, {q['support']['below']} fell below and {q['support']['above']} above the fitted monthly wet-depth range. The sampler uses the boundary rank there. No extrapolated weather response has been validated."
        )
    stats = q["study"]
    rows.extend(
        [
            "",
            f"At full precision, scalar pressure exceeded saturation at Tmin on {stats['above_tmin']} days and at Tmax on {stats['above_tmax']}. After printing, TD exceeded Tmin on {q['text']['td_above_tmin']} days. The text lost {p['trace_to_zero']} wet occurrences to rounding.",
            "",
            "## Blackwood test results",
            "",
            "Means over 45 complete water years. Near-freezing totals in quality.json cover the full 46 years. D and S denote distributed and standard hydrology. H adds hourly Harder–Pomeroy. Other runs use legacy RST. Day 1 is October 1.",
            "",
            "| Hill | Mode | Snow mm | Peak SWE mm | March 31 SWE mm | Depletion day | Surface export mm |",
            "|---|---|---:|---:|---:|---:|---:|",
        ]
    )
    for r in q["hydrology"]:
        m = r["mean"]
        rows.append(
            f"| {r['hill']} | {r['mode']} | {m['snow']:.1f} | {m['peak']:.1f} | {m['march']:.1f} | {m['depletion_day']:.1f} | {m['runoff']:.3f} |"
        )
    return "\n".join(
        [
            *rows,
            "",
            "See quality.json for targets, digests, seasonal counts, near-freezing partition and paired changes. Keep the full directory private.",
            "",
        ]
    )


def precipitation(root, idx, parent):
    path = root / "parents" / str(idx) / "tahoe.cli.quality.json"
    assert digest(path) == parent["quality"]
    control = read(path)
    fields = control["par_convergence"]
    months = [
        "jan",
        "feb",
        "mar",
        "apr",
        "may",
        "jun",
        "jul",
        "aug",
        "sep",
        "oct",
        "nov",
        "dec",
    ]
    wet = {k: fields["wet_day_fraction"][k] for k in months}
    depth = {k: fields["precip_wet_mean_mm"][k] for k in months}
    expectation = (
        sum(w["n"] * w["target"] * depth[k]["target"] for k, w in wet.items()) / 46
    )
    annual = control["interannual"]["annual"]["precip_total_mm"]
    return {
        "generated_mm": annual["mean"],
        "target_mm": expectation,
        "annual_sd_mm": annual["sd"],
        "wet_days": sum(m["n"] for m in depth.values()),
        "wet_fraction": wet,
        "depth_mm": depth,
    }


def tahoe(root, detail, snow):
    delivered = []
    for idx in (136, 137):
        parent = read(root / "parents/manifest.json")[idx - 100]
        base = root / "forest" / str(idx)
        reference = printed(base / "control/tahoe.cli")
        for arm in ARMS:
            folder = base / arm
            p = read(folder / "forcing.json")
            assert p["cli"] == digest(folder / "tahoe.cli") and p["method"] == digest(
                HERE / "forest.py"
            )
            assert p["full_precision"] == digest(next(folder.glob("*.parquet")))
            selected = [s for s in snow if s["case"] == idx and s["arm"] == arm]
            assert len(selected) == 8
            for s in selected:

                def contrast(a, mode, s=s, idx=idx):
                    other = next(
                        r
                        for r in snow
                        if (r["case"], r["arm"], r["hill"], r["mode"])
                        == (idx, a, s["hill"], mode)
                    )
                    return {k: v - other["mean"][k] for k, v in s["mean"].items()}

                s["vs_control"] = contrast("control", s["mode"])
                s["vs_rst"] = contrast(arm, s["mode"][-1])
            text = printed(folder / "tahoe.cli")
            q = {
                "schema": SCHEMA,
                "forcing": p,
                "site": KEYS[3],
                "station_release": "2027.b6.7",
                "fields": FIELDS,
                "targets": targets(3).tolist(),
                "text": text,
                "text_delta": (np.array(text["mae"]) - reference["mae"]).tolist(),
                "study": detail[idx - 100][arm],
                "study_delta": (
                    np.array(detail[idx - 100][arm]["mae"])
                    - detail[idx - 100]["control"]["mae"]
                ).tolist(),
                "protected": "all daily storm, calendar and wind bytes preserved against the paired control",
                "sampler_seed": None if arm == "control" else 20261224 + idx,
                "fit": None if arm == "control" else read(HERE / "seal.json")[3],
                "support": None
                if arm == "control"
                else read(root / "refit/manifest.json")[idx - 100]["seal"][
                    "depth_counts"
                ],
                "precipitation": precipitation(root, idx, parent),
                "retry_cap": parent["retries"],
                "warnings": parent["warnings"],
                "parent_quality": parent["quality"],
                "forest_binary": digest(BIN),
                "hydrology": selected,
                "units": "Temperatures in degrees C, energy in MJ/m²/day, depths in mm, vapor pressures in Pa. Seasons use synthetic calendar months. Near means wet midpoint within ±2 °C for daily weather and dispatched wet hours within ±2 °C for phase. Depletion is the first day after peak at or below 1 mm. Water years start October 1.",
                "source": "B3.8 historical storm and wind. 1996–2025 monthly station normals. PRISM and gridMET dew-point blend 3:1. A4e samples the PRISM product alone.",
                "limits": [
                    NOTES[arm],
                    "Internal sensitivity only. The 16,802 synthetic days labelled 1980–2025 do not correspond to observed events. Tahoe is unlocalized. Wind and storm parameters are historical.",
                    "Forest 1.3.3 uses printed daily dew point only and bounds hourly humidity at saturation. The sidecar has no measured hourly timing. No independent local phase, snow or runoff validation.",
                ],
            }
            save(folder / "quality.json", q)
            (folder / "QUALITY.md").write_text(lines(q))
            delivered.append(
                {
                    **p,
                    "arm": arm,
                    "quality": digest(folder / "quality.json"),
                    "readme": digest(folder / "QUALITY.md"),
                    "decks": {m: digest(folder / m / "deck.json") for m in MODES},
                }
            )
    return delivered


def core(root, detail, out):
    table = []
    cases = []
    old = [json.loads(line) for line in (D / "scores.jsonl").read_text().splitlines()]
    for arm in STAGES:
        if arm == "original":
            records = old
            groups = read(D / "decision.json")["groups"]
        elif arm == "rescore":
            records = read(root / "rescore.json")
            groups = read(root / "rescore-groups.json")
        else:
            records = read(root / arm / "scores.json")
            groups = read(root / arm / "groups.json")
        assert len(records) == 36 and len(groups) == 12
        for j, g in enumerate(groups):
            group = records[j * 3 : j * 3 + 3]
            valid = [r for r in group if "parent_failure" not in r]
            assert len(valid) == g["n"]
            for k, r in enumerate(group):
                idx = r["index"]
                assert idx == 100 + 3 * j + k
                rec = {"arm": arm, "case": idx, "scenario": r["scenario"]}
                if "parent_failure" in r:
                    cases.append({**rec, "failure": r["parent_failure"]})
                else:
                    cases.append(
                        {
                            **rec,
                            "control_mae": r["a4a"]["station_mean_mae"],
                            "candidate_mae": r["a4c"]["station_mean_mae"],
                            "monthly": r["monthly_sha256"],
                        }
                    )
            row = {
                "stage": arm,
                "site": g["site"],
                "years": g["years"],
                "family": g["family"],
                "n": len(valid),
            }
            for key, col in zip(LABELS, [0, 1, 4, 3], strict=True):
                a, b = np.array(
                    [
                        [r[t]["station_mean_mae"][col] for r in valid]
                        for t in ("a4a", "a4c")
                    ]
                )
                delta = np.median(b - a)
                assert abs(delta - g["station_delta"][key]) < 1e-10
                for stat, value in [
                    ("parent", np.median(a)),
                    ("candidate", np.median(b)),
                    ("paired", delta),
                    ("min_change", min(b - a)),
                    ("max_change", max(b - a)),
                ]:
                    row[f"{key}_{stat}"] = round(float(value), 6)
            for metric in ["mean", "amount", "lag"]:
                row["power_" + metric + "_improved"] = g["improved_fields"][metric]
                assert not g["power_missing"]
            for field in [
                "nonpositive",
                "invalid_rh_proxy",
                "zero_min",
                "cold_gt",
                "warm_gt",
            ]:
                row[field] = sum(r["a4c"][field] for r in valid)
            for field in ["below", "above"]:
                row[field] = sum(r["a4c"][field]["n"] for r in valid)
            table.append(row)
    csv_file(out / "groups.csv", table)
    save(
        root / "cases.json",
        {
            "schema": SCHEMA,
            "fields": ["Tmin_C", "Tmax_C", "range_C", "solar_MJ_m2_day", "TD_C"],
            "records": cases,
        },
    )
    events = []
    for i in range(3):
        for arm in ["control", "station", "refit", "center", "balance"]:
            group = [r[arm] for r in detail[12 * i : 12 * i + 12] if arm in r]
            for season in ["DJF", "MAM", "JJA", "SON"]:
                s = [v["seasons"][season] for v in group]
                row = {"site": KEYS[i], "arm": arm, "season": season}
                for k in ["days", "wet", "cold", "warm", "near", "near_mm"]:
                    row[k] = round(sum(v[k] for v in s), 4)
                for kind in ["dry", "wet", "near"]:

                    def count(v, kind=kind):
                        return v["days"] - v["wet"] if kind == "dry" else v[kind]

                    n = sum(map(count, s))
                    row[kind + "_td_c"] = (
                        round(
                            sum(count(v) * v[kind + "_td_c"] for v in s if count(v))
                            / n,
                            4,
                        )
                        if n
                        else None
                    )
                events.append(row)
    csv_file(out / "seasons.csv", events)


def publish(name):
    root = X / name
    out = root / "summary"
    out.mkdir(exist_ok=True)
    detail = read(root / "additional.json")
    core(root, detail, out)
    snow = read(root / "forest/snow.json")
    delivered = tahoe(root, detail, snow)
    save(out / "delivery.json", delivered)
    csv_file(
        out / "snow.csv",
        [
            {
                **{k: r[k] for k in ["case", "arm", "hill", "mode", "depletions"]},
                **{
                    k: round(r[k], 6)
                    for k in [
                        "received",
                        "rain",
                        "snow",
                        "omitted",
                        "near_snow",
                        "near_rain",
                        "near_hours",
                        "near_supersaturated",
                    ]
                },
                **{"mean_" + k: round(v, 6) for k, v in r["mean"].items()},
            }
            for r in snow
        ],
    )
    records = read(root / "parents/manifest.json")
    receipts = {
        str(r["index"]): {
            **{k: v for k, v in r.items() if k != "warnings"},
            "warning_count": len(r["warnings"]),
        }
        for r in records
    }
    save(out / "parents.json", receipts)
    paths = [
        "kmws.json",
        "additional.json",
        "cases.json",
        "forest/snow.json",
        "rescore.json",
        "rescore-groups.json",
        "parents/manifest.json",
        "parents/wind.json",
        "dew/manifest.json",
    ]
    paths += [
        f"{arm}/{key}.json"
        for arm in STAGES[2:]
        for key in ("manifest", "scores", "groups")
    ]
    save(out / "checks.json", {p: digest(root / p) for p in paths})


if __name__ == "__main__":
    additional()
    for name in ("first", "second"):
        publish(name)
    for file in (X / "first/summary").iterdir():
        assert digest(file) == digest(X / "second/summary" / file.name)
        if (HERE / file.name).exists():
            assert digest(file) == digest(HERE / file.name), file
