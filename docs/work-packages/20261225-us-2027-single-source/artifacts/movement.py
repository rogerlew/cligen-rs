"""Compare successive snapshots on common keys, separately by measure."""

import json
import sys
from collections import Counter
from pathlib import Path

import model as m
import pandas as pd


def changes(before, after):
    counts = Counter()
    for x, y in zip(before, after, strict=True):
        if x in "ABCDF" and y in "ABCDF":
            key = "same" if x == y else ("promoted" if y < x else "demoted")
        else:
            key = x + " to " + y
        counts[key] += 1
    return counts


def compare(old, new):
    def read(root):
        return pd.read_csv(root / "revision.csv", index_col="par"), pd.read_parquet(
            root / "parameters.parquet"
        )

    a, x = read(old)
    b, y = read(new)
    assert a.index.equals(b.index)
    assert x[["par", "month", "field"]].equals(y[["par", "month", "field"]])
    result = {
        "station": changes(a.grade, b.grade),
        "denominator_changes": int(a.n.ne(b.n).sum()),
    }
    for frame, r in [(x, a), (y, b)]:
        assert list(frame.par.unique()) == list(r.index)
        frame["grade"] = list("".join(r.cells))
    for k in m.RECORD:
        pool = x.field == k
        ok = pool & x.score.notna() & y.score.notna()
        result[k] = {
            "grades": changes(x.grade[pool], y.grade[pool]),
            "paired_scores": int(ok.sum()),
            "mean_discrepancy_in_measure_units": [
                round(float(t.score[ok].mean() * m.SCALE[k]), 6) if ok.any() else None
                for t in (x, y)
            ],
        }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    compare(*map(Path, sys.argv[1:]))
