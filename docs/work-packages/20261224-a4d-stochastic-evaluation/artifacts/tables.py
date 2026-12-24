"""Reproduce the descriptive tables without pooling groups for gate decisions."""

import json
import numpy as np

from inputs import HERE, SITES

q = json.loads((HERE / "decision.json").read_bytes())
records = list(map(json.loads, (HERE / "scores.jsonl").read_bytes().splitlines()))
labels = {
    site["id"]: label
    for site, label in zip(SITES, ["New Meadows", "Mt Wilson", "Fish Springs"])
}


def pair(fn, prec=2):
    return " → ".join(
        f"{np.median([fn(x[tag]) for x in rows]):.{prec}f}" for tag in ["a4a", "a4c"]
    )


print("""# A4d score tables

## Station gate

Median paired increase in monthly absolute error, candidate minus
baseline. A positive entry above 0.5 fails. Temperatures use °C,
solar uses MJ/m²/day. Two-run estimates describe incomplete cells.
The final column counts fields with smaller monthly mean errors
against POWER, out of seven. None met the no-increase rule.

| Station | Years | RNG | Pairs | Tmin | Tmax | TD | Solar | POWER |
|---|---:|---|---:|---:|---:|---:|---:|---:|""")
for g in q["groups"]:
    print(
        "|",
        labels[g["site"]],
        "|",
        g["years"],
        "|",
        g["family"],
        "|",
        g["n"],
        "|",
        " | ".join(f"{v:.3f}" for v in g["station_delta"].values()),
        "|",
        g["improved_fields"]["mean"],
        "|",
    )

print("""
## Reference comparisons

Each pair shows A4a → A4c. These are descriptive medians across
completed runs at each site. The actual decision uses paired error
changes within each station, horizon and RNG family. POWER and PRISM
columns use monthly mean absolute errors. The lag column gives the
monthly error of lag-one correlation for TD against the named source.

| Station | Source | Tmin °C | Tmax °C | Solar MJ/m²/day | TD °C | VPDmin Pa | VPDmax Pa | TD lag |
|---|---|---:|---:|---:|---:|---:|---:|---:|""")
for i, label in enumerate(labels.values()):
    rows = [r for r in records if r["scenario"][0] == i and "a4c" in r]
    for source in ("power", "prism"):
        values = []
        for k, j in [("mean", j) for j in (0, 1, 3, 4, 5, 6)] + [("lag", 4)]:
            values.append(
                " → ".join(
                    f"{np.median([r['errors'][source][k][j][t] for r in rows]):.3f}"
                    for t in ["a4a", "a4c"]
                )
            )
        print("|", label, "|", source, "|", " | ".join(values), "|")
print("""
Direct GHCN-D monthly temperature errors use eligible daily records
grouped by calendar month. The gridMET comparison uses RH percentage
points and endpoint proxies for A4c, with no repairs.

| Station | GHCN Tmin °C | GHCN Tmax °C | gridMET RHmin | gridMET RHmax |
|---|---:|---:|---:|---:|""")
for i, label in enumerate(labels.values()):
    rows = [r for r in records if r["scenario"][0] == i and "a4c" in r]
    values = [pair(lambda x: x["point_mae"]["mean"][j]["mae"]) for j in (1, 2)]
    values.extend(
        pair(lambda x: x["rh_mae"]["gridmet"]["mean"][j]["mae"]) for j in (0, 1)
    )
    print("|", label, "|", " | ".join(values), "|")
print("""
## Wet-depth exceptions

Counts include each simulated trajectory. Some trajectories repeat
precipitation. They are not independent storm samples. Maximum excess
is above the fitted monthly maximum in mm. The paired means describe
only the above-range days.

| Station | Wet | Below | Above | Max excess | Range °C | Solar MJ/m²/day | VPDmax Pa |
|---|---:|---:|---:|---:|---:|---:|---:|""")
for i, label in enumerate(labels.values()):
    rows = [r for r in records if r["scenario"][0] == i and "a4c" in r]
    wet = sum(x["a4a"]["events"]["wet"] for x in rows)
    low, high = [sum(x["a4c"][k]["n"] for x in rows) for k in ("below", "above")]
    maximum = max(x["a4c"]["above"]["max_gap_mm"] or 0 for x in rows)

    def weather(tag, j):
        return (
            sum(
                x[tag]["above"]["n"] * x[tag]["above"]["mean_weather"][j]
                for x in rows
                if x[tag]["above"]["n"]
            )
            / high
        )

    values = [
        " → ".join(f"{weather(t, j):.2f}" for t in ("a4a", "a4c")) for j in (2, 3, 6)
    ]
    print(
        "|",
        label,
        "|",
        wet,
        "|",
        low,
        "|",
        high,
        "|",
        round(maximum, 3),
        "|",
        " | ".join(values),
        "|",
    )
