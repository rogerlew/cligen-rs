"""Rebind the original A4d scorer. Its a4c key always means the tested arm."""

import sys
from concurrent.futures import ProcessPoolExecutor
from unittest.mock import patch

from common import KERNEL, L, X, digest, read, save, station
from sample import bank

# isort: split
import decide
import evaluate as ev
import score

score.TMP = L / "a4d"
ev.KERNEL = KERNEL


def evaluate(job):
    root, arm, record = job
    i = record["scenario"][0]
    with (
        patch.object(score, "companion", lambda j: bank(root, j, arm)[:2]),
        patch.object(ev, "station", lambda: station(i)),
    ):
        return score.score((root / arm, record))


def main(arm):
    jobs = []
    for name in ("first", "second"):
        root = X / name
        records = read(root / arm / "manifest.json")[:36]
        assert [r["index"] for r in records] == list(range(100, 136))
        jobs.extend((root, arm, r) for r in records)
    with ProcessPoolExecutor(12) as pool:
        results = list(pool.map(evaluate, jobs))
    assert results[:36] == results[36:]
    for j, name in enumerate(("first", "second")):
        folder = X / name / arm
        runs = results[36 * j : 36 * (j + 1)]
        save(folder / "scores.json", runs)
        groups = [decide.decide(runs[i : i + 3]) for i in range(0, 36, 3)]
        save(folder / "groups.json", groups)
    print(
        arm,
        digest(folder / "scores.json"),
        sum(g["station_pass"] for g in groups),
        sum(g["power_pass"] for g in groups),
        sum(g["nonpositive"] for g in groups),
        flush=True,
    )


if __name__ == "__main__":
    for arm in sys.argv[1:]:
        main(arm)
