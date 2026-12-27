"""Rebuild from two NOAA files. No extracted tree or inventory is needed."""

import gzip
import hashlib
import json
import re
import shutil
import tarfile
import urllib.request
from pathlib import Path

BASE = "https://www.ncei.noaa.gov/pub/data/ghcn/daily/"
PIN = Path(__file__).with_name("snapshot.json")
FILES = ("ghcnd_all.tar.gz", "ghcnd-stations.txt")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def acquire(root, pin=PIN, fetch=False, new_snapshot=False):
    root.mkdir(parents=True, exist_ok=True)
    if new_snapshot and pin == PIN:
        raise ValueError("supply a new local --pin path to record another NOAA release")
    expected = {} if new_snapshot else json.loads(pin.read_text())
    for name in FILES:
        path = root / name
        if fetch and not path.exists():
            part = path.with_suffix(path.suffix + ".part")
            with (
                urllib.request.urlopen(BASE + name, timeout=120) as response,
                part.open("xb") as dst,
            ):
                shutil.copyfileobj(response, dst, 1024 * 1024)
            if not new_snapshot and digest(part) != expected[name]:
                raise ValueError(
                    f"NOAA release changed for {name}. Retained {part} for inspection."
                )
            part.rename(path)
        actual = digest(path)
        if new_snapshot:
            expected[name] = actual
        if actual != expected[name]:
            raise ValueError(f"checksum mismatch for {path}")
    if new_snapshot:
        with pin.open("x") as f:
            json.dump(expected, f, indent=2, sort_keys=True)
            f.write("\n")
    return expected


def us_records(path, version):
    seen = set()
    with (
        gzip.open(path, "rb") as stream,
        tarfile.open(fileobj=stream, mode="r|", bufsize=1024 * 1024) as tar,
    ):
        for f in tar:
            if f.isdir() and f.name == "ghcnd_all":
                continue
            if not f.isfile() or f.name in seen:
                raise ValueError(f"unexpected or duplicate entry {f.name}")
            seen.add(f.name)
            if f.name == "ghcnd-version.txt":
                version.append(tar.extractfile(f).read().decode())
                continue
            if not re.fullmatch(r"ghcnd_all/[^/]{11}\.dly", f.name):
                raise ValueError(f"bad station path {f.name}")
            sid = f.name[10:21]
            if sid.startswith("US"):
                yield sid, tar.extractfile(f).read()
        while stream.read(1024 * 1024):
            pass
    if not version:
        raise ValueError("missing GHCN version")
