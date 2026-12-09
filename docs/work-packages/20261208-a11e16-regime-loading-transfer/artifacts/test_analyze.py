#!/usr/bin/env python3
import importlib.util
from pathlib import Path
import numpy as np

P = Path(__file__).with_name("analyze.py")
S = importlib.util.spec_from_file_location("a11e16", P)
M = importlib.util.module_from_spec(S)
S.loader.exec_module(M)


def test_leading_loading_recovers_rank_one_matrix():
    vector = np.arange(1.0, 13.0)
    expected = vector / np.linalg.norm(vector) * 2.0
    result = np.asarray(M.leading_loading(np.outer(expected, expected)))
    assert np.allclose(result, expected)


def test_residual_covariance_subtracts_sampling_diagonal():
    tmean = np.tile(np.arange(12.0), (30, 1))
    record = {"tmean": tmean, "texture": {"temp_sd": np.ones((30, 12))}, "observed_days": np.full((30, 12), 4.0)}
    result = M.residual_covariance(record)
    assert np.allclose(result, np.diag(np.full(12, -0.25)))


def test_hash_half_is_stable():
    assert M.half("point") == M.half("point")
    assert M.half("point") in (0, 1)


def test_summary_accepts_strong_candidate():
    faithful = {k: 1.0 for k in M.METRICS}
    candidate = dict(faithful)
    candidate["annual_temperature_dispersion_error"] = 0.5
    rows = [{"station_id": "s", "faithful_metrics": faithful, "candidate_metrics": candidate} for _ in range(3)]
    gate = {"annual_max": 0.9, "noninferiority_max": 1.05, "improvement_fraction_min": 1 / 3, "station_annual_max": 1.25}
    assert M.summary(rows, gate, True)["passes"]


def test_manifest_is_frozen():
    M.validate(M.json.loads(M.MANIFEST.read_text()))
