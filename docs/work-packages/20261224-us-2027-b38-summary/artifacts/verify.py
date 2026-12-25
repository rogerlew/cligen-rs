"""Compare every staged display value against the B3 climate reader."""

import json
import sys
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(root / "docs/work-packages/20261224-us-2027-b3a-b3b/artifacts"))
from climate import legacy

site, release = map(Path, sys.argv[1:])
catalog = json.loads((site / "catalog.json").read_bytes())
counts = Counter()
for station in catalog["stations"]:
    path = release / station["key"]
    if station["normals"] is None:
        assert not path.exists() and "estimates" not in station
        counts["unresolved stations"] += 1
        continue
    counts["resolved stations"] += 1
    printed = legacy(path.read_bytes())
    for i, (name, *_) in enumerate(catalog["fields"]):
        for month, x in enumerate(printed[name]):
            slot = 12 * i + month
            value = station["estimates"][slot]
            if station["current"]["flags"][slot] == "E":
                assert value is None
                counts["masked months"] += 1
            else:
                assert abs(value - x) < 0.000000501
                counts["estimated months"] += 1
print(json.dumps(counts, sort_keys=True))
