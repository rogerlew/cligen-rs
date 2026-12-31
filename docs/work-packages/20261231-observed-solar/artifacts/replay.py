"""Rebuild both profiles at each Blackwood site from R13's exact input files."""

import csv
import hashlib
import os
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import pyarrow.parquet as pq

assert __debug__
base = Path(os.environ["X"]) / "weather"
root = Path(os.environ["Z"])
manifest = Path(os.environ["J"]) / "results/weather.csv"


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def run(task):
    r, mode = task
    key = f"{r['hill']}-{r['source']}-{mode}"
    old = base / key
    p = root / "regenerated" / key
    p.mkdir(parents=True)
    files = ["inp.yaml", "daily.prn.parquet", "station.par"]
    if mode == "hourly":
        files.append("hourly.parquet")
    for name in files:
        shutil.copyfile(old / name, p / name)
    assert digest(old / "site.cli.parquet") == r[mode]
    assert digest(base / f"{r['hill']}-{r['source']}.parquet") == r["input"]
    provenance = (old / "site.cli.provenance.json").read_text()
    for name in files:
        if name != "inp.yaml":
            assert digest(p / name) in provenance
    subprocess.run(
        [root / "cligen", "run", "inp.yaml"],
        cwd=p,
        env={},
        check=True,
        stdout=subprocess.DEVNULL,
    )
    a, b = [pq.read_table(d / "site.cli.parquet") for d in (old, p)]
    assert a.equals(b) and len(b) == int(r["days"])
    assert sum(b["source_observed"].to_pylist()) == int(r["observed"])
    assert b["solar_langley_day"].equals(
        pq.read_table(p / "daily.prn.parquet")["solar_langley_day"]
    )
    text = (p / "site.cli").read_text()
    lines = text.splitlines()[15 : 15 + len(b)]
    assert len(lines) == len(b) and all(
        len(v) == 70 and len(v.split()) == 13 and "*" not in v for v in lines
    )
    four = sum(
        len(line.split()[9]) == 4 and "." not in line.split()[9] for line in lines
    )
    assert four == int(r["overflow_days"])
    same = digest(p / "site.cli.parquet") == r[mode]
    assert same
    solar = b["solar_langley_day"].to_numpy()
    np.testing.assert_array_equal(
        np.rint(solar.astype(np.float32)), [float(line[49:53]) for line in lines]
    )
    if r["source"] == "Daymet":
        # Daymet reports daylight-average W/m² and seconds of daylight.
        with (base / f"{r['hill']}.csv").open() as f:
            for _ in range(6):
                next(f)
            raw = [
                float(row["srad (W/m^2)"]) * float(row["dayl (s)"]) / 41840
                for row in csv.DictReader(f)
            ]
        np.testing.assert_array_equal(solar[b["source_observed"].to_numpy()], raw)
    for suffix in ("provenance", "quality"):
        name = f"site.cli.{suffix}.json"
        assert (old / name).read_text().replace(
            digest(old / "site.cli"), digest(p / "site.cli")
        ) == (p / name).read_text()
    if four:
        previous = (old / "site.cli").read_text().splitlines()[15 : 15 + len(b)]
        assert all(
            x[:49] == y[:49] and x[54:] == y[53:] and float(x[49:54]) == float(y[49:53])
            for x, y in zip(previous, lines, strict=True)
        )
    else:
        assert (p / "site.cli").read_bytes() == (old / "site.cli").read_bytes()
    return [
        key,
        len(b),
        four,
        same,
        digest(p / "site.cli.parquet"),
        digest(p / "site.cli"),
    ]


with manifest.open() as f:
    tasks = [(r, m) for r in csv.DictReader(f) for m in ["daily", "hourly"]]
with ThreadPoolExecutor(6) as pool:
    records = list(pool.map(run, tasks))
with (root / "climate.csv").open("w") as f:
    c = csv.writer(f, lineterminator="\n")
    c.writerow(
        [
            "run",
            "days",
            "four_digits",
            "same_parquet_bytes",
            "parquet_sha256",
            "cli_sha256",
        ]
    )
    c.writerows(records)
print(len(records), "identical columns", sum(r[3] for r in records), "identical files")
