"""Run at repository root, passing deployed Fortran, baseline and candidate binaries."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
from time import perf_counter_ns
import argparse
import json
import shutil
import subprocess

DONORS = ("new-meadows-id/id106388.par", "mt-wilson-ca/ca046006.par",
          "fish-springs-ut/ut422852.par", "jeogla-au/ASN00057011.par")
DIGEST = "265f0ce44e05a3257579b8b0cb49dc01b5270bcec1bcc710e87f04a09c3b225f"


def digest(data):
    return sha256(data).hexdigest()


def stage(directory, case, engine, binary, burns=(None, 17, 12345)):
    directory.mkdir()
    station = Path("fixtures") / DONORS[case % len(DONORS)]
    burn = burns[case // len(DONORS)]
    if engine == "fortran":
        shutil.copyfile(station, directory / station.name)
        flags = [f"-i{station.name}"] + ([] if burn is None else [f"-r{burn}"])
        return (directory, [binary, *flags], b"5\n1\n31\nweather.cli\nn\n\n")
    shutil.copyfile(station, directory / "station.par")
    spec = """cligen_runspec: 1
mode: continuous
output:
  cli: weather.cli
  quality: true
simulation:
  begin_year: 1
  years: 31
station:
  par: station.par
"""
    if engine == "diagnostic":
        spec = spec.replace("quality: true", "quality: false")
    if burn is not None:
        spec += f"generation_profile: wepppy_k10_v1\nrng: {{burn: {burn}}}\n"
    (directory / "inp.yaml").write_text(spec)
    return (directory, [binary, "run", "inp.yaml"], None)


def execute(job):
    directory, command, stdin = job
    subprocess.run(command, cwd=directory, input=stdin, check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)


def verify(job, case, engine, expected):
    directory, _, _ = job
    cli = (directory / "weather.cli").read_bytes()
    body = cli.split(b"\n", 15)[15]
    assert len(body.splitlines()) == 11323
    if case == 0:
        assert digest(b"\n".join(body.splitlines())) == DIGEST
    assert expected.setdefault(("weather", case), digest(body)) == digest(body)
    if engine not in ("fortran", "diagnostic"):
        for suffix in ("", ".provenance.json", ".quality.json"):
            data = (directory / ("weather.cli" + suffix)).read_bytes()
            assert expected.setdefault((suffix, case), digest(data)) == digest(data)


def bench(engines, count, workers, rounds):
    expected = {}
    samples = {name: [] for name in engines}
    with ThreadPoolExecutor(workers) as pool:
        for i in range(rounds + 1):
            for engine in list(engines)[::1 if i % 2 else -1]:
                with TemporaryDirectory(dir="target") as tmp:
                    jobs = [stage(Path(tmp) / str(j), j, engine, engines[engine])
                            for j in range(count)]
                    start = perf_counter_ns()
                    if workers == 1:
                        for job in jobs:
                            execute(job)
                    else:
                        list(pool.map(execute, jobs))
                    elapsed = (perf_counter_ns() - start) / 1e6
                    for case, job in enumerate(jobs):
                        verify(job, case, engine, expected)
                    if i:
                        samples[engine].append(round(elapsed, 3))
    print(json.dumps(dict(series=count, workers=workers, samples_ms=samples,
                          median_ms={k: median(v) for k, v in samples.items()})), flush=True)


def counters(engines):
    # Separate untimed replay of every case to expose skew in generation work.
    with TemporaryDirectory(dir="target") as tmp:
        for case in range(12):
            expected = {}
            for engine, binary in engines.items():
                job = stage(Path(tmp) / f"{case}-{engine}", case, engine, binary)
                execute(job)
                verify(job, case, engine, expected)
            report = (job[0] / "weather.cli.quality.json").read_bytes()
            process = json.loads(report)["process"]
            retries = [sum(cell["rejected_attempts"].values()) for cell in process["retries"]]
            print(json.dumps(dict(case=case, donor=DONORS[case % 4],
                                  burn=[None, 17, 12345][case // 4],
                                  rejected=sum(retries), caps=len(process["cap_give_ups"]),
                                  draws=sum(process["randn_draws"]),
                                  report_bytes=len(report), report_sha256=digest(report),
                                  daily_sha256=expected[("weather", case)])))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fortran", type=Path)
    parser.add_argument("base", type=Path)
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("--spatial", action="store_true")
    parser.add_argument("--diagnose", action="store_true")
    parser.add_argument("--counters", action="store_true")
    args = parser.parse_args()
    assert digest(args.fortran.read_bytes()) == "119ba1de5bc48757901224c8d6e91022a91bf255a45043a98579199e681aaddc"
    engines = dict(fortran=args.fortran.resolve(), base=args.base.resolve())
    if args.candidate:
        engines["candidate"] = args.candidate.resolve()
    if args.counters:
        counters(engines)
    elif args.diagnose:
        bench(dict(fortran=engines["fortran"], candidate=engines["candidate"],
                   diagnostic=engines["candidate"]), 1, 1, 11)
    elif args.spatial:
        for workers in [1, 4]:
            bench(engines, 12, workers, 5)
    else:
        bench(dict(engines, diagnostic=engines["base"]), 1, 1, 11)
