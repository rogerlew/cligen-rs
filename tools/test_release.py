"""Offline negative and positive checks for the release boundary."""
import copy
import hashlib
from pathlib import Path
import tempfile
import zipfile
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
        self.features = release.read(Path("crates/cligen/schemas/capabilities-v2.json"))
        files = [dict(path="Cargo.lock", sha256=digest(Path("Cargo.lock")),
                      size_bytes=Path("Cargo.lock").stat().st_size)]
        self.source = dict(repository="https://github.com/rogerlew/cligen-rs", dirty=False,
                           commit="a" * 40, git_tree="b" * 40, files=files,
                           manifest_sha256=hashlib.sha256(canonical(files)).hexdigest(),
                           archive_sha256="d" * 64)
        self.data = dict(schema="cligen-rs-binary-release-v2", release_tag="v6.0.1",
                         package_version="6.0.1", source=self.source, features=self.features,
                         binary=dict(name="cligen", role="generator", sha256=digest(self.binary),
                                     size_bytes=7),
                         build=dict(target=self.target, mode="native",
                                    rustc="rustc 1.92.0 (ded5c06cf 2025-12-08)", run_id="123",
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
            ("build", "mode", "offline"), ("build", "rustc", "rustc 1.91.0"),
            ("build", "run_id", "124"), ("build", "target", release.TARGETS[1]),
            ("features", "run_file_version", True), ("features", "cli_text_version", 1.0),
            ("features", "k10_burn_supported", False), ("features", "cli_parquet_versions", [1]),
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


    def test_snapshot_and_verified_record(self):
        receipt = dict(head_sha="a" * 40, head_branch="main", path=".github/workflows/build.yml",
                       event="workflow_dispatch", conclusion="success")
        result = dict(run_id="123", release_tag="v6.0.1", source_commit="a" * 40)
        snapshot = self.root / "zenodo.zip"
        with zipfile.ZipFile(snapshot, "w") as archive:
            archive.write("Cargo.lock", "wrapper/Cargo.lock")
        record = self.root / "record.json"
        record.write_bytes(canonical(dict(qualification=result, concept_doi="10.5281/zenodo.1",
                                          version_doi="10.5281/zenodo.2", zenodo_sha256=digest(snapshot))))
        with patch.object(release, "git", return_value="a" * 40), patch.object(
                release.subprocess, "check_output", return_value=canonical(receipt)) as fetch:
            verified = release.verified_release(record, result, self.source)
            self.assertEqual(verified["status"], "release")
            fetch.return_value = canonical(dict(receipt, head_branch="other"))
            with self.assertRaisesRegex(ValueError, "qualified main"):
                release.verified_release(record, result, self.source)
            fetch.return_value = canonical(receipt)
            with zipfile.ZipFile(snapshot, "w") as archive:
                archive.writestr("wrapper/Cargo.lock", "changed")
            with self.assertRaisesRegex(ValueError, "changed snapshot"):
                release.verified_release(record, result, self.source)

    def test_distinct_builds_and_rehearsal(self):
        source_dir = self.root / "source"
        source_dir.mkdir()
        (source_dir / "source.json").write_bytes(canonical(self.source))
        (source_dir / "THIRD_PARTY.txt").write_bytes(b"notice")
        (source_dir / release.ARCHIVE).write_bytes(b"archive")
        for target in release.TARGETS:
            for mode in ("native", "offline"):
                job = self.root / f"{mode}-{target}"
                job.mkdir()
                name = release.executable(target)
                data = copy.deepcopy(self.data)
                data["binary"]["name"] = name
                data["build"].update(target=target, mode=mode)
                (job / name).write_bytes(self.binary.read_bytes())
                (job / (name + ".json")).write_bytes(canonical(data))
        output = self.root / "rehearsal"
        with patch.object(release, "verify_source"), patch.object(release, "check_export"):
            release.distribute(self.root, source_dir, output, "123")
            inv = release.read(output / "inventory.json")
            self.assertEqual(inv["validation"]["status"], "rehearsal")
            for target, item in inv["targets"].items():
                name = release.executable(target)
                with zipfile.ZipFile(output / item["archive"]) as bundle:
                    metadata = bundle.read(name + ".json")
                    self.assertEqual(hashlib.sha256(metadata).hexdigest(), item["sidecar_sha256"])
                    self.assertEqual(bundle.read(name), self.binary.read_bytes())
            (self.root / f"offline-{self.target}" / "cligen.json").write_bytes(self.sidecar.read_bytes())
            with self.assertRaisesRegex(ValueError, "different build"):
                release.qualify(self.root, source_dir, "123")

    def test_forged_manifest(self):
        with patch.object(release, "git", return_value=""), patch.object(
                release, "export_tree", return_value=dict(self.source, files=[])):
            with self.assertRaisesRegex(ValueError, "wrong Git export"):
                release.check_export(self.source, self.root)


if __name__ == "__main__":
    unittest.main()
