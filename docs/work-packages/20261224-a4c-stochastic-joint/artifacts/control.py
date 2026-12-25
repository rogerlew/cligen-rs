"""Materialize immutable A4a parents. No candidate or observation access."""

from datetime import date
import json
import shutil
import struct
import subprocess
import sys

import pyarrow.parquet as pq

from preflight import A, BASE, CASES, DAY, ROOT, check, pinned, sha

STATION = "new-meadows-id/id106388.par"
PROTECTED = [
    "precip_mm",
    "duration_h",
    "time_to_peak_fraction",
    "peak_intensity_ratio",
    "wind_velocity_m_s",
    "wind_direction_deg",
]


def packed(row):
    return struct.pack(
        "<4i6d",
        *(
            row[c]
            for c in ["sim_day_index", "year", "month", "day_of_month", *PROTECTED]
        ),
    )


def expected(i):
    parent = json.loads(pinned(A / "baseline.json"))[STATION]
    records = [
        x
        for x in map(json.loads, pinned(A / "candidate.jsonl").splitlines())
        if x["station"] == "id106388.par"
    ]
    return parent["runs"][i], records[i]


def read(folder, i):
    control, record = expected(i)
    path = folder / "weather.cli.parquet"
    check(sha(path.read_bytes()) == record["parquet_sha256"], "A4a parquet drift")
    rows = pq.read_table(path).to_pylist()
    quality = json.loads((folder / "weather.cli.quality.json").read_bytes())
    process = sha(json.dumps(quality["process"], sort_keys=True).encode())
    check(process == control["process_sha256"], "parent process")
    text = (folder / "weather.cli").read_bytes()
    check(
        sha(text) == record["text_sha256"]
        and sha(text.split(b"\n", 15)[15]) == control["daily_sha256"],
        "A4a text",
    )
    family, year, years, burn, n = record["case"]
    check(len(rows) == n and record["case"] == control["case"], "parent case")
    for j, r in enumerate(rows):
        check(
            date(r["year"], r["month"], r["day_of_month"])
            == date(year, 1, 1) + j * DAY,
            "parent calendar",
        )
    return rows, dict(
        parent=record["run_id"],
        parent_sha256=record["parquet_sha256"],
        process_sha256=process,
        protected_sha256=sha(b"".join(map(packed, rows))),
        case=record["case"],
        warnings=record["warnings"],
    )


def generate(binary, folder, i):
    _, record = expected(i)
    family, year, years, burn, _ = record["case"]
    text = pinned(A / (family + ".yaml")).decode()
    text = text.replace(
        "1, years: " + ("31" if family == "continuous" else "4"),
        f"{year}, years: {years}",
    )
    if burn is not None:
        text = text.replace("burn: 17", f"burn: {burn}")
    folder.mkdir(parents=True)
    shutil.copyfile(ROOT / "fixtures" / STATION, folder / "station.par")
    (folder / "inp.yaml").write_text(text)
    p = subprocess.run(
        [binary, "run", "inp.yaml"], cwd=folder, capture_output=True, check=True
    )
    check(
        (p.stdout + p.stderr).decode().splitlines() == record["warnings"],
        "warning drift",
    )
    return read(folder, i)[1]


if __name__ == "__main__":
    out = BASE / sys.argv[1]
    binary = BASE / "cligen"
    controls = {case: generate(binary, out / case, i) for i, case in enumerate(CASES)}
    (out / "controls.json").write_text(
        json.dumps(
            dict(binary_sha256=sha(binary.read_bytes()), cases=controls), indent=2
        )
        + "\n"
    )
