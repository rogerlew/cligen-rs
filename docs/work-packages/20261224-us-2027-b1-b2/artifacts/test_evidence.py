"""Synthetic acceptance tests. Run in addition to calendar_check.py."""

import unittest
from datetime import date
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import numpy as np
from audit import FIELDS, coverage, screen, summarize
from calendar_check import DATES, DAYMET
from history import identities
from readers import N, ghcn
from stations import connected_days


class Evidence(unittest.TestCase):
    def test_official_leap_and_gap(self):
        expected = np.array(DAYMET)
        observed = expected.copy()
        counts = coverage(observed, expected)
        self.assertEqual((counts["months"], counts["years"]), (360, 30))
        self.assertEqual((counts["civil_months"], counts["civil_years"]), (352, 22))
        observed[DATES.index(date(2000, 2, 29))] = False
        counts = coverage(observed, expected)
        self.assertEqual(
            (counts["days"], counts["months"], counts["years"]), (10949, 359, 29)
        )

    def test_source_days_and_wet_thresholds(self):
        values = np.full(N, np.nan)
        values[:7] = [0, 0.1, 1, np.nan, 1, 0, 2]
        data = {v: values.copy() for v in FIELDS["ghcn"]}
        loc = {
            "par": "synthetic",
            "source": "ghcn",
            "cell": "test",
            "status": "fixture",
        }
        _, rows, counts = summarize(loc, data, {"linked": np.ones(N, bool)})
        self.assertEqual(rows[-1]["days"], 6)
        self.assertEqual(
            [counts[k] for k in ("wet", "mm1", "pairs", "wet_dw", "wet_ww", "mm1_ww")],
            [4, 3, 4, 2, 1, 0],
        )

    def test_physical_masks(self):
        data = {k: np.ones(N) for k in ("p", "low", "high", "rhmin", "rhmax", "solar")}
        data["p"][0] = -1
        data["low"][1] = 2
        data["rhmax"][2] = 101
        data["solar"][3] = 0
        self.assertEqual(
            {k: int(v.sum()) for k, v in screen(data).items()},
            {"p": 1, "low": 1, "high": 1, "rhmin": 0, "rhmax": 1, "solar": 0},
        )

    def test_history_union(self):
        rows = [
            {"ghcn": "x", "begin": "19900101", "end": "19910107"},
            {"ghcn": "x", "begin": "19910106", "end": "19910109"},
            {"ghcn": "", "begin": "19910109", "end": "19910110"},
            {"ghcn": "y", "begin": "20201231", "end": "99991231"},
        ]
        self.assertEqual(connected_days(rows), 9)
        self.assertEqual(identities(rows), ["x", "y"])

    def test_point_flags_and_duplicate(self):
        key = "USC00000000"
        r = {"par": "fixture", "latitude": 1, "longitude": 1, "reported_m": 1}
        meta = {key: {"ghcn_lat": 1, "ghcn_lon": 1, "ghcn_m": 1}}
        line = (
            key
            + "200002PRCP"
            + "    0T  "
            + "   11 D "
            + "    0P  "
            + "-9999   " * 25
            + "   23   "
            + "-9999   " * 2
            + "\n"
        )
        with (
            TemporaryDirectory() as root,
            patch("readers.ROOT", Path(root)),
            patch("readers.receipt", return_value={"status": 200, "sha256": "fixture"}),
        ):
            path = Path(root) / "obs" / (key + ".dly")
            path.parent.mkdir()
            path.write_text(line)
            _, data, flags, qc = ghcn(r, key, [], meta)
            self.assertEqual(np.isfinite(data["p"]).sum(), 2)
            self.assertEqual(data["p"][DATES.index(date(2000, 2, 29))], 2.3)
            self.assertEqual(
                (flags["trace"].sum(), qc["p_q"], qc["p_measurement"]), (1, 1, 1)
            )
            path.write_text(line + line)
            with self.assertRaises(AssertionError):
                ghcn(r, key, [], meta)


if __name__ == "__main__":
    unittest.main()
