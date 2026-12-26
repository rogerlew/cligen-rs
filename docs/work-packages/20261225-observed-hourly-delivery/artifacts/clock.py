"""Repeat the H1 ordinary and leap years separately at a positive offset."""

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import yaml


def verify(job, cli):
    root = Path(__file__).resolve().parents[4]
    a = root / "docs/work-packages/20261225-observed-hourly-contract/artifacts"
    shutil.copy(root / "fixtures/mt-wilson-ca/ca046006.par", job / "station.par")
    y = yaml.safe_load((a / "inp.yaml").read_text())
    obs = y["observed"]
    h = obs["hourly"]
    h["utc_offset_minutes"] = 345
    h["air_temperature"]["unit"] = "degF"
    obs["location"] = dict(latitude_deg=27.0, longitude_deg=87.0, elevation_m=1234.5)
    y["output"].update(quality=False, overwrite=True)
    y["qc_filter"] = "off"
    del y["simulation"]
    (job / "inp.yaml").write_text(yaml.safe_dump(y, sort_keys=False))
    daily = pq.read_table(a / "inputs/daily.prn.parquet")
    source = pq.read_table(a / "inputs/hourly.parquet")
    v = np.fromfile(a / "inputs/normalized.f64le", "<f8")
    utc = source["start"].cast(pa.int64()).to_numpy() - (480 + 345) * 60 * 10**6
    path = job / "site.cli.parquet"
    for year, lo, hi in [(2019, 0, 365), (2020, 365, 731)]:
        pq.write_table(daily[lo:hi], job / obs["parquet"])
        for unit, tz, extra, expected in [
            ("ns", "UTC", 1, False),
            ("ns", None, 0, False),
            ("ns", "America/Los_Angeles", 0, False),
            ("ns", "UTC", 0, True),
            ("ms", "+00:00", 0, True),
        ]:
            start = pa.array(
                utc * 1000 + extra if unit == "ns" else utc // 1000,
                type=pa.timestamp(unit, tz),
            )
            pq.write_table(
                pa.table({"start": start, "air": v * 1.8 + 32.0})[lo * 24 : hi * 24],
                job / h["parquet"],
                row_group_size=31,
            )
            previous = path.read_bytes() if path.exists() else None
            proc = subprocess.run(
                [cli, "run", "inp.yaml"], cwd=job, capture_output=True
            )
            assert (proc.returncode == 0) == expected, proc.stderr
            if expected:
                p = pq.read_table(path)
                assert len(p) == hi - lo
                assert sum(p["source_observed"].to_pylist()) == 365
                assert not (job / "site.cli.quality.json").exists()
                assert (
                    json.loads(
                        pq.read_metadata(path).metadata[b"cligen.climate_header"]
                    )["elevation_m"]
                    == 1234.5
                )
            else:
                assert b"row 1 " in proc.stderr
                assert (path.read_bytes() if path.exists() else None) == previous
        print(
            year,
            hi - lo,
            "dates, 365 eligible, two valid conversions and three rejections",
        )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(tmp), Path(sys.argv[1]).resolve())
