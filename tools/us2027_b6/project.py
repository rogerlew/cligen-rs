"""Resolve explicit local selections once. Replay only pinned, retained bytes."""

import argparse
import hashlib
import json
import os
import platform
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parents[2]
A = ROOT / "docs/work-packages/20261224-us-2027-b5a-b6/artifacts"
RELEASES = json.loads((A / "releases.json").read_bytes())
PROMOTION = A.parents[1] / "20261224-us-2027-b38-promotion/artifacts"
RELEASES.update(json.loads((PROMOTION / "releases.json").read_bytes()))
UPDATED = A.parents[1] / "20261224-us-2027-b310/artifacts"
RELEASES.update(json.loads((UPDATED / "releases.json").read_bytes()))
POSITIVE = A.parents[1] / "20261225-us-2027-positive-events/artifacts"
RELEASES.update(json.loads((POSITIVE / "releases.json").read_bytes()))
LOCATIONS = A.parents[1] / "20261225-us-2027-elevations/artifacts"
RELEASES.update(json.loads((LOCATIONS / "releases.json").read_bytes()))
NATIVE = A.parents[1] / "20261225-us-2027-single-source/artifacts"
RELEASES.update(json.loads((NATIVE / "releases.json").read_bytes()))
DEW = A.parents[1] / "20261225-us-2027-dew-point/artifacts"
RELEASES.update(json.loads((DEW / "releases.json").read_bytes()))
BINARY = ROOT / "target/release/cligen"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path, expected):
    if path.is_symlink() or not path.is_file():
        raise ValueError("missing or linked " + path.name)
    value = path.read_bytes()
    if sha(value) != expected:
        raise ValueError("digest mismatch " + path.name)
    return value


def encode(doc):
    return (json.dumps(doc, indent=2, sort_keys=True, allow_nan=False) + "\n").encode()


def selection(source, version, key):
    identity = RELEASES[version]
    manifest = json.loads(read(source / "manifest.json", identity["manifest"]))
    if any(
        manifest.get(k) != identity[k]
        for k in (
            "version",
            "collection",
            "revision",
            "reconciliation",
            "source_manifest",
            "binary",
            "database",
        )
    ):
        raise ValueError("release identity")
    read(source / "stations.db", identity["database"])
    row = manifest["stations"][key]
    par = read(source / key, row["par"])
    document = read(source / (key[:-4] + ".station.json"), row["document"])
    if json.loads(document)["lineage"]["source_sha256"] != row["par"]:
        raise ValueError("station lineage")
    return identity, par, document


def specification(key, years, burn):
    if type(years) is not int or type(burn) is not int or years < 1 or burn < 0:
        raise ValueError("invalid run length or burn")
    return f"""cligen_runspec: 1
station: {{par: {key}}}
mode: continuous
simulation: {{begin_year: 1, years: {years}, interpolation: none}}
rng: {{burn: {burn}}}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {{cli: run.cli, quality: true}}
""".encode()


def execute(binary, key, station, spec):
    with TemporaryDirectory() as tmp:
        run = Path(tmp)
        (run / key).write_bytes(station)
        (run / "run.yaml").write_bytes(spec)
        exe = run / "cligen"
        exe.write_bytes(binary)
        exe.chmod(0o700)
        subprocess.run(
            [exe, "run", "run.yaml"], cwd=run, check=True, capture_output=True
        )
        return {
            f: (run / f).read_bytes()
            for f in ["run.cli", "run.cli.quality.json", "run.cli.provenance.json"]
        }


def effective_key(local, key):
    return "localized.par" if "localized.par" in local else key


