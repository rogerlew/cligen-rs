#!/usr/bin/env python3
import importlib.util
from pathlib import Path
import numpy as np

P = Path(__file__).with_name("execute.py")
S = importlib.util.spec_from_file_location("a11e15", P)
M = importlib.util.module_from_spec(S)
S.loader.exec_module(M)


def test_seed_is_stable_and_separated():
    assert M.seed("x", "m", "0x1", 0) == M.seed("x", "m", "0x1", 0)
    assert M.seed("x", "m", "0x1", 0) != M.seed("x", "m", "0x1", 1)


def test_ar1_is_centered_and_sample_normalized():
    z = np.asarray(M.ar1([float(i) for i in range(1, 17)], 0.4))
    assert abs(float(np.mean(z))) < 1e-12
    assert abs(float(np.std(z, ddof=1)) - 1.0) < 1e-12


def test_summary_accepts_strong_candidate():
    metrics = {k: 1.0 for k in M.METRICS}
    candidate = dict(metrics)
    candidate["annual_temperature_dispersion_error"] = 0.5
    rows = [{"station_id": "s", "faithful_metrics": metrics, "candidate_metrics": candidate} for _ in range(3)]
    gate = {"annual_max": 0.9, "noninferiority_max": 1.05, "improvement_fraction_min": 1 / 3, "station_annual_max": 1.25}
    assert M.summary(rows, gate, True)["passes"]


def test_manifest_is_frozen_and_disjoint():
    M.validate(M.json.loads(M.MANIFEST.read_text()))
