"""Apply A4b's actual build, rank, denominator and readback code to X1."""

import sys
from datetime import date

import pyarrow as pa
import pyarrow.parquet as pq
from common import HERE, KEYS, B, L, X, digest, read, save

sys.path[:0] = [str(B), str(L / "study")]
import contract
import fit


def prepare(root, i, site):
    src = X / "inputs" / str(i)
    assert digest(src) == site["normalized"]
    days = {date.fromisoformat(d): v for d, v in read(src) if v is not None}
    contract.BASE = L / "study"
    maxima, vector = contract.solar({"lat": site["location"]["latitude"]})
    cells, rows = fit.build(days, maxima)
    assert min(min(c["days"], c["lags"]) for c in cells) >= 2
    assert len(rows) == site["joint"] and sum(c["lags"] for c in cells) == site["pairs"]
    meta = {
        "experiment": "A4e-X1",
        "schema_version": 1,
        "product": "prism",
        "station": KEYS[i],
        "site": site,
        "admission": digest(HERE / "admission.json"),
        "window": ["1996-01-01", "2026-01-01"],
        "components": contract.COMPONENTS,
        "units": ["degC", "degC", "1", "degC", "Pa", "Pa"],
        "method": "linear_vpd_v1",
        "support": cells,
        "solar_sha256": vector["sha256"],
        "logical_sha256": fit.row_hash(rows),
    }
    out = root / str(i)
    out.mkdir(parents=True)
    path = out / "station.weather.parquet"
    side = out / "station.weather.json"
    pq.write_table(
        pa.Table.from_arrays(
            [list(days), *list(zip(*rows))[1:]], schema=contract.SCHEMA
        ),
        path,
        compression="zstd",
    )
    save(side, meta)
    save(out / "solar.json", maxima)
    audit = fit.verify(path, days, read(side), maxima)
    return {
        "logical": meta["logical_sha256"],
        "parquet": digest(path),
        "metadata": digest(side),
        "solar": digest(out / "solar.json"),
        "min_lags": min(c["lags"] for c in cells),
        "min_days": min(c["days"] for c in cells),
        "max_error": max(max(c["max_abs_error"]) for c in audit),
    }


if __name__ == "__main__":
    assert digest(X / "admission.json") == digest(HERE / "admission.json")
    fit.test()
    out = X / sys.argv[1] / "fit"
    save(
        out / "seal.json",
        [
            prepare(out, i, s)
            for i, s in enumerate(read(HERE / "admission.json")["sites"])
        ],
    )
