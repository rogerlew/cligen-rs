"""Compare corrected and original displays against the same grid-only replay."""

import sys
from collections import Counter
from pathlib import Path

import pandas as pd


def check(folder):
    original, corrected = folder / "original", folder / "science"
    before, after = [
        pd.read_parquet(d / "parameters.parquet") for d in (original, corrected)
    ]
    keep = before.columns.difference(["final_flag", "score"])
    pd.testing.assert_frame_equal(before[keep], after[keep], check_exact=True)
    assert before.score.isna().equals(after.score.isna())
    assert not (after.score > before.score).any()
    print("Parameters", len(after), "estimated", after.score.count())
    for values in (before, after):
        row = values[
            (values.par == "az027716.par")
            & (values.field == "tmax")
            & (values.month == 10)
        ]
        print("Seligman", row.score.item(), row.final_value.item())
    old, new = [
        pd.read_csv(d / "revision.csv", index_col="par") for d in (original, corrected)
    ]
    assert old[["n", "e", "u"]].equals(new[["n", "e", "u"]])
    assert (new.d <= old.d).all()
    for k in ("grade", "cells"):
        x, y = "".join(old[k]), "".join(new[k])
        assert all(
            a == b or (a in "ABCDF" and b in "ABCDF" and b < a)
            for a, b in zip(x, y, strict=True)
        )
        print(
            k,
            sorted(Counter(x).items()),
            sorted(Counter(y).items()),
            "improved",
            sum(a != b for a, b in zip(x, y, strict=True)),
        )
    assert (
        old.at["az027716.par", "cells"][69] == "F"
        and new.at["az027716.par", "cells"][69] == "B"
    )
    assert new.at["nv267192.par", "cells"][6] == "E"


if __name__ == "__main__":
    check(Path(sys.argv[1]))
