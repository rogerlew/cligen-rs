"""Build private research transports and verify with the unchanged CLI reader."""

import json
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

import boundary as b
import numpy as np
import orjson
from adapter import render

PARAMS = {
    "precipitation": [
        "mean_daily",
        "standard_deviation_daily",
        "skew",
        "probability_wet_given_wet",
        "probability_wet_given_dry",
    ],
    "temperature": [
        "maximum_mean",
        "minimum_mean",
        "maximum_standard_deviation",
        "minimum_standard_deviation",
    ],
    "solar_radiation": ["mean_daily", "standard_deviation_daily"],
}


def binary():
    build = json.loads(
        b.checked(
            b.D / "build.json",
            "c1d929429ebc514c25ce5b153978317008c87552d854cf0fff9fab9e490e994f",
        )
    )
    b.checked(b.ROOT / "Cargo.lock", build["lock"])
    b.checked(b.BIN, build["binary"])
    return build["binary"]


def verify(data, tmp):
    from climate import RECORD

    (tmp / "input.par").write_bytes(data)
    subprocess.run(
        [b.BIN, "stations", "convert", "input.par", "read.station.json", "--overwrite"],
        cwd=tmp,
        check=True,
        capture_output=True,
    )
    params = orjson.loads((tmp / "read.station.json").read_bytes())["parameters"]
    arrays = [params[group][k] for group, names in PARAMS.items() for k in names]
    arrays.append(params["temperature"]["dew_point_mean"])
    lines = data.splitlines()
    expected = [
        [float(lines[r - 1][i : i + 6].replace(b" ", b"")) for i in range(8, 80, 6)]
        for r in RECORD.values()
    ]
    assert np.array_equal(np.array(arrays, np.float32), np.array(expected, np.float32))
    skew = np.array(arrays[2], np.float32)
    return int((np.abs(skew) > 4.5).sum()), int((skew == 0).sum())


def build(out, log):
    tables, grades, keys, _ = b.preflight()
    from climate import legacy

    exe = binary()
    excluded = b.rows((b.B / "stations.csv").read_bytes())
    active = set(keys)
    reasons = Counter(excluded[k]["reason"] for k in grades if k not in active)
    inputs = {}
    with b.database(log) as db, tempfile.TemporaryDirectory(dir=out) as td:
        cursor = db.execute(
            "select par,parameter_sha256,payload from station_documents order by par"
        )
        for p, h, blob in iter(cursor.fetchone, None):
            if grades[p]["final_grade"] == "U":
                continue
            assert b.sha(blob) == h
            doc = orjson.loads(blob)
            assert (
                doc["par"] == p
                and doc["schema"] == "b4-research-1"
                and doc["identity"]["version"] == "2027.b4.1"
            )
            raw = b.original(log, p, tables["stations.csv"], keys)
            assert b.sha(raw) == doc["header"][0]
            slots = [
                dict(zip(doc["columns"], row, strict=True)) for row in doc["slots"]
            ]
            hist = legacy(raw)
            assert all(
                s["historical"] == hist[s["field"]][s["month"] - 1] for s in slots
            )
            adapted, loss = render(raw, slots)
            assert (raw == adapted) == (grades[p]["final_grade"] == "E")
            item = {"doc": h, "loss": loss, "retained": grades[p]["final_e"]}
            for arm, data in [("2015", raw), ("2027", adapted)]:
                item[arm] = b.sha(data)
                item[arm + "_skew"] = verify(data, Path(td))
                (out / (arm + "-" + p)).write_bytes(data)
            inputs[p] = item
    assert sorted(inputs) == keys
    receipt = {"binary": exe, "inputs": inputs, "excluded": dict(reasons)}
    (out / "index.json").write_bytes(b.encode(receipt))
    print("verified", len(keys), "paired inputs", b.sha(b.encode(receipt)), flush=True)


if __name__ == "__main__":
    out = b.HOME / "inputs"
    out.mkdir()
    with (out / "reads.jsonl").open("xb") as log:
        build(out, log)
