"""Paired B5 faithful runs. Persist measurements and replay identities privately."""

import argparse
import json
import subprocess
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from statistics import mean

import boundary as b
import orjson
from prepare import binary

ARMS = ("2015", "2027")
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
PARAMS = dict(
    zip(
        [
            "p_mean",
            "p_sd",
            "p_skew",
            "wet",
            "ww",
            "wd",
            "tmax",
            "sdmax",
            "tmin",
            "sdmin",
            "solar",
            "dew",
            "wind",
        ],
        [
            "precip_wet_mean_mm",
            "precip_wet_sd_mm",
            "precip_wet_skew",
            "wet_day_fraction",
            "p_ww",
            "p_wd",
            "tmax_mean_c",
            "tmax_sd_c",
            "tmin_mean_c",
            "tmin_sd_c",
            "radiation_mean_ly",
            "dewpoint_mean_c",
            "wind_speed_mean_ms",
        ],
        strict=True,
    )
)
EXTREMES = [
    "max_1_day_precip_mm",
    "max_3_day_precip_mm",
    "max_5_day_precip_mm",
    "longest_wet_spell_days",
    "longest_dry_spell_days",
]
FIX = json.loads(
    b.checked(
        b.D / "fixtures.json",
        "377a311f32c43c1d41f53c107be22e9537f41ed66fa8a0656d8ef934a8c78d81",
    )
)
CONTROL = "ak505076.par"


def config(years, burn):
    return f"""cligen_runspec: 1
station: {{par: input.par}}
mode: continuous
simulation: {{begin_year: 1, years: {years}, interpolation: none}}
rng: {{burn: {burn}}}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {{cli: run.cli, quality: true}}
"""


def extract(path, digest, years, burn):
    raw = (path / "run.cli.quality.json").read_bytes()
    q = orjson.loads(raw)
    prov = (path / "run.cli.provenance.json").read_bytes()
    h = b.sha((path / "run.cli").read_bytes())
    content = q["identity"]["content"]
    assert q["metrics_version"] == 3 and q["quality_report_schema_version"] == 2
    assert content["station_source_sha256"] == digest and content["cli_sha256"] == h
    assert (
        content["span"] == [1, years]
        and content["days"] == {30: 10957, 100: 36524}[years]
    )
    assert q["identity"]["provenance"] == orjson.loads(prov)
    gen = q["identity"]["provenance"]["generation"]
    assert gen == {
        "profile": "faithful_5_32_3",
        "qc_policy": "faithful",
        "mode": "continuous",
        "interpolation": "none",
        "rng_scheme": "cligen_randn_5_32_3",
        "burn_per_stream": burn,
    }
    tails = q["tails"]["per_year"]
    assert len(tails) == years and all(r["complete_year"] for r in tails)
    annual = q["interannual"]["annual"]["precip_total_mm"]
    extremes = {"annual_mm": annual["mean"], "annual_sd_mm": annual["sd"]}
    for key in EXTREMES:
        x = [r[key] for r in tails]
        for label, op in [("mean", mean), ("max", max)]:
            extremes[key + "_" + label] = op(x) if None not in x else None
    monthly = {}
    for field, k in PARAMS.items():
        scale = 0.04184 if field == "solar" else 1
        cells = q["par_convergence"][k]
        monthly[field] = [
            [
                cells[m][what] * scale if cells[m][what] is not None else None
                for what in ("target", "generated")
            ]
            for m in MONTHS
        ]
    return {
        "cli": h,
        "report": b.sha(raw),
        "provenance": b.sha(prov),
        "caps": len(q["process"]["cap_give_ups"]),
        "monthly": monthly,
        "extremes": extremes,
    }


def run(out, data, digest, years, burn):
    with tempfile.TemporaryDirectory(dir=out) as td:
        path = Path(td)
        (path / "input.par").write_bytes(data)
        (path / "run.yaml").write_text(config(years, burn))
        try:
            r = subprocess.run(
                [b.BIN, "run", "run.yaml"],
                cwd=path,
                capture_output=True,
                check=False,
                timeout=120,
            )
        except subprocess.TimeoutExpired:
            return {"failure": "timeout"}
        if r.returncode:
            return {
                "failure": "exit_" + str(r.returncode),
                "stderr": r.stderr.decode(errors="replace")[-2048:],
            }
        try:
            return extract(path, digest, years, burn)
        except (KeyError, ValueError, FileNotFoundError, TypeError):
            return {"failure": "invalid_output"}


def simulate(job):
    out, p, item = job
    result = {}
    for arm in ARMS:
        path = b.HOME / "inputs" / (arm + "-" + p)
        data = b.checked(path, item[arm])
        result[arm] = [
            run(out, data, item[arm], y, burn)
            for y in FIX["years"]
            for burn in FIX["burns"]
        ]
    if p == CONTROL:
        assert result["2015"] == result["2027"] and not any(
            "failure" in v for v in result["2015"]
        )
    blob = b.encode(result)
    partial = out / (p + ".partial")
    partial.write_bytes(blob)
    partial.rename(out / (p + ".json"))
    return b.sha(blob)


def execute(name, workers, resume):
    _, _, keys, _ = b.preflight()
    index = orjson.loads(b.checked(b.HOME / "inputs/index.json", INDEX))
    assert index["binary"] == binary() and sorted(index["inputs"]) == keys
    out = b.HOME / name
    out.mkdir(exist_ok=resume)
    assert out.resolve() == out and not (out / "digests.json").exists()
    if name == "repeat":
        keys = sorted(set(keys[::100] + [CONTROL]))
    keys = [CONTROL] + [k for k in keys if k != CONTROL]
    digests = {}
    if resume:
        for p in keys:
            path = out / (p + ".json")
            if path.exists():
                assert path.resolve() == path
                raw = path.read_bytes()
                r = orjson.loads(raw)
                assert b.encode(r) == raw and set(r) == set(ARMS)
                assert all(len(r[a]) == 6 for a in ARMS)
                digests[p] = b.sha(raw)
        print(
            "resuming after",
            len(digests),
            "complete stations",
            b.sha(b.encode(digests)),
            flush=True,
        )
    if CONTROL in digests:
        with tempfile.TemporaryDirectory(dir=out) as scratch:
            assert (
                simulate((Path(scratch), CONTROL, index["inputs"][CONTROL]))
                == digests[CONTROL]
            )
    else:
        digests[CONTROL] = simulate((out, CONTROL, index["inputs"][CONTROL]))
    jobs = [(out, p, index["inputs"][p]) for p in keys if p not in digests]
    print("all-E parity passed", flush=True)
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for i, h in enumerate(pool.map(simulate, jobs), 1):
            digests[jobs[i - 1][1]] = h
            if i % 100 == 0:
                print(i, "stations plus control", flush=True)
    if name == "repeat":
        for key, digest in digests.items():
            b.checked(b.HOME / "runs" / (key + ".json"), digest)
    (out / "digests.json").write_bytes(b.encode(digests))
    print("completed", len(keys), "digest", b.sha(b.encode(digests)))


INDEX = "89bc6f16e1c62b4eb498fead2d25843c9574ebdbe608c9eacc548b3ed9a60a40"
if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("name", choices=["runs", "repeat"])
    parser.add_argument("--workers", type=int, default=32)
    parser.add_argument("--resume", action="store_true")
    options = parser.parse_args()
    execute(options.name, options.workers, options.resume)