def record(identity, key, local, outputs):
    prov = json.loads(outputs["run.cli.provenance.json"])
    if prov["station"]["input_sha256"] != sha(local[effective_key(local, key)]):
        raise ValueError("station readback")
    link = "stations/?" + urlencode(
        {
            "collection": identity["collection"],
            "version": identity["version"],
            "station": key,
        }
    )
    return {
        "schema": 1,
        "release": identity,
        "station": key,
        "link": link,
        "platform": [platform.system(), platform.machine()],
        "producer": prov["producer"],
        "algorithm": prov["source_authority"],
        "localization": local["recipe.txt"].decode()
        if "recipe.txt" in local
        else "identity",
        "auxiliary": sorted(name for name in local if name.startswith("aux-")),
        "initial_state": "faithful built-in streams",
        "generation": prov["generation"],
        "effective": prov["effective_runspec"],
        "effective_digest": prov["effective_runspec_sha256"],
        "output_schema": prov["artifact"]["output_schema"],
        "inputs": {n: sha(v) for n, v in local.items()},
        "outputs": {n: sha(v) for n, v in outputs.items()},
    }


def create(
    packages, out, version, key, years, burn, localized=None, recipe=None, aux=()
):
    folder = packages / version
    identity, par, doc = selection(folder, version, key)
    local = {
        key: par,
        "cligen": read(BINARY, identity["binary"]),
        "manifest.json": read(folder / "manifest.json", identity["manifest"]),
        "stations.db": read(folder / "stations.db", identity["database"]),
        key[:-4] + ".station.json": doc,
    }
    if (localized is None) != (recipe is None) or (aux and localized is None):
        raise ValueError("supply localized bytes and recipe together")
    if localized is not None:
        local["localized.par"] = localized.read_bytes()
        local["recipe.txt"] = recipe.read_bytes()
        if not local["recipe.txt"].decode().strip():
            raise ValueError("empty localization recipe")
        for i, path in enumerate(aux):
            local[f"aux-{i:04d}"] = path.read_bytes()
    name = effective_key(local, key)
    local["run.yaml"] = specification(name, years, burn)
    out.mkdir(mode=0o700)
    results = execute(local["cligen"], name, local[name], local["run.yaml"])
    data = encode(record(identity, key, local, results))
    for name, value in (local | results).items():
        (out / name).write_bytes(value)
    (out / "project.json").write_bytes(data)
    return sha(data)


def replay(folder, pin):
    raw = read(folder / "project.json", pin)
    r = json.loads(raw)
    key = r["station"]
    identity, _par, _ = selection(folder, r["release"]["version"], key)
    if identity != r["release"] or r["platform"] != [
        platform.system(),
        platform.machine(),
    ]:
        raise ValueError("incompatible project")
    local = {k: read(folder / k, h) for k, h in r["inputs"].items()}
    name = effective_key(local, key)
    if sha(local["cligen"]) != identity["binary"] or local["run.yaml"] != specification(
        name, r["effective"]["years"], r["effective"]["burn"]
    ):
        raise ValueError("unrecognized executable or configuration")
    results = execute(local["cligen"], name, local[name], local["run.yaml"])
    if raw != encode(record(identity, key, local, results)):
        raise ValueError("replay differs")
    for name, data in results.items():
        read(folder / name, sha(data))
    return r


if __name__ == "__main__":
    os.umask(0o077)
    cli = argparse.ArgumentParser(description=__doc__)
    commands = cli.add_subparsers(dest="action", required=True)
    make = commands.add_parser("create")
    make.add_argument("packages", type=Path)
    make.add_argument("out", type=Path)
    make.add_argument("version", choices=RELEASES)
    make.add_argument("key")
    make.add_argument("--years", type=int, required=True)
    make.add_argument("--burn", type=int, required=True)
    make.add_argument("--localized", type=Path)
    make.add_argument("--recipe", type=Path)
    make.add_argument("--aux", type=Path, action="append", default=[])
    check = commands.add_parser("replay")
    check.add_argument("folder", type=Path)
    check.add_argument("pin")
    args = vars(cli.parse_args())
    if args.pop("action") == "create":
        print(create(**args))
    else:
        print(replay(**args)["link"])
