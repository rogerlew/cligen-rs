"""Offline negative and positive checks for the release boundary."""
import copy
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from jsonschema import Draft202012Validator, ValidationError

import release
from source_bundle import canonical, digest, inventory


class Qualification(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.target = release.TARGETS[0]
        self.binary = self.root / "cligen"
        self.binary.write_bytes(b"fixture")
        self.sidecar = self.root / "cligen.json"
        self.features = release.read(Path("crates/cligen/schemas/capabilities-v1.json"))
        files = [dict(path="Cargo.lock", sha256=digest(Path("Cargo.lock")),
                      size_bytes=Path("Cargo.lock").stat().st_size)]
        self.source = dict(repository="https://github.com/rogerlew/cligen-rs", dirty=False,
                           commit="a" * 40, git_tree="b" * 40, files=files,
                           manifest_sha256=hashlib.sha256(canonical(files)).hexdigest(),
                           archive_sha256="d" * 64)
        self.data = dict(schema="cligen-rs-binary-release-v1", release_tag="v6.0.0",
                         package_version="6.0.0", source=self.source, features=self.features,
                         binary=dict(name="cligen", role="generator", sha256=digest(self.binary),
                                     size_bytes=7),
                         build=dict(target=self.target, rustc="rustc 1.92.0", run_id="123",
                                    built_utc="2026-12-24T01:02:03Z",
                                    lockfile_sha256=digest(Path("Cargo.lock"))),
                         validation=dict(status="candidate"))
        self.sidecar.write_bytes(canonical(self.data))

    def check(self):
        return release.verify(self.root, self.target, self.source, "123", "candidate")

    def test_candidate_schema_and_probe(self):
        Draft202012Validator.check_schema(release.read(release.SCHEMA))
        self.assertEqual(self.data, self.check())
        with patch.object(release, "probe", return_value={}):
            with self.assertRaisesRegex(ValueError, "runtime probe"):
                release.verify(self.root, self.target, self.source, "123", "candidate", native=True)

    def test_rejects_unqualified_candidates(self):
        for section, key, value in (
            ("source", "dirty", True), ("source", "commit", "c" * 40),
            ("build", "run_id", "124"), ("build", "target", release.TARGETS[1]),
            ("features", "run_file_version", True), ("features", "cli_text_version", 1.0),
            ("features", "k10_burn_supported", True), ("features", "cli_parquet_versions", [1]),
            ("binary", "sha256", "0" * 64), ("binary", "name", "cligen.exe"),
            ("binary", "size_bytes", 8), ("validation", "status", "release"),
        ):
            with self.subTest(key=key):
                data = copy.deepcopy(self.data)
                data[section][key] = value
                self.sidecar.write_bytes(canonical(data))
                with self.assertRaises((ValueError, ValidationError)):
                    self.check()

    def test_rejects_changed_binary_missing_sidecar_and_duplicate_keys(self):
        self.binary.write_bytes(b"Fixture")
        with self.assertRaises(ValueError):
            self.check()
        self.sidecar.unlink()
        with self.assertRaises(ValueError):
            self.check()
        self.sidecar.write_bytes(b'{"schema":0,"schema":1}')
        with self.assertRaisesRegex(ValueError, "duplicate"):
            self.check()

    def test_lfs_pointers_are_not_source(self):
        self.binary.write_bytes(b"version https://git-lfs.github.com/spec/v1\n")
        with self.assertRaisesRegex(ValueError, "LFS"):
            inventory(self.root)


if __name__ == "__main__":
    unittest.main()
