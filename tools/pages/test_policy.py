"""Synthetic changes and all inclusive boundary tests run without the catalog."""

import math
import unittest
from pathlib import Path
from unittest.mock import patch

from agreement import FIXTURE, ORDER, boundaries, cell, movement, station


class Reference(unittest.TestCase):
    def test_ratios(self):
        for d, n, grade in FIXTURE["station_ties"]:
            self.assertEqual(station(d, n), grade)
        for i, d in enumerate([9, 16, 29, 39]):
            for delta in (-1, 0, 1):
                self.assertEqual(station(d + delta, 144), ORDER[i + (delta > 0)])
        self.assertEqual(station(0, 0, True), "U")

    def test_all_cells(self):
        for _, *cuts in boundaries().values():
            for i, x in enumerate(cuts):
                self.assertEqual(cell("D", x, cuts), ORDER[i])
                self.assertEqual(
                    cell("A", math.nextafter(x, -math.inf), cuts), ORDER[i]
                )
                self.assertEqual(
                    cell("C", math.nextafter(x, math.inf), cuts), ORDER[i + 1]
                )
        for value in [None, -1.0, float("nan"), float("inf")]:
            with self.assertRaises(ValueError):
                cell("B", value, cuts)
        for flag in "EU":
            self.assertEqual(cell(flag, None, cuts), flag)

    def test_altered_boundaries(self):
        for invalid in (b"", b"duplicate", b"rounded"):
            with (
                patch.object(Path, "read_bytes", return_value=invalid),
                self.assertRaises(ValueError),
            ):
                boundaries()

    def test_future(self):
        thresholds = boundaries()
        trial = FIXTURE["improvement"]
        changes = [
            movement(station(x, trial["n"]), station(y, trial["n"]))
            for x, y in zip(trial["before"], trial["after"])
        ]
        for kind in ("promoted", "demoted"):
            self.assertEqual(changes.count(kind), trial[kind])
        for a, b in FIXTURE["coverage"]:
            self.assertEqual(movement(a, b), "coverage")
        self.assertEqual(thresholds, boundaries())


if __name__ == "__main__":
    unittest.main()


class SingleSource(unittest.TestCase):
    def test_no_comparison(self):
        from agreement import comparable

        self.assertEqual(
            comparable("D" * 132 + "E" * 12, "S" * 132 + "E" * 12), ["S", 0, 0, 12, 0]
        )
        self.assertEqual(comparable("U" * 144, "U" * 144), ["U", 0, 0, 0, 144])
        self.assertEqual(comparable("E" * 144, "E" * 144), ["E", 0, 0, 144, 0])
        self.assertEqual(movement("A", "S"), "coverage")

    def test_both_counts(self):
        from agreement import comparable

        self.assertEqual(
            comparable("DD" + "B" * 142, "S-" + "A" * 142), ["A", 0, 142, 0, 0]
        )
        self.assertEqual(
            comparable("D" + "B" * 143, "B" * 15 + "S" * 129), ["B", 1, 15, 0, 0]
        )
