import csv
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

years = int(sys.argv[2])
assert years in (100, 1000)
home = pathlib.Path(sys.argv[1])
assert home.resolve().is_relative_to(pathlib.Path.home() / ".local/share/cligen-rs")
binary = pathlib.Path("target/release/cligen").resolve()
assert (
    hashlib.sha256(binary.read_bytes()).hexdigest()
    == "9dbe725b74f69000608e58f602e034673af1acd9c99e95097d27f0d79599b719"
)


def sim(inputpath):
    with tempfile.TemporaryDirectory(dir=home) as td:
        path = pathlib.Path(td)
        raw = inputpath.read_bytes()
        (path / "input.par").write_bytes(raw)
        (path / "run.yaml").write_text(
            """cligen_runspec: 1
station: {par: input.par}
mode: continuous
simulation: {begin_year: 1, years: 1000, interpolation: none}
rng: {burn: 0}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {cli: run.cli, quality: true}
""".replace("years: 1000", f"years: {years}")
        )
        subprocess.run(
            [binary, "run", "run.yaml"],
            cwd=td,
            check=True,
            stdout=subprocess.DEVNULL,
            timeout=600,
        )
        q = json.loads((path / "run.cli.quality.json").read_text())
        content = q["identity"]["content"]
        assert content["station_source_sha256"] == hashlib.sha256(raw).hexdigest()
        assert content["span"] == [1, years]
        mm = []
        with (path / "run.cli").open() as fh:
            for line in fh:
                a = line.split()
                if len(a) == 13 and a[0].isdigit() and a[1] == "7":
                    mm.append(float(a[3]))
        assert len(mm) == 31 * years, len(mm)
        return {
            "station": inputpath.name,
            "kind": inputpath.parent.name,
            "years": years,
            "wet_julys": sum(max(mm[i : i + 31]) > 0 for i in range(0, 31 * years, 31)),
            "wet_days": sum(z > 0 for z in mm),
            "jul_mm": sum(mm) / years,
            "max_jul_day_mm": max(mm),
            **({"caps": len(q["process"]["cap_give_ups"])} if years == 100 else {}),
            "cli_sha256": content["cli_sha256"],
        }


support = json.loads((home / "sparse.json").read_text())
rare = [
    key
    for key, months in support.items()
    if months.get("7", {}).get("constant") or months.get("7", {}).get("gridmet_ww")
]
assert len(rare) == 7
files = [
    home / "stage" / what / (par + ".par")
    for par in ["ca048351", "ca049035"]
    for what in ["2027.b6.3", "2027.b6.4"]
]
files.extend(home / "stage" / "2027.b6.4" / key for key in rare)
with ThreadPoolExecutor(6) as pool:
    rows = list(pool.map(sim, files))

with (home / ("short.csv" if years == 100 else "simulation.csv")).open("w") as stream:
    w = csv.DictWriter(stream, fieldnames=rows[0], lineterminator="\n")
    w.writeheader()
    w.writerows(rows)
