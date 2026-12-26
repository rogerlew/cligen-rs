"""Hold all A4d weather fixed. Change only the station targets."""

import json
import sys

import numpy as np
from common import D, L, X, digest, read, save, station

sys.path.insert(0, str(D))
import decide

for run in ("first", "second"):
    root = L / "a4d" / run
    assert digest(root / "scores.jsonl") == digest(D / "scores.jsonl")
    records = [
        json.loads(line) for line in (root / "scores.jsonl").read_text().splitlines()
    ]
    for r in records:
        if "parent_failure" in r:
            continue
        folder = root / str(r["index"])
        assert digest(folder / "monthly.json") == r["monthly_sha256"]
        for key, months in zip(
            ("a4a", "a4c"), read(folder / "monthly.json"), strict=True
        ):
            means = np.array([m["all"]["mean"][:5] for m in months])
            r[key]["station_mean_mae"] = (
                abs(means - station(r["scenario"][0])).mean(0).tolist()
            )
    save(X / run / "rescore.json", records)
    save(
        X / run / "rescore-groups.json",
        [decide.decide(records[j : j + 3]) for j in range(0, 36, 3)],
    )
