#!/usr/bin/env python3
import importlib.util
import json
from pathlib import Path

import numpy as np

P = Path(__file__).with_name("analyze.py")
S = importlib.util.spec_from_file_location("a11e17", P)
M = importlib.util.module_from_spec(S)
S.loader.exec_module(M)


def test_correlation_vector_and_constant_rule():
    x = np.arange(20.0)
    values = np.column_stack([x, -x, np.ones(20), *[x + index for index in range(9)]])
    vector = M.corr_vector(values)
    assert vector.shape == (66,)
    assert vector[0] == -1.0
    assert vector[1] == 0.0


def test_circular_lag_partition():
    matrix = np.eye(12)
    for left, right in zip(*M.TRIU):
        distance = min(int(right - left), 12 - int(right - left))
        matrix[left, right] = matrix[right, left] = distance
    assert M.lag_means(matrix) == {str(index): float(index) for index in range(1, 7)}


def test_moving_block_indices_are_bounded_and_repeatable():
    first = M.moving_block_indices(16, 5, np.random.Generator(np.random.Philox(9)))
    second = M.moving_block_indices(16, 5, np.random.Generator(np.random.Philox(9)))
    assert np.array_equal(first, second)
    assert first.shape == (16,)
    assert np.all((first >= 0) & (first < 16))


def test_ratio_classification_uses_frozen_envelope():
    assert M.classify_ratio(np.linspace(1.1, 1.3, 100), 1.0) == "COHERENCE_PENALTY_RESAMPLING_ROBUST"
    assert M.classify_ratio(np.linspace(0.7, 0.9, 100), 1.0) == "COHERENCE_GAIN_RESAMPLING_ROBUST"
    assert M.classify_ratio(np.linspace(0.8, 1.2, 100), 1.0) == "COHERENCE_RANKING_PROXY_SENSITIVE"


def test_spearman_handles_ties():
    assert M.spearman([1, 2, 2, 4], [10, 20, 20, 40]) == 1.0


def test_manifest_is_frozen():
    M.validate(json.loads(M.MANIFEST.read_text()))
