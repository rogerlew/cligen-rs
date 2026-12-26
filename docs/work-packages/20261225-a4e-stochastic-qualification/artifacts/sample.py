"""A4c verbatim, varying only sealed bindings. Independent choice audit on repeat."""

import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from unittest.mock import patch

import pyarrow.parquet as pq
from common import HERE, KERNEL, D, X, digest, read, save, sha

sys.path.insert(0, str(D))
import inputs

# isort: split
import audit
import control
import joint

inputs.KERNEL = KERNEL


def bank(root, i, arm):
    if arm == "station":
        return *inputs.companion(i), inputs.solar(i)
    out = root / "fit" / str(i)
    pins = read(HERE / "seal.json")[i]
    meta = out / "station.weather.json"
    path = out / "station.weather.parquet"
    solar = out / "solar.json"
    assert all(
        digest(p) == pins[k]
        for p, k in [(meta, "metadata"), (path, "parquet"), (solar, "solar")]
    )
    return read(meta), pq.read_table(path).to_pylist(), read(solar)


def load_parent(folder, r):
    path = folder / "weather.cli.parquet"
    assert (
        digest(path) == r["parquet"]
        and digest(folder / "weather.cli.quality.json") == r["quality"]
    )
    data = pq.ParquetFile(path)
    p = json.loads(data.metadata.metadata[b"cligen.provenance"])
    assert p["station"]["input_sha256"] == r["station"]
    rows = data.read().to_pylist()
    process = read(folder / "weather.cli.quality.json")["process"]
    return rows, {
        "parent": p["effective_runspec_sha256"],
        "parent_sha256": r["parquet"],
        "process_sha256": sha(json.dumps(process, sort_keys=True).encode()),
        "protected_sha256": sha(b"".join(map(control.packed, rows))),
    }


def sample(job):
    root, arm, r = job
    idx = r["index"]
    i = r["scenario"][0]
    record = {"index": idx, "scenario": r["scenario"]}
    if "parent_failure" in r:
        return dict(**record, parent_failure=r["parent_failure"])
    src = root / "parents" / str(idx)
    folder = root / arm / str(idx)
    folder.mkdir(parents=True)
    for suffix in (".parquet", ".quality.json"):
        os.link(
            src / (("tahoe" if i == 3 else "weather") + ".cli" + suffix),
            folder / ("weather.cli" + suffix),
        )
    meta, donors, maxima = bank(root, i, arm)

    def parent(f, k):
        return load_parent(f, r)

    with (
        patch.object(joint, "read", parent),
        patch.object(joint, "companion", lambda: (meta, donors)),
        patch.object(joint, "solar", lambda: maxima),
    ):
        seal = joint.run(joint.Bank(), folder, idx)
    if root.name == "second":
        with (
            patch.object(audit, "read", parent),
            patch.object(audit, "solar", lambda: maxima),
        ):
            report = audit.audit(folder, idx, seal, meta, donors)
        assert report["days"] == seal["days"]
        save(folder / "audit.json", report)
    print(root.name, arm, idx, seal["days"], flush=True)
    return dict(**record, seal=seal)


if __name__ == "__main__":
    assert (
        digest(inputs.C / "joint.py")
        == "f4f1ff9550056dc7babe63dfb9d0327f346b66066d91435f15242aec5fc437ed"
    )
    joint.fixtures()
    for arm in ("station", "refit"):
        jobs = []
        for name in ("first", "second"):
            root = X / name
            records = read(root / "parents/manifest.json")[
                : 36 if arm == "station" else 38
            ]
            jobs.extend((root, arm, r) for r in records)
        with ProcessPoolExecutor(16) as pool:
            result = list(pool.map(sample, jobs))
        assert result[: len(records)] == result[len(records) :]
        for name in ("first", "second"):
            save(X / name / arm / "manifest.json", result[: len(records)])
