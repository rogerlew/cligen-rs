#!/usr/bin/env python3
"""Unit tests for the frozen A13M0 analysis contract."""
from __future__ import annotations

import importlib.util
import sys
import unittest
from pathlib import Path

import numpy as np

PATH = Path(__file__).with_name("analyze.py")
SPEC = importlib.util.spec_from_file_location("a13m0_analyze_test", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class ContractTests(unittest.TestCase):
    def test_basis_is_orthonormal_and_day_weight_centered(self) -> None:
        basis = MODULE.cyclic_basis()
        np.testing.assert_allclose(basis.T @ basis, np.eye(4), atol=1e-14)
        np.testing.assert_allclose(MODULE.WEIGHTS @ basis, np.zeros(4), atol=1e-14)

    def test_psd_rank_retains_two_nonnegative_modes(self) -> None:
        matrix = np.diag([-3.0, 1.0, 2.0, 4.0])
        projected = MODULE.psd_rank(matrix, rank=2)
        np.testing.assert_allclose(np.linalg.eigvalsh(projected), [0.0, 0.0, 2.0, 4.0], atol=1e-14)

    def test_pack_round_trip_and_reconstruction(self) -> None:
        latent = np.asarray(
            [[2.0, 0.2, 0.0, 0.0], [0.2, 1.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0], [0.0, 0.0, 0.0, 0.1]]
        )
        np.testing.assert_allclose(MODULE.unpack(MODULE.pack(latent)), latent)
        reconstructed = MODULE.reconstruct(MODULE.pack(latent), MODULE.cyclic_basis())
        self.assertEqual(reconstructed.shape, (12, 12))
        self.assertGreaterEqual(float(np.min(np.linalg.eigvalsh(reconstructed))), -1e-14)

    def test_ridge_recovers_linear_multioutput_mapping(self) -> None:
        x = np.arange(60, dtype=np.float64).reshape(20, 3) / 10.0
        x[:, 2] = np.sin(x[:, 2])
        coefficients = np.arange(30, dtype=np.float64).reshape(3, 10) / 100.0
        y = x @ coefficients + np.arange(10, dtype=np.float64)[None, :] / 10.0
        predicted = MODULE.ridge_predict(x, y, x, 1e-10)
        np.testing.assert_allclose(predicted, y, atol=1e-8)

    def test_grid_point_and_fold_are_deterministic(self) -> None:
        self.assertEqual(MODULE.parse_point("p+3800_-11600"), (38.0, -116.0))
        self.assertEqual(MODULE.fold("p+3800_-11600", 5), MODULE.fold("p+3800_-11600", 5))
        with self.assertRaises(MODULE.Error):
            MODULE.parse_point("az026481")


if __name__ == "__main__":
    unittest.main()
