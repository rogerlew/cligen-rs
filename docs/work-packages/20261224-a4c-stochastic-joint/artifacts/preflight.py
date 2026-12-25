"""Only the sealed New Meadows development records are eligible."""

from datetime import date, timedelta
from hashlib import sha256
import json
from pathlib import Path
import subprocess

import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
PACKAGES = HERE.parents[1]
A = PACKAGES / "20261224-a4a-stochastic-parquet/artifacts"
B = PACKAGES / "20261224-a4b-stochastic-calibration/artifacts"
BASE = ROOT / "target/a4c"
ARCH = Path.home() / ".local/share/cligen-rs/A4b-X1"
KEY = "new-meadows-id-prism"
PAIR = ARCH / "runs/dev/first" / KEY
KERNEL = ROOT / "target/study/kernel"
REV = "6357c9ff37c3e80d16a025af7ec4f8368ffd4892"
DAY = timedelta(days=1)
CASES = ["original31", "k10burn17", "k10century", "original400"]
EXPECTED = {
    "fit": (10957, 10953, 10948, 356, 27),
    "temporal_validation": (3653, 3653, 3652, 120, 10),
}


def check(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return sha256(data).hexdigest()


def pinned(path):
    return subprocess.check_output(
        ["git", "show", f"{REV}:{path.relative_to(ROOT)}"], cwd=ROOT
    )


def receipt(name):
    return json.loads(pinned(B / name))[KEY]


def solar():
    raw = subprocess.check_output([KERNEL, "44.97"])
    check(
        sha(raw)
        == json.loads(pinned(B / "vectors.json"))["solar"]["new-meadows-id"]["sha256"],
        "solar",
    )
    return [None] + [float(line.split()[2]) for line in raw.splitlines()]


def companion():
    seal = receipt("dev-seal.json")
    side = (PAIR / "station.weather.json").read_bytes()
    file = PAIR / "station.weather.parquet"
    check(
        sha(side) == seal["metadata_sha256"]
        and sha(file.read_bytes()) == seal["parquet_sha256"],
        "pair",
    )
    meta = json.loads(side)
    check(
        meta["logical_sha256"] == seal["logical_sha256"]
        and meta["receipt_sha256"] == seal["receipt_sha256"],
        "fit binding",
    )
    check(
        sha((ROOT / meta["site"]["station"]).read_bytes()) == meta["site"]["sha256"],
        "donor",
    )
    return meta, pq.read_table(file).to_pylist()


def axis(role):
    r = receipt("dev-" + role + ".json")
    raw = (ARCH / "normalized" / role / (KEY + ".jsonl")).read_bytes()
    check(sha(raw) == r["normalized_sha256"], "partition digest")
    start, end = [
        date.fromisoformat(r["window"][k]) for k in ["start", "end_exclusive"]
    ]
    eligible = {}
    missing = set()
    for i, line in enumerate(raw.splitlines()):
        label, source, fields, x = json.loads(line)
        dt = start + i * DAY
        check(
            dt.isoformat() == label and fields == [True] * 7 and type(source) is bool,
            "calendar/fields",
        )
        check(source == (label not in r["rejected"]) == (x is not None), "mask")
        if source:
            eligible[dt] = x
        else:
            missing.add(dt)
    check(
        dt + DAY == end and date(2000 if role == "fit" else 2012, 2, 29) in eligible,
        "leap and edges",
    )
    pairs = sum(d - DAY in eligible for d in eligible)
    years = end.year - start.year
    counts = (
        i + 1,
        len(eligible),
        pairs,
        12 * years - len({(d.year, d.month) for d in missing}),
        years - len({d.year for d in missing}),
    )
    check(counts == EXPECTED[role], "counts")
    return eligible, dict(
        normalized_sha256=sha(raw),
        counts=counts,
        first=str(start),
        last=str(dt),
        excluded=sorted(map(str, missing)),
    )


def inputs():
    fit, f = axis("fit")
    val, v = axis("temporal_validation")
    check(max(fit) + DAY == min(val) and not fit.keys() & val.keys(), "split")
    meta, rows = companion()
    check([r["date"] for r in rows] == list(fit), "donor mask")
    for i, r in enumerate(rows):
        check(r["lag_index"] == (i - 1 if r["date"] - DAY in fit else None), "lag")
    solar()
    return dict(
        fit=f,
        validation=v,
        donor=meta["site"]["sha256"],
        logical=meta["logical_sha256"],
        process_controls=sha(pinned(A / "baseline.json")),
        solar=meta["solar_sha256"],
    )


if __name__ == "__main__":
    print(json.dumps(inputs(), indent=2))
