"""Bind frozen A4c to site-specific inputs, never change its selection code."""

from concurrent.futures import ProcessPoolExecutor
from datetime import date
from itertools import product
import json
import shutil
import subprocess
import sys
from unittest.mock import patch

import pyarrow.parquet as pq

from inputs import SITES, TMP, HERE, C, check, sha, companion, solar, DAY
import joint
import control

BINARY = (TMP.parent / "a4c/cligen").resolve()
MATRIX = list(product(range(3), (30, 100), ("continuous", "k10"), (1234, 48000, 95000)))


def parent(folder, scenario):
    i, n, family, burn = scenario
    src = folder / "weather.cli.parquet"
    data = pq.ParquetFile(src)
    p = json.loads(data.metadata.metadata[b"cligen.provenance"])
    gen = p["generation"]
    template = {
        "continuous": "stochastic_parquet_v1",
        "k10": "stochastic_parquet_wepppy_k10_v1",
    }[family]
    check(
        gen["profile"] == template and gen["burn_per_stream"] == burn, "RNG scheme/burn"
    )
    rows = data.read().to_pylist()
    start = date(1, 1, 1)
    check(
        len(rows) == (date(n + 1, 1, 1) - start).days
        and sha((folder / "station.par").read_bytes()) == SITES[i]["sha256"],
        "span or station",
    )
    for j, r in enumerate(rows):
        check(
            r["sim_day_index"] == j + 1
            and date(r["year"], r["month"], r["day_of_month"]) == start + j * DAY,
            "calendar",
        )
    quality = json.loads((folder / "weather.cli.quality.json").read_bytes())
    return rows, dict(
        parent=p["effective_runspec_sha256"],
        parent_sha256=sha(src.read_bytes()),
        process_sha256=sha(json.dumps(quality["process"], sort_keys=True).encode()),
        protected_sha256=sha(b"".join(map(control.packed, rows))),
    )


def generate(folder, case):
    i, n, family, burn = case
    folder.mkdir(parents=True)
    shutil.copyfile(SITES[i]["station"], folder / "station.par")
    text = control.pinned(control.A / (family + ".yaml")).decode()
    if family == "continuous":
        text = text.replace(
            "simulation:", f"rng: {{burn: {burn}}}\nsimulation:"
        ).replace("years: 31", f"years: {n}")
    else:
        text = text.replace("burn: 17", f"burn: {burn}").replace(
            "years: 4", f"years: {n}"
        )
    (folder / "inp.yaml").write_text(text)
    run = subprocess.run([BINARY, "run", "inp.yaml"], cwd=folder, capture_output=True)
    log = run.stdout + run.stderr
    (folder / "messages").write_bytes(log)
    if run.returncode:
        check(
            log.decode().splitlines()[-1].endswith("invalid weather domain")
            and not (folder / "weather.cli.parquet").exists(),
            log[-500:].decode(),
        )
        return None
    return log.decode().splitlines()


def bank(i):
    with (
        patch.object(joint, "companion", lambda: companion(i)),
        patch.object(joint, "solar", lambda: solar(i)),
    ):
        return joint.Bank()


def run(args):
    root, j = args
    scenario = MATRIX[j]
    idx = 100 + j
    folder = root / str(idx)
    if (folder / "receipt.json").exists():
        return json.loads((folder / "receipt.json").read_bytes())
    warnings = generate(folder, scenario)
    if warnings is None:
        messages = (folder / "messages").read_text().splitlines()
        return dict(
            index=idx,
            scenario=list(scenario),
            warnings=messages[:-1],
            parent_failure=messages[-1],
        )
    inputs = bank(scenario[0])
    with patch.object(joint, "read", lambda f, k: parent(f, scenario)):
        seal = joint.run(inputs, folder, idx)
    record = dict(index=idx, scenario=list(scenario), warnings=warnings, seal=seal)
    (folder / "receipt.json").write_text(
        json.dumps(record, sort_keys=True, indent=2) + "\n"
    )
    print(root.name, idx, seal["days"], seal["depth_counts"], flush=True)
    return record


def test():
    check(
        (TMP / "inputs.json").read_bytes() == (HERE / "inputs.json").read_bytes(),
        "reviewed inputs required",
    )
    check(
        sha((C / "joint.py").read_bytes())
        == "f4f1ff9550056dc7babe63dfb9d0327f346b66066d91435f15242aec5fc437ed",
        "sampler drift",
    )
    check(
        sha(BINARY.read_bytes())
        == json.loads((C / "controls.json").read_bytes())["binary_sha256"],
        "A4a executable",
    )
    joint.fixtures()
    folder = TMP / "control"
    if not folder.exists():
        control.generate(BINARY, folder, 0)
        joint.run(bank(0), folder, 0)
    check(
        sha((folder / "joint.study.parquet").read_bytes())
        == json.loads((C / "seal.json").read_bytes())["original31"]["parquet_sha256"],
        "A4c anchor",
    )


if __name__ == "__main__":
    test()
    folders = [TMP / k for k in sys.argv[1:]]
    with ProcessPoolExecutor(max_workers=10) as pool:
        for folder in folders:
            results = list(pool.map(run, [(folder, j) for j in range(len(MATRIX))]))
            check(
                len({x["seal"]["run_id"] for x in results if "seal" in x})
                == sum("seal" in x for x in results),
                "identity collision",
            )
            (folder / "manifest.json").write_text(
                json.dumps(results, sort_keys=True, indent=2) + "\n"
            )
