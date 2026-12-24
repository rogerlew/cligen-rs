"""Qualify one native executable per target and assemble verified release bundles."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

from jsonschema import Draft202012Validator

from source_bundle import canonical, digest, git

TARGETS = ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "aarch64-apple-darwin")
SCHEMA = Path("docs/specifications/executable-metadata-v1.schema.json")
NOTES = "RELEASE_NOTES.md"
ARCHIVE = "cligen-rs-6.0.0-source.tar.gz"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs), "duplicate JSON key")
    return result


def read(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def executable(target):
    require(target in TARGETS, "unsupported target")
    return "cligen.exe" if "windows" in target else "cligen"


def version():
    return tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]


def verify_source(source, archive):
    require(source["commit"] == git("rev-parse", "HEAD")
            and source["git_tree"] == git("rev-parse", "HEAD^{tree}"), "wrong source revision")
    files = source["files"]
    paths = [entry["path"] for entry in files]
    require(paths == sorted(set(paths)) and "Cargo.lock" in paths, "invalid source manifest")
    require(hashlib.sha256(canonical(files)).hexdigest() == source["manifest_sha256"],
            "source manifest hash mismatch")
    require(digest(archive) == source["archive_sha256"], "source archive mismatch")


def probe(binary):
    output = subprocess.check_output([binary.resolve(), "capabilities", "--json"], timeout=15)
    return json.loads(output, object_pairs_hook=unique)


def verify(directory, target, source, run_id, status, *, native=False):
    binary = directory / executable(target)
    adjacent = binary.with_name(binary.name + ".json")
    require(all(p.is_file() and not p.is_symlink() for p in (binary, adjacent)),
            "missing or linked executable or sidecar")
    data = read(adjacent)
    schema = read(SCHEMA)
    Draft202012Validator(schema).validate(data)
    require(data["validation"]["status"] == status, "wrong qualification stage")
    require(data["package_version"] == version() and data["release_tag"] == "v" + version(),
            "wrong package version")
    require(data["build"]["target"] == target and data["build"]["run_id"] == run_id
            and data["build"]["lockfile_sha256"] == digest(Path("Cargo.lock")),
            "candidate from different build")
    require(canonical(data["source"]) == canonical(source), "source identity mismatch")
    require(data["binary"]["name"] == binary.name and data["binary"]["sha256"] == digest(binary)
            and data["binary"]["size_bytes"] == binary.stat().st_size, "executable mismatch")
    expected = canonical(read(Path("crates/cligen/schemas/capabilities-v1.json")))
    require(canonical(data["features"]) == expected, "invalid capability values or types")
    if native:
        require(canonical(probe(binary)) == expected, "runtime probe disagrees with sidecar")
    return data


def candidate(binary, target, source_dir, output, run_id):
    source = read(source_dir / "source.json")
    verify_source(source, source_dir / ARCHIVE)
    rustc = subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    require(f"host: {target}" in rustc and "release: 1.92.0" in rustc, "wrong native toolchain")
    require(binary.name == executable(target) and not binary.is_symlink(), "wrong generator")
    require(subprocess.check_output([binary.resolve(), "--version"], text=True).strip()
            == "cligen " + version(), "wrong executable version")
    output.mkdir(parents=True, exist_ok=False)
    staged = output / binary.name
    shutil.copy2(binary, staged)
    data = dict(schema="cligen-rs-binary-release-v1", release_tag="v" + version(),
                package_version=version(), source=source, features=probe(staged),
                binary=dict(name=staged.name, role="generator", sha256=digest(staged),
                            size_bytes=staged.stat().st_size),
                build=dict(target=target, rustc=rustc[0], run_id=run_id,
                           built_utc=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                           lockfile_sha256=digest(Path("Cargo.lock"))),
                validation=dict(status="candidate"))
    (output / (staged.name + ".json")).write_bytes(canonical(data) + b"\n")
    verify(output, target, source, run_id, "candidate", native=True)


def qualify(inputs, source_dir, run_id):
    source = read(source_dir / "source.json")
    verify_source(source, source_dir / ARCHIVE)
    results = {}
    for target in TARGETS:
        hashes = {}
        for mode in ("native", "offline"):
            job = inputs / f"{mode}-{target}"
            data = verify(job, target, source, run_id, "candidate")
            hashes[mode] = data["binary"]["sha256"]
            hashes[mode + "_metadata"] = digest(job / (executable(target) + ".json"))
        results[target] = hashes
    return dict(source_commit=source["commit"], source_sha256=source["archive_sha256"],
                run_id=run_id, release_tag="v" + version(), targets=results)


def distribute(inputs, source_dir, output, run_id, record=None):
    result = qualify(inputs, source_dir, run_id)
    source = read(source_dir / "source.json")
    validation = dict(status="rehearsal", notes=NOTES)
    if record:
        evidence = read(record)
        require(run_id != "local" and canonical(result) == canonical(evidence["qualification"]),
                "unverified release candidates")
        require(git("rev-parse", result["release_tag"] + "^{commit}") == result["source_commit"],
                "tag and qualification disagree")
        require(re.fullmatch(r"10\.5281/zenodo\.[1-9][0-9]*", evidence["concept_doi"])
                and evidence["version_doi"] != evidence["concept_doi"], "invalid DOI pair")
        validation.update(status="release", version_doi=evidence["version_doi"],
                          zenodo_sha256=evidence["zenodo_sha256"])
    output.mkdir(parents=True, exist_ok=False)
    shutil.copyfile(source_dir / ARCHIVE, output / ARCHIVE)
    (output / "qualification.json").write_bytes(canonical(result) + b"\n")
    for target in TARGETS:
        src = inputs / f"native-{target}"
        name = executable(target)
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            shutil.copyfile(src / name, stage / name)
            (stage / name).chmod(0o755)
            data = read(src / (name + ".json"))
            data["validation"] = validation
            (stage / (name + ".json")).write_bytes(canonical(data) + b"\n")
            for path in (Path("CITATION.cff"), Path("LICENSE"), Path("NOTICE"), Path("CREDITS.md"),
                         Path("release") / NOTES, Path("release/source-distribution.md"),
                         Path("docs/software-management.md"), source_dir / "THIRD_PARTY.txt"):
                shutil.copyfile(path, stage / path.name)
            verify(stage, target, source, run_id, validation["status"])
            archive = output / f"cligen-rs-{version()}-{target}.zip"
            with zipfile.ZipFile(archive, "x", zipfile.ZIP_DEFLATED) as bundle:
                for path in sorted(stage.iterdir()):
                    bundle.write(path, path.name)
    sums = "".join(f"{digest(p)}  {p.name}\n" for p in sorted(output.iterdir()))
    (output / "SHA256SUMS").write_text(sums, encoding="utf-8")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("source_dir", type=Path)
    cli.add_argument("output", type=Path)
    cli.add_argument("--run-id", required=True)
    commands = cli.add_subparsers(dest="command", required=True)
    probe_cli = commands.add_parser("candidate")
    probe_cli.add_argument("binary", type=Path)
    probe_cli.add_argument("target", choices=TARGETS)
    dist = commands.add_parser("distribute")
    dist.add_argument("inputs", type=Path)
    dist.add_argument("--verified-record", type=Path)
    args = cli.parse_args()
    if args.command == "candidate":
        candidate(args.binary, args.target, args.source_dir, args.output, args.run_id)
    else:
        distribute(args.inputs, args.source_dir, args.output, args.run_id, args.verified_record)


if __name__ == "__main__":
    main()
