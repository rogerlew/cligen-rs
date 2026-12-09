#!/usr/bin/env python3
"""Execute the A13M1 independent-month state predictability audit."""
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

os.environ.update(
    OPENBLAS_NUM_THREADS="1",
    OMP_NUM_THREADS="1",
    MKL_NUM_THREADS="1",
    VECLIB_MAXIMUM_THREADS="1",
)
import numpy as np

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "execution-manifest-v1.json"
M0 = ROOT / "docs/work-packages/20261209-a13m0-cyclic-state-predictability/artifacts"
DEPS = {
    "a13m0_analyzer": M0 / "analyze.py",
    "a13m0_manifest": M0 / "execution-manifest-v1.json",
    "a13m0_decision": M0 / "predictability-decision-v1.json",
    "a13m0_feature_target": M0 / "feature-target-v1.json",
}


class Error(RuntimeError):
    """The frozen audit contract was violated."""


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def canon(value: Any) -> str:
    encoded = json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
    return hashlib.sha256(encoded).hexdigest()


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


def encode(variances: Any, floor: float) -> np.ndarray:
    values = np.asarray(variances, dtype=np.float64)
    if values.shape[-1] != 12 or not np.isfinite(values).all() or np.any(values < 0.0) or floor <= 0.0:
        raise Error("monthly variances must be finite and nonnegative")
    return np.log(values + floor)


def decode(coefficients: Any, floor: float) -> np.ndarray:
    values = np.asarray(coefficients, dtype=np.float64)
    if values.shape[-1] != 12 or not np.isfinite(values).all() or floor <= 0.0:
        raise Error("monthly variance coefficients must be finite")
    result = np.maximum(np.exp(values) - floor, 0.0)
    if not np.isfinite(result).all():
        raise Error("decoded monthly variances are nonfinite")
    return result


def ridge_predict(train_x: Any, train_y: Any, test_x: Any, alpha: float) -> np.ndarray:
    x = np.asarray(train_x, dtype=np.float64)
    y = np.asarray(train_y, dtype=np.float64)
    test = np.asarray(test_x, dtype=np.float64)
    if x.ndim != 2 or y.shape != (x.shape[0], 12) or test.ndim != 2 or test.shape[1] != x.shape[1]:
        raise Error("invalid ridge dimensions")
    mean = np.mean(x, axis=0)
    scale = np.std(x, axis=0)
    scale[scale == 0.0] = 1.0
    design = np.column_stack((np.ones(x.shape[0]), (x - mean) / scale))
    test_design = np.column_stack((np.ones(test.shape[0]), (test - mean) / scale))
    penalty = np.eye(design.shape[1], dtype=np.float64) * float(alpha)
    penalty[0, 0] = 0.0
    coefficients = np.linalg.solve(design.T @ design + penalty, design.T @ y)
    prediction = test_design @ coefficients
    if not np.isfinite(prediction).all():
        raise Error("nonfinite ridge prediction")
    return prediction


def fold(point_id: str, count: int) -> int:
    return int.from_bytes(hashlib.sha256(point_id.encode()).digest()[:8], "big") % count


def variance_rmse(predicted: Any, target: Any) -> float:
    left = np.asarray(predicted, dtype=np.float64)
    right = np.asarray(target, dtype=np.float64)
    if left.shape != (12,) or right.shape != (12,):
        raise Error("monthly variance RMSE requires twelve values")
    return float(np.sqrt(np.mean(np.square(left - right))))


def covariance_rmse(predicted_variance: Any, target: Any) -> float:
    predicted = np.diag(np.asarray(predicted_variance, dtype=np.float64))
    truth = np.asarray(target, dtype=np.float64)
    if predicted.shape != (12, 12) or truth.shape != (12, 12):
        raise Error("covariance RMSE requires twelve months")
    return float(np.sqrt(np.mean(np.square(predicted - truth))))


