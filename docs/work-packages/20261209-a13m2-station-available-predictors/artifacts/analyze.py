#!/usr/bin/env python3
"""Execute the A13M2 station-available predictor correction."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import platform
import subprocess
import sys
from pathlib import Path
from typing import Any

os.environ.update(OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1", VECLIB_MAXIMUM_THREADS="1")
import numpy as np

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "execution-manifest-v1.json"
M1 = ROOT / "docs/work-packages/20261209-a13m1-independent-monthly-state/artifacts"
DEPS = {
    "a13m1_analyzer": M1 / "analyze.py",
    "a13m1_manifest": M1 / "execution-manifest-v1.json",
    "a13m1_decision": M1 / "predictability-decision-v1.json",
    "a13m1_feature_target": M1 / "feature-target-v1.json",
}


class Error(RuntimeError):
    """The frozen correction contract was violated."""


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canon(value: Any) -> str:
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()).hexdigest()


def write(path: Path, value: Any) -> None:
    partial = path.with_suffix(path.suffix + ".part")
    partial.write_text(json.dumps(value, indent=2, sort_keys=True, allow_nan=False) + "\n")
    partial.replace(path)


def load(name: str, path: Path) -> Any:
    specification = importlib.util.spec_from_file_location(name, path)
    if specification is None or specification.loader is None:
        raise Error(f"cannot load {path}")
    module = importlib.util.module_from_spec(specification)
    sys.modules[name] = module
    specification.loader.exec_module(module)
    return module


def validate(manifest: dict[str, Any]) -> None:
    decision = json.loads(DEPS["a13m1_decision"].read_text())
    if (
        manifest.get("schema_version") != 1
        or manifest.get("execution_id") != "a13m2-station-available-predictors-v1"
        or manifest.get("development_target_access") is not False
        or manifest.get("confirmation_target_access") is not False
        or decision.get("disposition") != "INDEPENDENT_MONTHLY_STATE_PREDICTABILITY_SUPPORTED"
        or len(manifest.get("selected_feature_names", [])) != 13
    ):
        raise Error("manifest or predecessor authority invalid")
    for name, path in DEPS.items():
        if sha(path) != manifest["dependencies"][name]:
            raise Error(f"dependency drift: {name}")


def source(commit: str) -> dict[str, str]:
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    remote = subprocess.check_output(["git", "rev-parse", "origin/main"], cwd=ROOT, text=True).strip()
    if commit != head or commit != remote or len(commit) != 40:
        raise Error("source is not exact published main")
    required = (
        Path(__file__), HERE / "test_analyze.py", MANIFEST, HERE.parent / "package.md",
        ROOT / "docs/specifications/SPEC-A13-STATION-AVAILABLE-PREDICTORS.md",
        ROOT / "docs/exec-plans/20261209-a13-transferable-cyclic-state.md",
    )
    for path in required:
        relative = path.relative_to(ROOT).as_posix()
        if subprocess.check_output(["git", "show", f"{commit}:{relative}"], cwd=ROOT) != path.read_bytes():
            raise Error(f"working source differs: {relative}")
    return {
        "source_commit": commit,
        "source_tree": subprocess.check_output(["git", "rev-parse", f"{commit}^{{tree}}"], cwd=ROOT, text=True).strip(),
    }


def reduced_rows(manifest: dict[str, Any]) -> tuple[Any, dict[str, Any], list[dict[str, Any]], list[str]]:
    m1 = load("a13m2_m1", DEPS["a13m1_analyzer"])
    m1_manifest = json.loads(DEPS["a13m1_manifest"].read_text())
    m1.validate(m1_manifest)
    _, preflight, rows, names, regimes = m1.prepare(m1_manifest)
    selected = manifest["selected_feature_names"]
    indices = [names.index(name) for name in selected]
    if [names[index] for index in indices] != selected or len(set(indices)) != len(indices):
        raise Error("selected feature mapping is not exact")
    reduced = [{**row, "features": row["features"][indices]} for row in rows]
    preflight = {
        **preflight,
        "schema_version": "a13m2-calendar-preflight-1",
        "selected_feature_id": manifest["feature_id"],
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    return m1, preflight, reduced, regimes


def analyze(manifest: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], dict[str, Any]]:
    m1, preflight, rows, regimes = reduced_rows(manifest)
    floor_value = 0.01
    candidate = [row for row in rows if row["role"] == "candidate_fit"]
    validation = [row for row in rows if row["role"] == "fit_validation"]
    selected_alpha, cross_validation = m1.choose_alpha(candidate, manifest, floor_value)
    validation_x = np.stack([row["features"] for row in validation])
    ridge = m1.decode(
        m1.ridge_predict(
            [row["features"] for row in candidate],
            [row["coefficients"] for row in candidate],
            validation_x,
            selected_alpha,
        ),
        floor_value,
    )
    global_median = np.median(np.stack([row["variances"] for row in candidate]), axis=0)
    regime_medians = {
        regime: np.median(np.stack([row["variances"] for row in candidate if row["regime"] == regime]), axis=0)
        for regime in regimes
    }
    evidence_rows = []
    for prediction, row in zip(ridge, validation):
        predictions = {
            "zero": np.zeros(12, dtype=np.float64),
            "oracle_independent_monthly": row["variances"],
            "global_median": global_median,
            "regime_median": regime_medians[row["regime"]],
            "station_available_ridge": prediction,
        }
        evidence_rows.append(
            {
                "point_id": row["point_id"],
                "regime": row["regime"],
                "estimators": {
                    name: {
                        "monthly_variance_rmse_c2": m1.variance_rmse(value, row["variances"]),
                        "full_covariance_rmse_c2": m1.covariance_rmse(value, row["target"]),
                    }
                    for name, value in predictions.items()
                },
                "ridge_monthly_variance_sha256": canon(prediction.tolist()),
            }
        )
    summaries = {
        estimator: m1.summary(evidence_rows, estimator)
        for estimator in ("zero", "oracle_independent_monthly", "global_median", "regime_median", "station_available_ridge")
    }
    halves = {half: [row for row in candidate if (hashlib.sha256(row["point_id"].encode()).digest()[0] & 1) == half] for half in (0, 1)}
    half_predictions = {
        half: m1.decode(
            m1.ridge_predict(
                [row["features"] for row in train],
                [row["coefficients"] for row in train],
                validation_x,
                selected_alpha,
            ),
            floor_value,
        )
        for half, train in halves.items()
    }
    disagreement = [m1.variance_rmse(left, right) for left, right in zip(half_predictions[0], half_predictions[1])]
    ridge_error = summaries["station_available_ridge"]["monthly_variance_rmse_c2"]
    regime_error = summaries["regime_median"]["monthly_variance_rmse_c2"]
    zero_covariance = summaries["zero"]["full_covariance_rmse_c2"]
    oracle_covariance = summaries["oracle_independent_monthly"]["full_covariance_rmse_c2"]
    regime_comparison = {}
    for regime in regimes:
        selected = [row for row in evidence_rows if row["regime"] == regime]
        ridge_median = float(np.median([row["estimators"]["station_available_ridge"]["monthly_variance_rmse_c2"] for row in selected]))
        baseline_median = float(np.median([row["estimators"]["regime_median"]["monthly_variance_rmse_c2"] for row in selected]))
        regime_comparison[regime] = {
            "station_available_ridge_median_variance_rmse_c2": ridge_median,
            "regime_median_variance_rmse_c2": baseline_median,
            "ratio": ridge_median / max(baseline_median, 1e-12),
            "improves": ridge_median < baseline_median,
        }
    improvement_count = sum(value["improves"] for value in regime_comparison.values())
    values = {
        "representation_median_rmse_ratio": oracle_covariance["median"] / max(zero_covariance["median"], 1e-12),
        "ridge_vs_regime_median_variance_rmse_ratio": ridge_error["median"] / max(regime_error["median"], 1e-12),
        "ridge_vs_regime_mean_variance_rmse_ratio": ridge_error["mean"] / max(regime_error["mean"], 1e-12),
        "regimes_improved": improvement_count,
        "hash_half_disagreement_over_error": float(np.median(disagreement)) / max(ridge_error["median"], 1e-12),
    }
    gate = manifest["gate"]
    gates = {
        "independent_month_representation": values["representation_median_rmse_ratio"] <= gate["representation_median_rmse_ratio_max"],
        "ridge_median_vs_regime": values["ridge_vs_regime_median_variance_rmse_ratio"] <= gate["ridge_vs_regime_median_variance_rmse_ratio_max"],
        "ridge_mean_vs_regime": values["ridge_vs_regime_mean_variance_rmse_ratio"] <= gate["ridge_vs_regime_mean_variance_rmse_ratio_max"],
        "regime_improvement_count": improvement_count >= gate["regime_improvement_min"],
        "hash_half_stability": values["hash_half_disagreement_over_error"] <= gate["hash_half_disagreement_over_error_max"],
    }
    supported = all(gates.values())
    decision = {
        "schema_version": "a13m2-decision-1",
        "terminal": "EXECUTED-COMPLETE",
        "disposition": "STATION_AVAILABLE_PREDICTABILITY_SUPPORTED" if supported else "STATION_AVAILABLE_PREDICTABILITY_NOT_SUPPORTED",
        "selected_ridge_alpha": selected_alpha,
        **values,
        "gates": gates,
        "fresh_generation_authorized": supported,
        "station_schema_revision_authorized": False,
        "confirmation_authorized": False,
        "production_authorized": False,
    }
    feature_target = {
        "schema_version": "a13m2-feature-target-1",
        "feature_id": manifest["feature_id"],
        "feature_names": manifest["selected_feature_names"],
        "rows": [
            {
                "point_id": row["point_id"], "role": row["role"], "regime": row["regime"],
                "features": row["features"].tolist(), "coefficients": row["coefficients"].tolist(),
                "monthly_residual_variance_c2": row["variances"].tolist(),
                "target_covariance_sha256": canon(row["target"].tolist()),
            }
            for row in rows
        ],
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    evidence = {
        "schema_version": "a13m2-evidence-1",
        "selected_ridge_alpha": selected_alpha,
        "candidate_fit_cross_validation_mean_variance_rmse_c2": cross_validation,
        "candidate_fit_hash_half_counts": {str(key): len(value) for key, value in halves.items()},
        "hash_half_prediction_disagreement_c2": m1.describe(disagreement),
        "held_out_summaries": summaries,
        "held_out_regime_comparison": regime_comparison,
        "held_out_rows": evidence_rows,
        "decision": decision,
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    evidence["evidence_sha256"] = canon(evidence)
    return preflight, feature_target, evidence, decision


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source-commit")
    parser.add_argument("--execute", action="store_true")
    parser.add_argument("--replay", action="store_true")
    parser.add_argument("--validate-manifest", action="store_true")
    arguments = parser.parse_args()
    manifest = json.loads(MANIFEST.read_text())
    validate(manifest)
    if arguments.validate_manifest:
        print(canon(manifest)); return
    if not arguments.source_commit or arguments.execute == arguments.replay:
        parser.error("choose execute or replay with source commit")
    identity = source(arguments.source_commit)
    runtime = {"python": platform.python_version(), "numpy": np.__version__, "system": platform.system(), "machine": platform.machine()}
    if runtime != manifest["runtime"]:
        raise Error(f"runtime drift: {runtime}")
    preflight, feature_target, evidence, decision = analyze(manifest)
    outputs = {
        "calendar-missingness-preflight-v1.json": preflight,
        "feature-target-v1.json": feature_target,
        "predictability-evidence-v1.json": evidence,
        "predictability-decision-v1.json": decision,
    }
    for name, value in outputs.items(): write(HERE / name, value)
    write(HERE / "execution-receipt-v1.json", {
        "schema_version": "a13m2-execution-receipt-1", "mode": "replay" if arguments.replay else "execute",
        **identity, "runtime": runtime, "inputs": {name: sha(path) for name, path in DEPS.items()},
        "outputs": {name: sha(HERE / name) for name in outputs},
        "development_target_series_accessed": False, "confirmation_target_series_accessed": False,
    })


if __name__ == "__main__":
    main()
