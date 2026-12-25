"""Confirm A4a parent failures in the matching unbounded v1 daily stream."""

import json
import shutil
import subprocess

import pyarrow.parquet as pq
from inputs import TMP, check, sha
from matrix import BINARY

results = []
for record in json.loads((TMP / "first/manifest.json").read_bytes()):
    if "parent_failure" not in record:
        continue
    idx = record["index"]
    folder = TMP / "first" / str(idx)
    out = TMP / "domain" / str(idx)
    out.mkdir(parents=True)
    shutil.copyfile(folder / "station.par", out / "station.par")
    text = (
        (folder / "inp.yaml")
        .read_text()
        .replace("stochastic_parquet_v1", "faithful_5_32_3")
        .replace("stochastic_parquet_wepppy_k10_v1", "wepppy_k10_v1")
    )
    (out / "inp.yaml").write_text(text)
    p = subprocess.run([BINARY, "run", "inp.yaml"], cwd=out, capture_output=True)
    check(p.returncode == 0, (p.stdout + p.stderr)[-350:])
    file = out / "weather.cli.parquet"
    rows = pq.read_table(file).to_pylist()
    violations = []
    for r in rows:
        if (
            r["precip_mm"] < 0
            or r["solar_langley_day"] < 0
            or r["tmin_c"] > r["tmax_c"]
            or r["wind_velocity_m_s"] < 0
            or not 0 <= r["wind_direction_deg"] <= 360
        ):
            violations.append(
                {
                    k: v
                    for k, v in r.items()
                    if k
                    not in [
                        "run_id",
                        "generation_profile",
                        "station_parameter_set_sha256",
                    ]
                }
            )
    check(
        violations
        and f"day {violations[0]['sim_day_index']}:" in record["parent_failure"],
        "domain disagreement",
    )
    results.append(
        dict(index=idx, v1_sha256=sha(file.read_bytes()), violations=violations)
    )
print(json.dumps(results, indent=2))
