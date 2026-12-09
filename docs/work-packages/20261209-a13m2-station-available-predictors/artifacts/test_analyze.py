#!/usr/bin/env python3
"""Unit tests for the A13M2 predictor-surface correction."""
from __future__ import annotations

import importlib.util
import json
import sys
import unittest
from pathlib import Path

PATH = Path(__file__).with_name("analyze.py")
SPEC = importlib.util.spec_from_file_location("a13m2_analyze_test", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class ContractTests(unittest.TestCase):
    def test_manifest_selects_only_location_normals_and_regime(self) -> None:
        manifest = json.loads(MODULE.MANIFEST.read_text())
        names = manifest["selected_feature_names"]
        self.assertEqual(len(names), 13)
        self.assertEqual(names[:3], ["latitude_degrees_north", "longitude_degrees_east", "tmean_c_annual"])
        self.assertFalse(any("temp_sd" in name or "temp_phi" in name for name in names))
        self.assertEqual(sum(name.startswith("regime_") for name in names), 6)

    def test_manifest_and_dependencies_validate(self) -> None:
        MODULE.validate(json.loads(MODULE.MANIFEST.read_text()))


if __name__ == "__main__":
    unittest.main()
