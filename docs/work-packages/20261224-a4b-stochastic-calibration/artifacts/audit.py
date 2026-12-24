"""Post-seal audit, independent of the fitter's counts and reconstruction logic."""

from datetime import date, timedelta
from hashlib import sha256
import json
from math import fsum
from pathlib import Path
from tempfile import TemporaryDirectory
import sys
from unittest.mock import patch

import pyarrow.parquet as pq
from acquire import BASE, HERE
from contract import digest
from fit import fit_partition
from preflight import check, rejects
from review import load


def audit(phase):
    seal = json.loads((HERE / (phase + "-seal.json")).read_bytes())
    report = json.loads((HERE / (phase + "-comparison.json")).read_bytes())
    data = (HERE / (phase + "-monthly.jsonl")).read_bytes()
    check(sha256(data).hexdigest() == report["monthly_sha256"], "monthly digest")
    records = [json.loads(line) for line in data.splitlines()]
    inputs = load(phase, "0")
    held = load(phase, "1")
    for key, (r, days) in inputs.items():
        s = seal[key]
        for run in ("first", "second"):
            root = BASE / "runs" / phase / run / key
            file = root / "station.weather.parquet"
            meta = json.loads((root / "station.weather.json").read_bytes())
            check(
                sha256(file.read_bytes()).hexdigest() == s["parquet_sha256"],
                "physical digest",
            )
            check(
                digest(meta) == s["metadata_sha256"]
                and meta["receipt_sha256"] == digest(r),
                "paired metadata",
            )
        rows = pq.read_table(file).to_pylist()
        check([x["date"] for x in rows] == list(days), "exact mask")
        for i, row in enumerate(rows):
            d = row["date"]
            prev = d - timedelta(days=1)
            check(row["lag_index"] == (i - 1 if prev in days else None), "lag gap")
        for c in s["support"]:
            subset = [
                x for x in rows if (x["date"].month, x["wet"]) == (c["month"], c["wet"])
            ]
            check(
                len(subset) == c["days"]
                and len({x["date"].year for x in subset}) == c["years"],
                "support",
            )
            check(
                sum(x["lag_index"] is not None for x in subset) == c["lags"],
                "lag support",
            )
            for component in meta["components"]:
                vals = [x["residual_" + component] for x in subset]
                if vals:
                    check(abs(fsum(vals) / len(vals)) < 1e-9, "center")
        for receipt, series in [(r, days), held[key]]:
            role = receipt["window"]["role"]
            stats = report["results"][key][role]
            months = [x for x in records if (x["key"], x["role"]) == (key, role)]
            check([x["month"] for x in months] == list(range(1, 13)), "month coverage")
            check(sum(x["lag_n"] for x in months) == receipt["pairs"], "monthly lags")
            check(
                sum(x["wet"]["n"] + x["dry"]["n"] for x in months)
                == stats["n"]
                == len(series),
                "month count",
            )
            check(stats["receipt_sha256"] == digest(receipt), "comparison binding")
            p = stats["endpoints"]
            check(
                p["below"] + p["raw"]["cold_gt"] + p["raw"]["cold_eq"] == len(series),
                "pressure partition",
            )
            check(p["floor"]["cold_eq"] == p["raw"]["cold_eq"] + p["below"], "floor")
            if receipt["product"] == "gridmet":
                check(p["floor"]["rhmax_pct"]["r"] is None, "constant floor")
        rejects("wrong partition", lambda key=key: fit_partition(*held[key], None))
    # Change both the validation labels and values in an isolated synthetic role.
    # Use the actual input loader and companion writer for the before/after check.
    with TemporaryDirectory() as tmp, patch("review.BASE", Path(tmp)):
        folder = Path(tmp) / "normalized"
        folder.mkdir()
        (folder / "fit").symlink_to(
            (BASE / "normalized/fit").resolve(), target_is_directory=True
        )
        later = folder / "temporal_validation"
        later.mkdir()
        for i, d in enumerate((date(2011, 1, 1), date(2020, 12, 31))):
            for key in inputs:
                (later / (key + ".jsonl")).write_text(
                    json.dumps([d.isoformat(), True, [True] * 7, [100 * i] * 7]) + "\n"
                )
            reread = load(phase, "0")
            key = next(iter(inputs))
            check(
                fit_partition(*reread[key], Path(tmp) / str(i)) == seal[key],
                "validation mutation",
            )
    print(phase, "audit passed")


if __name__ == "__main__":
    audit(sys.argv[1])
