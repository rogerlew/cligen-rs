"""Check both B3.8 site summaries against the pinned, extracted monthly files."""

import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd
from calendar_window import ROOT

sys.path.insert(0, str(ROOT / "docs/work-packages/20261224-us-2027-b3a-b3b/artifacts"))
from climate import RECORD, legacy


def check(site, packages, science):
    data = json.loads((site / "catalog.json").read_bytes())
    frame = pd.read_parquet(science / "parameters.parquet")
    assert list(frame.par.unique()) == [r["key"] for r in data["stations"]]
    assert all(
        int(bits).bit_count() == n
        for bits, n in zip(frame.bits, frame.years, strict=True)
    )
    days = np.array([31, 28 + 8 / 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])
    assert list(RECORD) == [row[0] for row in data["fields"]]
    printed = {}
    for version, key in [("2027.b6.2", "baseline"), (data["primary"], "current")]:
        resolved = 0
        fields = 0
        for row in data["stations"]:
            record = row[key]
            path = packages / version / row["key"]
            if record["normals"] is None:
                assert (
                    not path.exists()
                    and record["flags"] == "U" * 144
                    and "estimates" not in record
                )
                continue
            resolved += 1
            params = legacy(path.read_bytes())
            for x, y, flag in zip(
                np.concatenate(list(params.values())),
                record["estimates"],
                record["flags"],
                strict=True,
            ):
                if flag == "E":
                    assert y is None
                else:
                    assert abs(x - y) < 0.000000501
                    fields += 1
            # Independent stationary expectation from the dry/wet duration ratio.
            for m, values in enumerate(record["normals"]):
                if record["flags"][m] == "E":
                    assert values[:2] == [None, None]
                else:
                    wet = days[m] / (1 + (1 - params["ww"][m]) / params["wd"][m])
                    assert abs(wet - values[1]) <= 0.000051
                    assert abs(wet * params["p_mean"][m] - values[0]) <= 0.000051
                for j, name in enumerate(("tmax", "tmin")):
                    if values[j + 2] is not None:
                        assert abs(params[name][m] - values[j + 2]) <= 0.000051
        printed[version] = {"resolved": resolved, "estimated": fields}
    assert printed[data["primary"]]["estimated"] == int(
        (~frame.final_flag.isin(["E", "U"])).sum()
    )
    print(json.dumps(printed, indent=2))


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))
