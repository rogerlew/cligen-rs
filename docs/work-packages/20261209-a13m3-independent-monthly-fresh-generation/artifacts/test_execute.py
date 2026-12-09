#!/usr/bin/env python3
"""Contract tests for A13M3 fresh generation."""
from __future__ import annotations

import importlib.util
import sys
import unittest
from pathlib import Path

import numpy as np

PATH = Path(__file__).with_name("execute.py")
SPEC = importlib.util.spec_from_file_location("a13m3_execute_test", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC); sys.modules[SPEC.name] = MODULE; SPEC.loader.exec_module(MODULE)


class ContractTests(unittest.TestCase):
    def test_monthly_seeds_are_domain_separated(self) -> None:
        seeds = [MODULE.monthly_seed("az026481", "candidate", "0x31a7c5e90bd2468f", 0, month) for month in range(12)]
        self.assertEqual(len(set(seeds)), 12)
        self.assertEqual(seeds, [MODULE.monthly_seed("az026481", "candidate", "0x31a7c5e90bd2468f", 0, month) for month in range(12)])

    def test_balanced_tenths_is_exact_and_deterministic(self) -> None:
        amplitudes = np.linspace(0.2, 1.3, 12)
        states = np.arange(192, dtype=np.float64).reshape(16, 12) / 100.0
        states -= np.mean(states, axis=0)
        first = MODULE.balanced_tenths(amplitudes, states)
        second = MODULE.balanced_tenths(amplitudes, states)
        np.testing.assert_array_equal(first, second)
        np.testing.assert_array_equal(np.sum(first, axis=0), np.zeros(12, dtype=np.int64))

    def test_station_features_use_thirteen_values(self) -> None:
        document = {"parameters": {"location": {"latitude": 40.0, "longitude": -110.0}, "temperature": {"maximum_mean": [60.0] * 12, "minimum_mean": [40.0] * 12}}}
        angle = 2.0 * np.pi * (np.arange(12) + 0.5) / 12.0
        basis = np.column_stack((np.cos(angle), np.sin(angle), np.cos(2 * angle), np.sin(2 * angle)))
        features = MODULE.station_features(document, "cold", basis, ["arid_boundary", "cold", "hot_arid", "humid", "monsoonal_transition", "non_monsoonal_semi_arid"])
        self.assertEqual(features.shape, (13,))
        self.assertEqual(features[-5], 1.0)


if __name__ == "__main__": unittest.main()