def describe(values: Any) -> dict[str, float]:
    array = np.asarray(values, dtype=np.float64)
    if array.ndim != 1 or array.size == 0 or not np.isfinite(array).all():
        raise Error("summary values must be finite and nonempty")
    quantiles = np.quantile(array, [0.025, 0.25, 0.5, 0.75, 0.975])
    return {
        "minimum": float(np.min(array)),
        "q025": float(quantiles[0]),
        "q25": float(quantiles[1]),
        "median": float(quantiles[2]),
        "q75": float(quantiles[3]),
        "q975": float(quantiles[4]),
        "maximum": float(np.max(array)),
        "mean": float(np.mean(array)),
    }


def choose_alpha(rows: list[dict[str, Any]], manifest: dict[str, Any], floor_value: float) -> tuple[float, dict[str, float]]:
    count = manifest["ridge"]["folds"]
    scores: dict[str, float] = {}
    for alpha in manifest["ridge"]["alphas"]:
        errors: list[float] = []
        for held in range(count):
            train = [row for row in rows if fold(row["point_id"], count) != held]
            test = [row for row in rows if fold(row["point_id"], count) == held]
            if not train or not test:
                raise Error("empty ridge fold")
            prediction = ridge_predict(
                [row["features"] for row in train],
                [row["coefficients"] for row in train],
                [row["features"] for row in test],
                float(alpha),
            )
            errors.extend(
                variance_rmse(decoded, row["variances"])
                for decoded, row in zip(decode(prediction, floor_value), test)
            )
        scores[str(alpha)] = float(np.mean(errors))
    selected = min((float(value) for value in manifest["ridge"]["alphas"]), key=lambda value: (scores[str(value)], -value))
    return selected, scores


def validate(manifest: dict[str, Any]) -> None:
    predecessor = json.loads(DEPS["a13m0_decision"].read_text())
    if (
        manifest.get("schema_version") != 1
        or manifest.get("execution_id") != "a13m1-independent-monthly-state-v1"
        or manifest.get("development_target_access") is not False
        or manifest.get("confirmation_target_access") is not False
        or manifest.get("variance_floor_c2") != 0.01
        or predecessor.get("disposition") != "CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED"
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
        Path(__file__),
        HERE / "test_analyze.py",
        MANIFEST,
        HERE.parent / "package.md",
        ROOT / "docs/specifications/SPEC-A13-INDEPENDENT-MONTHLY-STATE.md",
        ROOT / "docs/exec-plans/20261209-a13-transferable-cyclic-state.md",
    )
    for path in required:
        relative = path.relative_to(ROOT).as_posix()
        if subprocess.check_output(["git", "show", f"{commit}:{relative}"], cwd=ROOT) != path.read_bytes():
            raise Error(f"working source differs: {relative}")
    tree = subprocess.check_output(["git", "rev-parse", f"{commit}^{{tree}}"], cwd=ROOT, text=True).strip()
    return {"source_commit": commit, "source_tree": tree}


