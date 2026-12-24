"""Lossless storage experiment on newly generated temporary files only."""
from pathlib import Path
from tempfile import TemporaryDirectory
from time import perf_counter_ns
from zipfile import ZipFile, ZIP_DEFLATED
import json
import shutil
import sys
import types

from bench import DONORS, digest, execute, stage, verify


def inventory(root):
    return {path.relative_to(root).as_posix(): path.read_bytes()
            for path in sorted(root.rglob("*")) if path.is_file()}


def archive(files, destination):
    # All names come from our private temporary workload. Never extract
    # arbitrary archives. Compare every reconstructed file in memory.
    start = perf_counter_ns()
    index = {name: digest(data) for name, data in files.items()}
    objects = {index[name]: data for name, data in files.items()}
    with ZipFile(destination, "x", ZIP_DEFLATED, compresslevel=1) as out:
        for key, data in objects.items():
            out.writestr(key, data)
        out.writestr("paths.json", json.dumps(index, sort_keys=True))
    elapsed = (perf_counter_ns() - start) / 1e6
    with ZipFile(destination) as stored:
        restored = json.loads(stored.read("paths.json"))
        assert restored == index
        for name, key in restored.items():
            data = stored.read(key)
            assert digest(data) == key and data == files[name]
        quality = {key for name, key in index.items() if name.endswith(".quality.json")}
        compressed = sum(stored.getinfo(key).compress_size for key in quality)
    return dict(files_restored=len(files), objects=len(objects),
                unique_bytes=sum(map(len, objects.values())),
                archive_bytes=destination.stat().st_size,
                quality_bytes=sum(len(objects[key]) for key in quality),
                quality_deflated_bytes=compressed, pack_ms=round(elapsed, 2))


def measure(root, label):
    files = inventory(root)
    attempts = {name: data for name, data in files.items() if name.startswith("attempts/")}
    warm = archive(attempts, root.parent / f"{label}-attempts.zip")
    cold = archive(files, root.parent / f"{label}-all.zip")
    live = sum(len(files[name]) for name in files.keys() - attempts.keys())
    print(json.dumps(dict(case=label, logical_bytes=sum(map(len, files.values())),
                          live_bytes=live, live_plus_archive_bytes=live + warm["archive_bytes"],
                          attempts=warm, cold=cold)), flush=True)


def deployed(root, source):
    # Load the checkout's exact adapter and release verifier without importing
    # the rest of WEPPpy. Use its published binary and unmodified receipts.
    package = types.ModuleType("worker_sample")
    package.__path__ = [str(source)]
    sys.modules[package.__name__] = package
    from worker_sample import rust_adapter, rust_release
    binary = rust_release.verify_pair(source / "bin/cligen-rs-6.0.0", protected=False)
    donor = Path("fixtures") / DONORS[0]
    station = root / donor.name
    shutil.copyfile(donor, station)
    build = rust_adapter.RustBuild(binary, root / "attempts", False, None)
    with rust_adapter.build_scope(build):
        rust_adapter.generate(root, station, "wepp.cli", burn=None, years=31)
    assert (root / "wepp.cli").read_bytes() == next(build.root.glob("*/weather.cli")).read_bytes()
    verify((next(build.root.iterdir()), None, None), 0, "base", {})
    measure(root, "adapter-6.0.0")

    # Preserve the first build and perform a failed, then corrected, rebuild.
    # A modified active file must never serve as the archive's raw weather.
    history = root / "attempts"
    build.root.rename(history.parent / "previous")
    history.mkdir()
    (history.parent / "previous").rename(history / "previous")
    current = history / "current"
    current.mkdir()
    rebuild = rust_adapter.RustBuild(binary, current, False, None)
    with rust_adapter.build_scope(rebuild):
        station.write_bytes(b"malformed station\n")
        try:
            rust_adapter.generate(root, station, "wepp.cli", burn=None, years=31)
        except RuntimeError as failure:
            assert "CLIGEN Rust exited" in str(failure)
        else:
            raise AssertionError("invalid station accepted")
        shutil.copyfile(donor, station)
        rust_adapter.generate(root, station, "wepp.cli", burn=None, years=31)
    assert sorted(json.loads(p.read_bytes())["state"] for p in current.glob("*/status.json")) == [
        "complete", "failed"]
    active = root / "wepp.cli"
    active.write_bytes(active.read_bytes().replace(b"5.323", b"5.324", 1))
    raw = [p.read_bytes() for p in history.rglob("weather.cli")]
    assert len(raw) == 2 and raw[0] == raw[1] != active.read_bytes()
    measure(root, "rebuild-with-failure-and-edited-active")


def spatial(root, candidate):
    for case in range(12):
        job = stage(root / "attempts" / str(case), case, "candidate", candidate)
        execute(job)
        verify(job, case, "candidate", {})
        shutil.copyfile(job[0] / "weather.cli", root / f"{case}.cli")
    measure(root, "native-12-plus-active-copies")


if __name__ == "__main__":
    for generate, source in [(deployed, sys.argv[1]), (spatial, sys.argv[2])]:
        with TemporaryDirectory(dir="target") as tmp:
            work = Path(tmp) / "build"
            (work / "attempts").mkdir(parents=True)
            generate(work, Path(source).resolve())
