"""Compare GitHub or Zenodo ZIP contents with the release commit's Git export."""
import argparse
import hashlib
from pathlib import Path, PurePosixPath
import tempfile
import zipfile

from source_bundle import digest, export_tree


def verify_zip(path, manifest):
    expected = {entry["path"]: entry["sha256"] for entry in manifest["files"]}
    roots = set()
    with zipfile.ZipFile(path) as snapshot:
        for info in snapshot.infolist():
            if info.is_dir():
                continue
            full = PurePosixPath(info.filename)
            roots.add(full.parts[0])
            name = "/".join(full.parts[1:])
            if len(roots) != 1 or name not in expected or (info.external_attr >> 28) == 10:
                raise ValueError(f"unexpected snapshot member: {name}")
            with snapshot.open(info) as member:
                if hashlib.file_digest(member, "sha256").hexdigest() != expected.pop(name):
                    raise ValueError(f"changed snapshot file: {name}")
    if expected:
        raise ValueError(f"missing snapshot files including {next(iter(expected))}")
    return digest(path)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("snapshot", type=Path)
    with tempfile.TemporaryDirectory() as tmp:
        source = export_tree(Path(tmp) / "export")
        print(source["commit"], len(source["files"]), verify_zip(cli.parse_args().snapshot, source))