def prepare(manifest: dict[str, Any]) -> tuple[Any, dict[str, Any], list[dict[str, Any]], list[str], list[str]]:
    m0 = load("a13m1_m0", DEPS["a13m0_analyzer"])
    m0_manifest = json.loads(DEPS["a13m0_manifest"].read_text())
    m0.validate(m0_manifest)
    observed, preflight = m0.load_fit_only(m0_manifest)
    basis = m0.cyclic_basis()
    base_rows, names, regimes = m0.prepare(observed, basis)
    floor_value = manifest["variance_floor_c2"]
    rows = []
    for row in base_rows:
        variances = np.diag(row["target"]).copy()
        rows.append(
            {
                "point_id": row["point_id"],
                "role": row["role"],
                "regime": row["regime"],
                "features": row["features"],
                "variances": variances,
                "coefficients": encode(variances, floor_value),
                "target": row["target"],
            }
        )
    preflight = {
        **preflight,
        "schema_version": "a13m1-calendar-preflight-1",
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    return m0, preflight, rows, names, regimes


def summary(rows: list[dict[str, Any]], estimator: str) -> dict[str, Any]:
    return {
        "monthly_variance_rmse_c2": describe([row["estimators"][estimator]["monthly_variance_rmse_c2"] for row in rows]),
        "full_covariance_rmse_c2": describe([row["estimators"][estimator]["full_covariance_rmse_c2"] for row in rows]),
    }


def analyze(manifest: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], dict[str, Any]]:
    _, preflight, rows, names, regimes = prepare(manifest)
    floor_value = manifest["variance_floor_c2"]
    candidate = [row for row in rows if row["role"] == "candidate_fit"]
    validation = [row for row in rows if row["role"] == "fit_validation"]
    selected_alpha, cross_validation = choose_alpha(candidate, manifest, floor_value)
    x = np.stack([row["features"] for row in candidate])
    y = np.stack([row["coefficients"] for row in candidate])
    validation_x = np.stack([row["features"] for row in validation])
    ridge = decode(ridge_predict(x, y, validation_x, selected_alpha), floor_value)
    global_median = np.median(np.stack([row["variances"] for row in candidate]), axis=0)
    regime_medians = {
        regime: np.median(np.stack([row["variances"] for row in candidate if row["regime"] == regime]), axis=0)
        for regime in regimes
    }
    evidence_rows: list[dict[str, Any]] = []
    for prediction, row in zip(ridge, validation):
        predictions = {
            "zero": np.zeros(12, dtype=np.float64),
            "oracle_independent_monthly": row["variances"],
            "global_median": global_median,
            "regime_median": regime_medians[row["regime"]],
            "covariate_ridge": prediction,
        }
        evidence_rows.append(
            {
                "point_id": row["point_id"],
                "regime": row["regime"],
                "estimators": {
                    name: {
                        "monthly_variance_rmse_c2": variance_rmse(value, row["variances"]),
                        "full_covariance_rmse_c2": covariance_rmse(value, row["target"]),
                    }
                    for name, value in predictions.items()
                },
                "ridge_monthly_variance_sha256": canon(prediction.tolist()),
            }
        )
    summaries = {
        estimator: summary(evidence_rows, estimator)
        for estimator in ("zero", "oracle_independent_monthly", "global_median", "regime_median", "covariate_ridge")
    }
    halves = {half: [row for row in candidate if (hashlib.sha256(row["point_id"].encode()).digest()[0] & 1) == half] for half in (0, 1)}
    half_predictions = {
        half: decode(
            ridge_predict(
                [row["features"] for row in train],
                [row["coefficients"] for row in train],
                validation_x,
                selected_alpha,
            ),
            floor_value,
        )
        for half, train in halves.items()
    }
    disagreement = [variance_rmse(left, right) for left, right in zip(half_predictions[0], half_predictions[1])]
    ridge_error = summaries["covariate_ridge"]["monthly_variance_rmse_c2"]
    regime_error = summaries["regime_median"]["monthly_variance_rmse_c2"]
    zero_covariance = summaries["zero"]["full_covariance_rmse_c2"]
    oracle_covariance = summaries["oracle_independent_monthly"]["full_covariance_rmse_c2"]
    regime_comparison = {}
    for regime in regimes:
        selected = [row for row in evidence_rows if row["regime"] == regime]
        ridge_median = float(np.median([row["estimators"]["covariate_ridge"]["monthly_variance_rmse_c2"] for row in selected]))
        baseline_median = float(np.median([row["estimators"]["regime_median"]["monthly_variance_rmse_c2"] for row in selected]))
        regime_comparison[regime] = {
            "covariate_ridge_median_variance_rmse_c2": ridge_median,
            "regime_median_variance_rmse_c2": baseline_median,
            "ratio": ridge_median / max(baseline_median, 1e-12),
            "improves": ridge_median < baseline_median,
        }
    improvement_count = sum(value["improves"] for value in regime_comparison.values())
    decision_values = {
        "representation_median_rmse_ratio": oracle_covariance["median"] / max(zero_covariance["median"], 1e-12),
        "ridge_vs_regime_median_variance_rmse_ratio": ridge_error["median"] / max(regime_error["median"], 1e-12),
        "ridge_vs_regime_mean_variance_rmse_ratio": ridge_error["mean"] / max(regime_error["mean"], 1e-12),
        "regimes_improved": improvement_count,
        "hash_half_disagreement_over_error": float(np.median(disagreement)) / max(ridge_error["median"], 1e-12),
    }
    gate = manifest["gate"]
    gates = {
        "independent_month_representation": decision_values["representation_median_rmse_ratio"]
        <= gate["representation_median_rmse_ratio_max"],
        "ridge_median_vs_regime": decision_values["ridge_vs_regime_median_variance_rmse_ratio"]
        <= gate["ridge_vs_regime_median_variance_rmse_ratio_max"],
        "ridge_mean_vs_regime": decision_values["ridge_vs_regime_mean_variance_rmse_ratio"]
        <= gate["ridge_vs_regime_mean_variance_rmse_ratio_max"],
        "regime_improvement_count": improvement_count >= gate["regime_improvement_min"],
        "hash_half_stability": decision_values["hash_half_disagreement_over_error"]
        <= gate["hash_half_disagreement_over_error_max"],
    }
    supported = all(gates.values())
    decision = {
        "schema_version": "a13m1-decision-1",
        "terminal": "EXECUTED-COMPLETE",
        "disposition": (
            "INDEPENDENT_MONTHLY_STATE_PREDICTABILITY_SUPPORTED"
            if supported
            else "INDEPENDENT_MONTHLY_STATE_PREDICTABILITY_NOT_SUPPORTED"
        ),
        "selected_ridge_alpha": selected_alpha,
        **decision_values,
        "gates": gates,
        "fresh_generation_authorized": supported,
        "station_schema_revision_authorized": False,
        "confirmation_authorized": False,
        "production_authorized": False,
    }
    feature_target = {
        "schema_version": "a13m1-feature-target-1",
        "coefficient_id": manifest["coefficient_id"],
        "variance_floor_c2": floor_value,
        "feature_names": names,
        "rows": [
            {
                "point_id": row["point_id"],
                "role": row["role"],
                "regime": row["regime"],
                "features": row["features"].tolist(),
                "monthly_residual_variance_c2": row["variances"].tolist(),
                "coefficients": row["coefficients"].tolist(),
                "target_covariance_sha256": canon(row["target"].tolist()),
            }
            for row in rows
        ],
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    evidence = {
        "schema_version": "a13m1-evidence-1",
        "selected_ridge_alpha": selected_alpha,
        "candidate_fit_cross_validation_mean_variance_rmse_c2": cross_validation,
        "candidate_fit_hash_half_counts": {str(key): len(value) for key, value in halves.items()},
        "hash_half_prediction_disagreement_c2": describe(disagreement),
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
        print(canon(manifest))
        return
    if not arguments.source_commit or arguments.execute == arguments.replay:
        parser.error("choose execute or replay with source commit")
    source_identity = source(arguments.source_commit)
    runtime = {
        "python": platform.python_version(),
        "numpy": np.__version__,
        "system": platform.system(),
        "machine": platform.machine(),
    }
    if runtime != manifest["runtime"]:
        raise Error(f"runtime drift: {runtime}")
    preflight, feature_target, evidence, decision = analyze(manifest)
    outputs = {
        "calendar-missingness-preflight-v1.json": preflight,
        "feature-target-v1.json": feature_target,
        "predictability-evidence-v1.json": evidence,
        "predictability-decision-v1.json": decision,
    }
    for name, value in outputs.items():
        write(HERE / name, value)
    write(
        HERE / "execution-receipt-v1.json",
        {
            "schema_version": "a13m1-execution-receipt-1",
            "mode": "replay" if arguments.replay else "execute",
            **source_identity,
            "runtime": runtime,
            "inputs": {name: sha(path) for name, path in DEPS.items()},
            "outputs": {name: sha(HERE / name) for name in outputs},
            "development_target_series_accessed": False,
            "confirmation_target_series_accessed": False,
        },
    )


if __name__ == "__main__":
    main()
