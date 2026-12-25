"""Apply the fixed B3.1 discrepancy scale without any observation reads."""

import json
import sys
from pathlib import Path

import pandas as pd
from calendar_window import ROOT

sys.path.insert(0, str(ROOT / "tools/pages"))
import agreement as ag


def run(folder):
    ag.inputs()
    limits = ag.boundaries()
    reference = pd.read_csv(
        ag.WORK / "20261224-us-2027-b38-promotion/artifacts/revision.csv",
        index_col="par",
    )
    frame = pd.read_parquet(folder / "parameters.parquet")
    estimated = ~frame.final_flag.isin(["E", "U"])
    missing = estimated & frame.score.isna()
    assert frame.loc[estimated, "years"].min() >= 24
    current = "direct" in frame
    if current:
        assert missing.equals(estimated & (frame.direct < 2))
    elif missing.any():
        support = json.loads((folder / "support.json").read_bytes())
        for row in frame[missing].itertuples():
            assert support[row.par][str(row.month)]["direct"][row.record - 4] < 2
    assert not frame.final_flag.eq("A").any()
    cells = [
        "-"
        if flag not in "EU" and pd.isna(score)
        else ag.cell(flag, None if pd.isna(score) else score, limits[k, m][1:])
        for k, m, flag, score in frame[
            ["field", "month", "final_flag", "score"]
        ].itertuples(index=False, name=None)
    ]
    if current:
        for i in frame.index[frame.direct.eq(1)]:
            cells[i] = "S"
    records = []
    for par, part in frame.assign(cell=cells).groupby("par"):
        flags = "".join(part.final_flag)
        grade = (
            ag.comparable(flags, "".join(part.cell))
            if current
            else ag.summarize(flags, "U" in flags)
        )
        move = ag.movement(reference.loc[par, "grade"], grade[0])
        records.append([par, *grade, "".join(part.cell), flags, move])
    result = pd.DataFrame(
        records,
        columns=["par", "grade", "d", "n", "e", "u", "cells", "flags", "change"],
    )
    if current:
        result["direct"] = [
            "".join(map(str, x)) for x in frame.direct.to_numpy().reshape(-1, 144)
        ]
    result.to_csv(folder / "revision.csv", index=False)
    report = {
        "graded": int(result.n.sum()),
        "historical": int(result.e.sum()),
        "unresolved": int(result.u.sum()),
        "grades": result.grade.value_counts().to_dict(),
        "changes_vs_b38": result.change.value_counts().to_dict(),
        "instances": frame[estimated].years.value_counts().sort_index().to_dict(),
    }
    if current:
        report.update(
            estimated=int(estimated.sum()),
            single=int(frame.direct.eq(1).sum()),
            no_direct=int((estimated & frame.direct.eq(0)).sum()),
        )
    if missing.any():
        report["without_comparison"] = int(missing.sum())
    (folder / "coverage.json").write_text(json.dumps(report, indent=2) + "\n")
    print(report)


if __name__ == "__main__":
    run(Path(sys.argv[1]))
