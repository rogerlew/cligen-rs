"""Verify new evidence against the prior verified private preview."""

import json
import sys
from pathlib import Path


def check(old, new):
    prior = json.loads((old / "catalog.json").read_bytes())
    after = json.loads((new / "catalog.json").read_bytes())
    scales = after.pop("scales")
    assert len(scales) == 12
    count = 0
    compared = 0
    for site in after["stations"]:
        site.pop("offset")
        if "comparison" not in site:
            assert site["current"]["flags"] == site["baseline"]["flags"] == "U" * 144
            continue
        key = site["key"]
        path = f"comparisons/{key}.json"
        chart = json.loads((new / path).read_bytes())
        evidence = chart.pop("support")
        assert chart == json.loads((old / path).read_bytes())
        for window, version in [("baseline", "2027.b6.2"), ("current", "2027.b6.3")]:
            record = site[window]
            bands = record.pop("bands")
            shifts = record.pop("direction")
            years = record.pop("years")
            for i, flag in enumerate(record["flags"]):
                spread = evidence[version]["range"][i]
                shift = evidence[version]["shift"][i]
                if flag == "E":
                    assert spread is None and shift is None and bands[i] == "E"
                    continue
                count += 1
                group = 0 if i < 60 else 1 if i < 108 else 2 if i < 132 else 3
                index = 2 * (12 * group + i % 12)
                assert 24 <= int(years[index : index + 2]) <= 30
                if shift is None:
                    assert shifts[i] == "?"
                elif shift != 0:
                    assert shifts[i] == ("+" if shift > 0 else "-")
                values = [v[i] for v in chart[version].values() if v[i] is not None]
                if len(values) == 1:
                    assert spread is None and bands[i] == "S"
                else:
                    compared += 1
                    assert len(values) >= 2
                    if not 60 <= i < 84:
                        assert abs(max(values) - min(values) - spread) < 0.00000151
                    scale = scales[i // 12]
                    thresholds = [scale / 2, scale, 2 * scale]
                    # The display payload rounds to six decimals after banding.
                    if all(abs(spread - limit) > 0.00000051 for limit in thresholds):
                        assert bands[i] == "NMWV"[sum(spread > x for x in thresholds)]
        site.pop("comparison")
    for site in prior["stations"]:
        site.pop("comparison", None)
    assert prior == after
    for path in old.glob("*.tar.gz"):
        assert path.read_bytes() == (new / path.name).read_bytes()
    assert len(list(old.glob("*.tar.gz"))) == 4
    print("verified", count, "estimates and", compared, "multi-grid comparisons")


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
