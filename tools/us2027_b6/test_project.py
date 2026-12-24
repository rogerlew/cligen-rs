"""Run against verified, locally staged packages. No observation access."""

import json
import os
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

import project as p


@unittest.skipUnless(os.getenv("B6_PACKAGES"), "requires staged exports")
class Upgrade(unittest.TestCase):
    def test_localization(self):
        packages = Path(os.environ["B6_PACKAGES"])
        key = "id106388.par"
        version = next(iter(p.RELEASES))
        with TemporaryDirectory() as tmp:
            path = Path(tmp)
            par, recipe, aux = (
                path / "adjusted.par",
                path / "method",
                path / "adjustment",
            )
            rows = (packages / version / key).read_bytes().splitlines(keepends=True)
            rows[8] = rows[8][:8] + b" 30.00" + rows[8][14:]
            par.write_bytes(b"".join(rows))
            recipe.write_text("Synthetic fixture, January Tmax set to 30 F")
            aux.write_bytes(b"30.00")
            project = path / "project"
            pin = p.create(packages, project, version, key, 1, 0, par, recipe, [aux])
            for src in [par, recipe, aux]:
                src.unlink()
            record = p.replay(project, pin)
            self.assertNotEqual(
                record["inputs"][key], record["inputs"]["localized.par"]
            )
            self.assertEqual(
                record["effective"]["station"]["input_sha256"],
                record["inputs"]["localized.par"],
            )
            (project / "aux-0000").unlink()
            with self.assertRaises(ValueError):
                p.replay(project, pin)

    def test_upgrade(self):
        packages = Path(os.environ["B6_PACKAGES"])
        versions = list(p.RELEASES)
        key = "id106388.par"
        results = {}
        with TemporaryDirectory() as tmp:
            defaults = {"key": key, "years": 30, "burn": 0, "version": versions[0]}
            old = Path(tmp) / "old"
            pin = p.create(packages, old, **defaults)
            defaults.update(version=versions[1], burn=13)
            new = Path(tmp) / "new"
            upgraded = p.create(packages, new, **defaults)
            for path, h in [(new, upgraded), (old, pin)]:
                result = p.replay(path, h)
                version = result["release"]["version"]
                self.assertIn("version=" + version, result["link"])
                self.assertEqual(
                    result["generation"]["burn_per_stream"], 0 if path == old else 13
                )
                # Station-document input must produce the same climate.
                doc = key[:-4] + ".station.json"
                spec = (
                    (path / "run.yaml")
                    .read_bytes()
                    .replace(b"par: id106388.par", b"document: id106388.station.json")
                )
                other = p.execute(
                    (path / "cligen").read_bytes(), doc, (path / doc).read_bytes(), spec
                )
                self.assertEqual(
                    other["run.cli"].replace(
                        b"--station-document=id106388.station.json",
                        b"-iid106388.par",
                        1,
                    ),
                    (path / "run.cli").read_bytes(),
                )
                results[version] = {
                    "pin": h,
                    "link": result["link"],
                    "cli": result["outputs"]["run.cli"],
                    "days": json.loads(other["run.cli.provenance.json"])["actual"][
                        "emitted_day_count"
                    ],
                }
            self.assertNotEqual((new / key).read_bytes(), (old / key).read_bytes())
            for name in [
                key,
                "manifest.json",
                "run.yaml",
                "cligen",
                "stations.db",
                "id106388.station.json",
                "project.json",
            ]:
                path = old / name
                data = path.read_bytes()
                path.unlink()
                with self.assertRaises(ValueError):
                    p.replay(old, pin)
                path.write_bytes(data + b"x")
                with self.assertRaises(ValueError):
                    p.replay(old, pin)
                path.write_bytes(data)
            with self.assertRaises(FileExistsError):
                p.create(packages, old, **defaults)
            with self.assertRaises(KeyError):
                p.selection(packages / versions[1], versions[1], key.upper())
            with self.assertRaises(ValueError):
                p.selection(packages / versions[1], versions[0], key)
            print(json.dumps(results, indent=2, sort_keys=True))
