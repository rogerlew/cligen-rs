"""Public-only tests. No access to private objects."""

import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import boundary as b
import numpy as np


class Freeze(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tables, _, cls.resolved, cls.allowed = b.preflight()
        cls.fixture = json.loads((b.D / "fixtures.json").read_bytes())

    def test_deny_before_manifest(self):
        with (
            tempfile.TemporaryDirectory() as temp,
            patch.object(b, "HOME", Path(temp)),
            patch.object(b, "read", side_effect=AssertionError),
        ):
            with self.assertRaises(PermissionError):
                b.Evaluation(io.BytesIO())
            p = Path(temp) / "approval.json"
            receipt = b.permission(self.allowed)
            for bad in [
                dict(receipt, candidates=36),
                dict(receipt, columns=["p"]),
                dict(receipt, protocol="old"),
                dict(receipt, keys="other"),
            ]:
                p.write_bytes(b.encode(bad))
                p.chmod(0o600)
                with self.assertRaises(PermissionError):
                    b.Evaluation(io.BytesIO())
            p.write_bytes(b.encode(receipt))
            p.chmod(0o644)
            with self.assertRaises(PermissionError):
                b.Evaluation(io.BytesIO())

    def test_allowlist(self):
        for p, r in self.tables["stations.csv"].items():
            if r["role"] != "evaluation":
                with self.assertRaises(PermissionError):
                    b.daily_path(self.allowed, p, "ghcn")
        for p in ["../", "unknown", "", next(iter(self.allowed)).upper()]:
            with self.assertRaises(PermissionError):
                b.daily_path(self.allowed, p, "ghcn")
        with self.assertRaises(PermissionError):
            b.daily_path(self.allowed, next(iter(self.allowed)), "../ghcn")
        with self.assertRaises(PermissionError):
            b.original(io.BytesIO(), "unknown", {}, self.resolved)
        self.assertEqual(
            b.projected("ghcn"),
            ("date", "source_day", "linked", "p", "high", "low", "td"),
        )
        self.assertEqual(
            len(
                {
                    b.daily_path(self.allowed, p, s)
                    for s in (*b.GRIDS, "ghcn")
                    for p in self.allowed
                }
            ),
            140,
        )

    def test_redirection_and_tamper(self):
        with tempfile.TemporaryDirectory() as temp:
            p = Path(temp) / "x"
            p.write_bytes(b"x")
            link = p.with_name("link")
            link.symlink_to(p)
            for path, h in [(p, b.sha(b"y")), (link, b.sha(b"x"))]:
                with self.assertRaises(ValueError):
                    b.checked(path, h)

    def test_transport(self):
        import adapter
        from climate import RECORD

        for field, raw, expected in self.fixture["legacy_to_physical"]:
            self.assertAlmostEqual(adapter.file_units(field, expected), raw)
        self.assertEqual(adapter.column(123.4567), b"123.46")
        for v in (float("nan"), -1000, 1000):
            with self.assertRaises(ValueError):
                adapter.column(v)
        with self.assertRaises(ValueError):
            adapter.file_units("ww", 1.001)
        slots = [
            {
                "field": f,
                "month": m,
                "record": r,
                "final_flag": "E",
                "final_value": 0,
                "historical": 0,
            }
            for f, r in RECORD.items()
            for m in range(1, 13)
        ]
        sample = (b" " * 80 + b"\n") * 83 + b"untouched"
        self.assertEqual(adapter.render(sample, slots), (sample, {}))
        slots[0].update(final_flag="C", final_value=25.4)
        output, _ = adapter.render(sample, slots)
        pos = 81 * 3 + 8
        self.assertEqual(output, sample[:pos] + b"1.0000" + sample[pos + 6 :])
        slots[0]["final_flag"] = "U"
        with self.assertRaises(ValueError):
            adapter.render(sample, slots)

    def test_calendar_and_denominators(self):
        import climate as c

        f = self.fixture
        x = np.asarray(f["wet_mm"])
        for mm1 in [True, False]:
            v = c.rain_counts(x, np.ones(len(x), bool), mm1, np.zeros(len(x), int))
            self.assertEqual(v[0, :5].tolist(), f["mm1" if mm1 else "positive"])
        mask = np.ones_like(c.DAYS)
        point = {"linked": mask, "td": np.zeros(len(mask))}
        grids = {0: {"td": np.zeros(len(mask))}}
        for count in (9, 10, 23, 24):
            point["linked"] = c.MONTH < 12 * count
            st = c.stats(grids, "H", point)
            self.assertTrue(np.all(st.ok(10) == (count >= 10)))
            self.assertTrue(np.all(st.ok(24) == (count >= 24)))
        for field, v, expected in f["legacy_to_physical"]:
            self.assertAlmostEqual(c.convert(field, v), expected)
        self.assertEqual(
            len(self.resolved) * len(f["years"]) * len(f["burns"]) * 2, f["runs"]
        )


if __name__ == "__main__":
    unittest.main()
