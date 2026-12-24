"""Check a synced 2026.12 GHCN tree against 2026.07 and compare two Linux generators."""

import hashlib
import subprocess
import sys
import tarfile
import tempfile
from collections import Counter
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(old_archive, tree):
    assert digest(old_archive) == "119053deacd1ff8b51cece29bd7e400611ad5da04a1ce72f67ef0fc7274eac21"
    remaining = {p.relative_to(tree) for p in tree.rglob("*") if p.is_file()}
    print("Regular files", len(remaining))
    changes = {}
    with tarfile.open(old_archive, "r|gz") as archive:
        for member in archive:
            if member.isdir():
                continue
            assert member.isfile(), member.name
            path = Path(member.name)
            remaining.remove(path)
            old = archive.extractfile(member).read()
            new = (tree / path).read_bytes()
            if old == new:
                continue
            first, tail = old.split(b"\n", 1)
            assert first.startswith(b" Australia    ") and len(first.rstrip()) == 42
            assert len(first) == 80 and first[42:] == b" " * 38
            assert new == first[1:] + b" \n" + tail, path
            changes[path] = new
    assert not remaining, remaining
    tiers = Counter(p.parent.name for p in changes)
    assert tiers == {"all_years": 43, "10-year": 12, "20-year": 7, "30-year": 24}
    print("Changed", dict(tiers))
    for path, data in changes.items():
        assert changes[Path("all_years", path.name)] == data
    return sorted(p for p in changes if p.parent.name == "all_years")


def compare(station, rust, fortran):
    with tempfile.TemporaryDirectory() as temp:
        wd = Path(temp)
        (wd / "station.par").write_bytes(station.read_bytes())
        (wd / "inp.yaml").write_text(
            "cligen_runspec: 1\nstation: {par: station.par}\nmode: continuous\n"
            "simulation: {begin_year: 1, years: 1}\n"
            'output: {cli: wepp.cli, command_echo: "-istation.par"}\n'
        )
        subprocess.run([rust, "run", "inp.yaml"], cwd=wd, check=True, timeout=30,
                       stdout=subprocess.DEVNULL)
        output = wd / "wepp.cli"
        weather = output.read_bytes()
        output.unlink()
        subprocess.run([fortran, "-istation.par"], cwd=wd, check=True, timeout=30,
                       input=b"5\n1\n1\nwepp.cli\nn\n\n", stdout=subprocess.DEVNULL)
        assert weather == output.read_bytes(), station
        assert len(weather.rstrip().splitlines()[15:]) == 365, station
        return hashlib.sha256(weather).hexdigest()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with Python assertions enabled")
    old, synced, rust, fortran = [Path(arg).resolve() for arg in sys.argv[1:]]
    print("Fortran executable", digest(fortran))
    print("Rust executable", digest(rust))
    for par in verify(old, synced):
        print(par.name, compare(synced / par, rust, fortran))
