#!/usr/bin/env python3
"""Unit tests for the frozen A13M1 analysis contract."""
from __future__ import annotations

import importlib.util
import sys
import unittest
from pathlib import Path

import numpy as np

PATH = Path(__file__).with_name("analyze.py")
SPEC = importlib.util.spec_from_file_location("a13m1_analyze_test", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class ContractTests(unittest.TestCase):
    def test_log_variance_round_trip(self) -> None:
        variances = np.linspace(0.0, 3.0, 12)
        np.testing.assert_allclose(MODULE.decode(MODULE.encode(variances, 0.01), 0.01), variances, atol=1e-14)

    def test_decode_clips_negative_roundoff(self) -> None:
        coefficients = np.full(12, np.log(0.005))
        np.testing.assert_array_equal(MODULE.decode(coefficients, 0.01), np.zeros(12))

    def test_metrics_distinguish_variance_and_full_covariance(self) -> None:
        variances = np.arange(1.0, 13.0)
        target = np.diag(variances)
        target[0, 1] = target[1, 0] = 2.0
        self.assertEqual(MODULE.variance_rmse(variances, variances), 0.0)
        self.assertGreater(MODULE.covariance_rmse(variances, target), 0.0)

    def test_ridge_recovers_linear_multioutput_mapping(self) -> None:
        x = np.arange(60, dtype=np.float64).reshape(20, 3) / 10.0
        x[:, 2] = np.sin(x[:, 2])
        coefficients = np.arange(36, dtype=np.float64).reshape(3, 12) / 100.0
        y = x @ coefficients + np.arange(12, dtype=np.float64)[None, :] / 10.0
        predicted = MODULE.ridge_predict(x, y, x, 1e-10)
        np.testing.assert_allclose(predicted, y, atol=1e-8)

    def test_fold_is_deterministic(self) -> None:
        self.assertEqual(MODULE.fold("p+3800_-11600", 5), MODULE.fold("p+3800_-11600", 5))


if __name__ == "__main__":
    unittest.main()
