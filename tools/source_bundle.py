"""Build the offline source distribution from an unmodified release commit."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib


def version():
    return tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]


ARCHIVE = f"cligen-rs-{version()}-source.tar.gz"


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()


def inventory(root):
    entries = []
    for path in sorted(root.rglob("*"), key=lambda p: p.as_posix()):
        if path.is_symlink():
            raise ValueError(f"link in export: {path}")
        if not path.is_file():
            continue
        with path.open("rb") as stream:
            if stream.readline(128).startswith(b"version https://git-lfs.github.com/spec/"):
                raise ValueError(f"LFS pointer in export: {path}")
        entries.append(dict(path=path.relative_to(root).as_posix(),
                            sha256=digest(path), size_bytes=path.stat().st_size))
    return entries


def export_tree(root):
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", "--format=tar", "HEAD"], stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as tar:
            tar.extractall(root, filter="data")
    files = inventory(root)
    required = ("LICENSE", "NOTICE", "CREDITS.md", "CITATION.cff", "Cargo.lock",
                "reference/cligen532/PROVENANCE.md", "release/source-distribution.md")
    if not all((root / name).is_file() for name in required) or (root / "references").exists():
        raise ValueError("incomplete or unexpected source export")
    return dict(repository="https://github.com/rogerlew/cligen-rs", dirty=False,
                commit=git("rev-parse", "HEAD"), git_tree=git("rev-parse", "HEAD^{tree}"),
                files=files, manifest_sha256=hashlib.sha256(canonical(files)).hexdigest())


def vendor(root):
    config = root / ".cargo/config.toml"
    config.parent.mkdir()
    with config.open("xb") as out:
        subprocess.run(["cargo", "vendor", "--locked", "--versioned-dirs", "vendor"],
                       cwd=root, stdout=out, check=True)
    if 'directory = "vendor"' not in config.read_text():
        raise ValueError("unexpected Cargo vendor configuration")
    notices = root / "THIRD_PARTY.txt"
    with notices.open("xb") as out:
        for crate in sorted((root / "vendor").iterdir()):
            info = tomllib.loads((crate / "Cargo.toml").read_text())["package"]
            out.write(f"\n{crate.name}  {info.get('license', 'see license file')}\n".encode())
            for path in sorted(crate.rglob("*")):
                if path.is_file() and path.name.upper().startswith(
                        ("COPYING", "LICENSE", "LICENCE", "NOTICE", "UNLICENSE", "COPYRIGHT")):
                    out.write(f"\n{path.relative_to(root)}\n".encode() + path.read_bytes() + b"\n")
        for path in sorted((root / "release/licenses").glob("*-LICENSE")):
            out.write(path.read_bytes() + b"\n")
        for path in sorted((root / "docs/work-packages").glob("*/artifacts/*-LICENSE.txt")):
            out.write(path.read_bytes() + b"\n")


def build(destination):
    if git("status", "--porcelain", "--untracked-files=no"):
        raise ValueError("tracked changes in candidate checkout")
    if git("rev-parse", "--show-prefix"):
        raise ValueError("run from repository root")
    destination.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "source"
        identity = export_tree(root)
        vendor(root)
        (root / "SOURCE.json").write_bytes(canonical(identity) + b"\n")
        archive = destination / ARCHIVE
        with tarfile.open(archive, "x:gz", compresslevel=5) as tar:
            tar.add(root, arcname="source")
        identity["archive_sha256"] = digest(archive)
        (destination / "source.json").write_bytes(canonical(identity) + b"\n")
        shutil.copyfile(root / "THIRD_PARTY.txt", destination / "THIRD_PARTY.txt")
        print(identity["commit"], len(identity["files"]), identity["archive_sha256"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    build(parser.parse_args().destination)
