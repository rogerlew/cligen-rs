"""Fixed-cutoff comparison of B3.1 and later snapshots including changes in support."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/pages"))
import agreement as ag

A = ag.WORK / "20261224-us-2027-b5a-b6/artifacts"


def compare(folder, out, receipt=A):
    hashes = ag.inputs()["files"]
    old = pd.read_parquet(
        ag.verified(
            Path.home() / ".local/share/cligen-rs/B3-1/catalog/details.parquet",
            hashes["details.parquet"],
        )
    )
    rain = pd.read_parquet(
        ag.verified(
            folder / "rain.parquet",
            json.loads((receipt / "science.json").read_bytes())["rain.parquet"],
        )
    )
    keys = ["par", "record", "month"]
    old = (
        old[(old.record > 0) & old.threshold.ne("mm1")]
        .sort_values(keys)
        .reset_index(drop=True)
    )
    new = (
        pd.concat(
            [
                old[old.record > 8][rain.columns],
                rain[(rain.record > 0) & rain.threshold.eq("positive")],
            ]
        )
        .sort_values(keys)
        .reset_index(drop=True)
    )
    assert len(old) == 398160 and old[keys].equals(new[keys])
    limits = ag.boundaries()
    table = pd.read_csv(ag.B4 / "summary.csv", index_col="par")

    def grade(frame):
        cells = [
            ag.cell(flag, None if pd.isna(score) else score, limits[field, m][1:])
            for field, m, flag, score in frame[
                ["field", "month", "final_flag", "final_score"]
            ].itertuples(index=False, name=None)
        ]
        result = []
        for (par, part), block in zip(
            frame.groupby("par"), np.reshape(cells, (-1, 144)), strict=True
        ):
            flags = "".join(part.final_flag)
            result.append(
                [par, *ag.summarize(flags, "U" in flags), "".join(block), flags]
            )
        return pd.DataFrame(
            result, columns=["par", "grade", "d", "n", "e", "u", "cells", "flags"]
        ).set_index("par"), cells

    before, c1 = grade(old)
    after, c2 = grade(new)
    for key in ["grade", "d", "n", "e", "u", "cells"]:
        assert table["final_" + key].equals(before[key])
    after["change"] = [
        ag.movement(x, y) for x, y in zip(before.grade, after.grade, strict=True)
    ]
    after.to_csv(out / "revision.csv")
    eligible = old.final.notna() & new.final.notna()
    stats = pd.DataFrame(
        {
            "field": old.field,
            "month": old.month,
            "change": [ag.movement(x, y) for x, y in zip(c1, c2, strict=True)],
            "gained": new.final.notna() & ~eligible,
            "lost": old.final.notna() & ~eligible,
            "changed_support": eligible & (old.grids != new.grids),
            "changed_days": eligible & (old.days != new.days),
            "common": eligible,
            "old": old.final_score.where(eligible),
            "new": new.final_score.where(eligible),
            "abs_delta": (new.final - old.final).abs().where(eligible),
        }
    )

    def counts(x):
        return {k: int(v) for k, v in x.value_counts().items()}

    def totals(g):
        return {
            **counts(g.change),
            **{
                k: int(g[k].sum())
                for k in ["gained", "lost", "changed_support", "changed_days", "common"]
            },
            **{
                k: float(g[k].mean()) if g.common.sum() >= 10 else None
                for k in ["old", "new", "abs_delta"]
            },
        }

    report = {
        "before": counts(before.grade),
        "after": counts(after.grade),
        "stations": counts(after.change),
        "denominator_changed": int((before.n != after.n).sum()),
        "estimates": int(after.n.sum()),
        "retained": int(after.e.sum()),
        "cells": totals(stats),
        "fields": {k: totals(g) for k, g in stats.groupby("field")},
        "months": {
            f"{k}-{m:02}": totals(g) for (k, m), g in stats.groupby(["field", "month"])
        },
    }
    (out / "comparison.json").write_text(
        json.dumps(report, indent=2, allow_nan=False) + "\n"
    )
    print({k: v for k, v in report.items() if k not in ("fields", "months")})


if __name__ == "__main__":
    compare(Path(sys.argv[1]), Path(sys.argv[2]))
