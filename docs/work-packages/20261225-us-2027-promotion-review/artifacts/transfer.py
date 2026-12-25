"""Check a printed 30-year realization against the packaged stationary targets."""

import hashlib
import json
import math
import statistics
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

VERSION = "2027.b6.7"
BINARY = Path("target/release/cligen").resolve()
MONTHS = [
    "jan",
    "feb",
    "mar",
    "apr",
    "may",
    "jun",
    "jul",
    "aug",
    "sep",
    "oct",
    "nov",
    "dec",
]
DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def run(station):
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        raw = station.read_bytes()
        (work / "input.par").write_bytes(raw)
        (work / "run.yaml").write_text("""cligen_runspec: 1
station: {par: input.par}
mode: continuous
simulation: {begin_year: 1, years: 30, interpolation: none}
rng: {burn: 0}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {cli: run.cli, quality: true}
""")
        subprocess.run(
            [BINARY, "run", "run.yaml"],
            cwd=work,
            capture_output=True,
            check=True,
            timeout=120,
        )
        report = json.loads((work / "run.cli.quality.json").read_bytes())
        content = report["identity"]["content"]
        cli = (work / "run.cli").read_bytes()
        assert content["station_source_sha256"] == digest(raw)
        assert content["cli_sha256"] == digest(cli)
        values = [
            float(row[12:18])
            for row in cli.splitlines()
            if row[:3].strip().isdigit()
            and row[6:12].strip().isdigit()
            and len(row) >= 18
        ]
        assert len(values) == 10957 and min(values) >= 0, station.name
        targets = report["par_convergence"]
        wet, rain = 0, 0
        for month, days in zip(MONTHS, DAYS, strict=True):
            count = (30 * days + (7 if month == "feb" else 0)) * targets[
                "wet_day_fraction"
            ][month]["target"]
            wet += count
            rain += count * targets["precip_wet_mean_mm"][month]["target"]
        return (
            station.name,
            rain / 30,
            math.fsum(values) / 30,
            wet / 30,
            sum(v > 0 for v in values) / 30,
            len(report["process"]["cap_give_ups"]),
            digest(cli),
        )


def describe(rows, i):
    delta = [r[i + 1] - r[i] for r in rows]
    absolute = list(map(abs, delta))
    return {
        "target": statistics.mean(r[i] for r in rows),
        "generated": statistics.mean(r[i + 1] for r in rows),
        "signed": statistics.mean(delta),
        "mae": statistics.mean(absolute),
        "p95_absolute": statistics.quantiles(absolute, n=100, method="inclusive")[94],
    }


def verified_files(stage):
    receipt = json.loads(
        (
            Path(__file__).resolve().parents[2]
            / "20261225-us-2027-dew-point/artifacts/releases.json"
        ).read_bytes()
    )[VERSION]
    assert digest(BINARY.read_bytes()) == receipt["binary"]
    directory = stage / VERSION
    manifest = (directory / "manifest.json").read_bytes()
    assert digest(manifest) == receipt["manifest"]
    pins = json.loads(manifest)["stations"]
    files = sorted(directory.glob("*.par"))
    assert len(files) == 2673
    assert {p.name: digest(p.read_bytes()) for p in files} == {
        key: entry["par"] for key, entry in pins.items()
    }
    return files


if __name__ == "__main__":
    files = verified_files(Path(sys.argv[1]))
    with ThreadPoolExecutor(12) as pool:
        rows = list(pool.map(run, files))
    print(
        json.dumps(
            {
                "version": VERSION,
                "stations": len(rows),
                "years": 30,
                "precipitation_mm": describe(rows, 1),
                "wet_days": describe(rows, 3),
                "stations_with_caps": sum(r[5] > 0 for r in rows),
                "cap_events": sum(r[5] for r in rows),
                "ordered_clis": digest("".join(r[6] for r in rows).encode()),
            },
            indent=2,
        )
    )
