#!/usr/bin/env python3
"""Execute the A13M0 cyclic-state held-out predictability audit."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import os
import platform
import re
import subprocess
import sys
from collections import Counter, defaultdict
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
A17 = ROOT / "docs/work-packages/20261208-a11e17-observed-monthly-coherence/artifacts"
A16 = ROOT / "docs/work-packages/20261208-a11e16-regime-loading-transfer/artifacts"
DEPS = {
    "a11e17_analyzer": A17 / "analyze.py",
    "a11e17_manifest": A17 / "execution-manifest-v1.json",
    "a11e16_decision": A16 / "transfer-decision-v1.json",
    "a11e17_decision": A17 / "coherence-decision-v1.json",
}
TRIU4 = np.triu_indices(4)
TRIU12 = np.triu_indices(12, 1)
POINT = re.compile(r"^p([+-]\d{4})_([+-]\d{5})$")
WEIGHTS = np.asarray([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31], dtype=np.float64)
WEIGHTS /= np.sum(WEIGHTS)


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


def cyclic_basis() -> np.ndarray:
    angle = 2.0 * np.pi * (np.arange(12, dtype=np.float64) + 0.5) / 12.0
    raw = np.column_stack((np.cos(angle), np.sin(angle), np.cos(2.0 * angle), np.sin(2.0 * angle)))
    centered = raw - np.ones((12, 1), dtype=np.float64) @ (WEIGHTS @ raw)[None, :]
    basis, triangular = np.linalg.qr(centered, mode="reduced")
    signs = np.sign(np.diag(triangular))
    signs[signs == 0.0] = 1.0
    basis *= signs[None, :]
    if basis.shape != (12, 4) or not np.allclose(WEIGHTS @ basis, 0.0, atol=1e-14):
        raise Error("cyclic basis construction failed")
    return basis


def psd_rank(matrix: Any, rank: int | None = None) -> np.ndarray:
    value = np.asarray(matrix, dtype=np.float64)
    if value.ndim != 2 or value.shape[0] != value.shape[1] or not np.isfinite(value).all():
        raise Error("PSD projection requires one finite square matrix")
    value = (value + value.T) / 2.0
    eigenvalues, eigenvectors = np.linalg.eigh(value)
    eigenvalues = np.maximum(eigenvalues, 0.0)
    if rank is not None:
        if rank < 1 or rank > value.shape[0]:
            raise Error("invalid PSD rank")
        eigenvalues[:-rank] = 0.0
    projected = (eigenvectors * eigenvalues[None, :]) @ eigenvectors.T
    return (projected + projected.T) / 2.0


def pack(matrix: Any) -> np.ndarray:
    value = np.asarray(matrix, dtype=np.float64)
    if value.shape != (4, 4):
        raise Error("latent covariance must be four by four")
    return value[TRIU4]


def unpack(values: Any) -> np.ndarray:
    packed = np.asarray(values, dtype=np.float64)
    if packed.shape != (10,) or not np.isfinite(packed).all():
        raise Error("latent covariance vector must have ten finite values")
    matrix = np.zeros((4, 4), dtype=np.float64)
    matrix[TRIU4] = packed
    matrix[(TRIU4[1], TRIU4[0])] = packed
    return matrix


def covariance_target(record: dict[str, Any], basis: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    tmean = np.asarray(record["tmean"], dtype=np.float64)
    temp_sd = np.asarray(record["texture"]["temp_sd"], dtype=np.float64)
    observed_days = np.asarray(record["observed_days"], dtype=np.float64)
    if (
        tmean.shape != (30, 12)
        or temp_sd.shape != (30, 12)
        or observed_days.shape != (30, 12)
        or not np.isfinite(tmean).all()
        or not np.isfinite(temp_sd).all()
        or not np.isfinite(observed_days).all()
        or np.any(observed_days <= 0.0)
    ):
        raise Error("invalid fit-period temperature object")
    covariance = np.cov(tmean, rowvar=False, ddof=1)
    sampling = np.mean(np.square(temp_sd) / observed_days, axis=0)
    target = psd_rank(covariance - np.diag(sampling))
    latent = psd_rank(basis.T @ target @ basis, rank=2)
    return target, pack(latent)


def parse_point(point_id: str) -> tuple[float, float]:
    match = POINT.fullmatch(point_id)
    if match is None:
        raise Error(f"non-grid fit point: {point_id}")
    return int(match.group(1)) / 100.0, int(match.group(2)) / 100.0


def feature_names(regimes: list[str]) -> list[str]:
    names = ["latitude_degrees_north", "longitude_degrees_east"]
    for field in ("tmean_c", "temp_sd_c", "temp_phi"):
        names.append(f"{field}_annual")
        names.extend(f"{field}_cyclic_{index}" for index in range(1, 5))
    names.extend(f"regime_{regime}" for regime in regimes)
    return names


def feature_vector(record: dict[str, Any], basis: np.ndarray, regimes: list[str]) -> np.ndarray:
    latitude, longitude = parse_point(record["point_id"])
    vectors = (
        np.mean(np.asarray(record["tmean"], dtype=np.float64), axis=0),
        np.mean(np.asarray(record["texture"]["temp_sd"], dtype=np.float64), axis=0),
        np.mean(np.asarray(record["texture"]["temp_phi"], dtype=np.float64), axis=0),
    )
    features: list[float] = [latitude, longitude]
    for vector in vectors:
        if vector.shape != (12,) or not np.isfinite(vector).all():
            raise Error("invalid station-compatible monthly predictor")
        features.append(float(WEIGHTS @ vector))
        features.extend(float(value) for value in basis.T @ vector)
    features.extend(1.0 if record["regime"] == regime else 0.0 for regime in regimes)
    result = np.asarray(features, dtype=np.float64)
    if result.shape != (2 + 15 + len(regimes),) or not np.isfinite(result).all():
        raise Error("feature vector shape or finiteness failed")
    return result


def reconstruct(values: Any, basis: np.ndarray) -> np.ndarray:
    latent = psd_rank(unpack(values), rank=2)
    return basis @ latent @ basis.T


def covariance_rmse(left: Any, right: Any) -> float:
    x = np.asarray(left, dtype=np.float64)
    y = np.asarray(right, dtype=np.float64)
    if x.shape != (12, 12) or y.shape != (12, 12):
        raise Error("covariance RMSE requires two twelve by twelve matrices")
    return float(np.sqrt(np.mean(np.square(x - y))))


def metrics(predicted: Any, target: Any) -> dict[str, float]:
    prediction = np.asarray(predicted, dtype=np.float64)
    truth = np.asarray(target, dtype=np.float64)
    return {
        "covariance_rmse_c2": covariance_rmse(prediction, truth),
        "diagonal_mae_c2": float(np.mean(np.abs(np.diag(prediction) - np.diag(truth)))),
        "off_diagonal_rmse_c2": float(np.sqrt(np.mean(np.square((prediction - truth)[TRIU12])))),
    }


def describe(values: Any) -> dict[str, float]:
    array = np.asarray(values, dtype=np.float64)
    if array.ndim != 1 or array.size == 0 or not np.isfinite(array).all():
        raise Error("summary input must be finite and nonempty")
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


def ridge_predict(train_x: Any, train_y: Any, test_x: Any, alpha: float) -> np.ndarray:
    x = np.asarray(train_x, dtype=np.float64)
    y = np.asarray(train_y, dtype=np.float64)
    test = np.asarray(test_x, dtype=np.float64)
    if x.ndim != 2 or y.shape != (x.shape[0], 10) or test.ndim != 2 or test.shape[1] != x.shape[1]:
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


def choose_alpha(rows: list[dict[str, Any]], manifest: dict[str, Any], basis: np.ndarray) -> tuple[float, dict[str, float]]:
    count = manifest["ridge"]["folds"]
    scores: dict[str, float] = {}
    for alpha in manifest["ridge"]["alphas"]:
        errors: list[float] = []
        for held in range(count):
            train = [row for row in rows if fold(row["point_id"], count) != held]
            test = [row for row in rows if fold(row["point_id"], count) == held]
            if not train or not test:
                raise Error("empty ridge fold")
            predictions = ridge_predict(
                [row["features"] for row in train],
                [row["coefficients"] for row in train],
                [row["features"] for row in test],
                float(alpha),
            )
            errors.extend(
                covariance_rmse(reconstruct(prediction, basis), row["target"])
                for prediction, row in zip(predictions, test)
            )
        scores[str(alpha)] = float(np.mean(errors))
    selected = min((float(value) for value in manifest["ridge"]["alphas"]), key=lambda value: (scores[str(value)], -value))
    return selected, scores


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
        ROOT / "docs/specifications/SPEC-A13-CYCLIC-STATE-PREDICTABILITY.md",
        ROOT / "docs/exec-plans/20261209-a13-transferable-cyclic-state.md",
    )
    for path in required:
        relative = path.relative_to(ROOT).as_posix()
        if subprocess.check_output(["git", "show", f"{commit}:{relative}"], cwd=ROOT) != path.read_bytes():
            raise Error(f"working source differs: {relative}")
    tree = subprocess.check_output(["git", "rev-parse", f"{commit}^{{tree}}"], cwd=ROOT, text=True).strip()
    return {"source_commit": commit, "source_tree": tree}


def validate(manifest: dict[str, Any]) -> None:
    a16 = json.loads(DEPS["a11e16_decision"].read_text())
    a17 = json.loads(DEPS["a11e17_decision"].read_text())
    if (
        manifest.get("schema_version") != 1
        or manifest.get("execution_id") != "a13m0-cyclic-state-predictability-v1"
        or manifest.get("confirmation_target_access") is not False
        or manifest.get("expected")
        != {
            "candidate_fit_objects": 1200,
            "fit_validation_objects": 240,
            "objects_per_candidate_regime": 200,
            "objects_per_validation_regime": 40,
            "regimes": 6,
            "months": 12,
            "basis_dimensions": 4,
            "latent_rank": 2,
        }
        or a16.get("disposition") != "LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN"
        or a17.get("disposition") != "COHERENCE_PENALTY_RESAMPLING_ROBUST"
    ):
        raise Error("manifest or predecessor authority invalid")
    for name, path in DEPS.items():
        if sha(path) != manifest["dependencies"][name]:
            raise Error(f"dependency drift: {name}")


def load_fit_only(manifest: dict[str, Any]) -> tuple[list[dict[str, Any]], dict[str, Any]]:
    a17 = load("a13m0_a17", DEPS["a11e17_analyzer"])
    predecessor_manifest = json.loads(DEPS["a11e17_manifest"].read_text())
    a17.validate(predecessor_manifest)
    prediction = a17.load("a13m0_a2", a17.A2 / "execute.py")
    prediction.validate_manifest(json.loads((a17.A2 / "execution-manifest-v1.json").read_text()))
    base = prediction.ensure_base_loaded()
    rows, preflight = base.load_fit_corpus()
    roles = Counter(row["role"] for row in rows)
    regimes = Counter((row["role"], row["regime"]) for row in rows)
    expected = manifest["expected"]
    if roles != {
        "candidate_fit": expected["candidate_fit_objects"],
        "fit_validation": expected["fit_validation_objects"],
    }:
        raise Error("fit role count differs")
    if len(regimes) != 12 or any(
        count
        != (
            expected["objects_per_candidate_regime"]
            if role == "candidate_fit"
            else expected["objects_per_validation_regime"]
        )
        for (role, _), count in regimes.items()
    ):
        raise Error("fit regime count differs")
    return rows, {
        "schema_version": "a13m0-calendar-preflight-1",
        "calendar_profile": "daymet_official_365_v1",
        "fit": preflight,
        "fit_period": {"start": "1980-01-01", "end_inclusive": "2009-12-31"},
        "roles": dict(sorted(roles.items())),
        "regime_counts": {f"{role}:{regime}": count for (role, regime), count in sorted(regimes.items())},
        "eligibility": "required-field mask then complete month/year aggregation",
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }


def prepare(rows: list[dict[str, Any]], basis: np.ndarray) -> tuple[list[dict[str, Any]], list[str], list[str]]:
    regimes = sorted({row["regime"] for row in rows})
    names = feature_names(regimes)
    prepared: list[dict[str, Any]] = []
    for row in sorted(rows, key=lambda value: value["point_id"]):
        target, coefficients = covariance_target(row, basis)
        prepared.append(
            {
                "point_id": row["point_id"],
                "role": row["role"],
                "regime": row["regime"],
                "features": feature_vector(row, basis, regimes),
                "coefficients": coefficients,
                "target": target,
            }
        )
    return prepared, names, regimes


def estimator_summary(rows: list[dict[str, Any]], estimator: str) -> dict[str, Any]:
    keys = ("covariance_rmse_c2", "diagonal_mae_c2", "off_diagonal_rmse_c2")
    return {key: describe([row["estimators"][estimator][key] for row in rows]) for key in keys}


def analyze(manifest: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], dict[str, Any]]:
    observed, preflight = load_fit_only(manifest)
    basis = cyclic_basis()
    rows, names, regimes = prepare(observed, basis)
    candidate = [row for row in rows if row["role"] == "candidate_fit"]
    validation = [row for row in rows if row["role"] == "fit_validation"]
    selected_alpha, cross_validation = choose_alpha(candidate, manifest, basis)
    x = np.stack([row["features"] for row in candidate])
    y = np.stack([row["coefficients"] for row in candidate])
    validation_x = np.stack([row["features"] for row in validation])
    ridge = ridge_predict(x, y, validation_x, selected_alpha)
    global_median = np.median(y, axis=0)
    regime_medians = {
        regime: np.median(np.stack([row["coefficients"] for row in candidate if row["regime"] == regime]), axis=0)
        for regime in regimes
    }
    zero = np.zeros((12, 12), dtype=np.float64)
    evidence_rows: list[dict[str, Any]] = []
    for prediction, row in zip(ridge, validation):
        predictions = {
            "zero": zero,
            "oracle_rank2_cyclic": reconstruct(row["coefficients"], basis),
            "global_median": reconstruct(global_median, basis),
            "regime_median": reconstruct(regime_medians[row["regime"]], basis),
            "covariate_ridge": reconstruct(prediction, basis),
        }
        evidence_rows.append(
            {
                "point_id": row["point_id"],
                "regime": row["regime"],
                "estimators": {name: metrics(value, row["target"]) for name, value in predictions.items()},
                "ridge_latent_covariance_sha256": canon(psd_rank(unpack(prediction), rank=2).tolist()),
            }
        )
    summaries = {
        estimator: estimator_summary(evidence_rows, estimator)
        for estimator in ("zero", "oracle_rank2_cyclic", "global_median", "regime_median", "covariate_ridge")
    }
    halves = {half: [row for row in candidate if (hashlib.sha256(row["point_id"].encode()).digest()[0] & 1) == half] for half in (0, 1)}
    half_predictions = {
        half: ridge_predict(
            [row["features"] for row in train],
            [row["coefficients"] for row in train],
            validation_x,
            selected_alpha,
        )
        for half, train in halves.items()
    }
    disagreement = [
        covariance_rmse(reconstruct(left, basis), reconstruct(right, basis))
        for left, right in zip(half_predictions[0], half_predictions[1])
    ]
    ridge_error = summaries["covariate_ridge"]["covariance_rmse_c2"]
    regime_error = summaries["regime_median"]["covariance_rmse_c2"]
    zero_error = summaries["zero"]["covariance_rmse_c2"]
    oracle_error = summaries["oracle_rank2_cyclic"]["covariance_rmse_c2"]
    regime_comparison: dict[str, Any] = {}
    for regime in regimes:
        selected = [row for row in evidence_rows if row["regime"] == regime]
        ridge_median = float(np.median([row["estimators"]["covariate_ridge"]["covariance_rmse_c2"] for row in selected]))
        baseline_median = float(np.median([row["estimators"]["regime_median"]["covariance_rmse_c2"] for row in selected]))
        regime_comparison[regime] = {
            "covariate_ridge_median_rmse_c2": ridge_median,
            "regime_median_rmse_c2": baseline_median,
            "ratio": ridge_median / max(baseline_median, 1e-12),
            "improves": ridge_median < baseline_median,
        }
    improvement_count = sum(value["improves"] for value in regime_comparison.values())
    gates = {
        "rank2_representation": oracle_error["median"] / max(zero_error["median"], 1e-12)
        <= manifest["gate"]["representation_median_rmse_ratio_max"],
        "ridge_median_vs_regime": ridge_error["median"] / max(regime_error["median"], 1e-12)
        <= manifest["gate"]["ridge_vs_regime_median_rmse_ratio_max"],
        "ridge_mean_vs_regime": ridge_error["mean"] / max(regime_error["mean"], 1e-12)
        <= manifest["gate"]["ridge_vs_regime_mean_rmse_ratio_max"],
        "regime_improvement_count": improvement_count >= manifest["gate"]["regime_improvement_min"],
        "hash_half_stability": float(np.median(disagreement)) / max(ridge_error["median"], 1e-12)
        <= manifest["gate"]["hash_half_disagreement_over_error_max"],
    }
    supported = all(gates.values())
    disposition = "CYCLIC_STATE_PREDICTABILITY_SUPPORTED" if supported else "CYCLIC_STATE_PREDICTABILITY_NOT_SUPPORTED"
    decision = {
        "schema_version": "a13m0-decision-1",
        "terminal": "EXECUTED-COMPLETE",
        "disposition": disposition,
        "selected_ridge_alpha": selected_alpha,
        "representation_median_rmse_ratio": oracle_error["median"] / max(zero_error["median"], 1e-12),
        "ridge_vs_regime_median_rmse_ratio": ridge_error["median"] / max(regime_error["median"], 1e-12),
        "ridge_vs_regime_mean_rmse_ratio": ridge_error["mean"] / max(regime_error["mean"], 1e-12),
        "regimes_improved": improvement_count,
        "hash_half_disagreement_over_error": float(np.median(disagreement)) / max(ridge_error["median"], 1e-12),
        "gates": gates,
        "fresh_generation_authorized": supported,
        "station_schema_revision_authorized": False,
        "confirmation_authorized": False,
        "production_authorized": False,
    }
    feature_target = {
        "schema_version": "a13m0-feature-target-1",
        "basis_id": manifest["basis_id"],
        "basis": basis.tolist(),
        "day_weights": WEIGHTS.tolist(),
        "feature_id": manifest["feature_id"],
        "feature_names": names,
        "rows": [
            {
                "point_id": row["point_id"],
                "role": row["role"],
                "regime": row["regime"],
                "features": row["features"].tolist(),
                "rank2_latent_covariance": unpack(row["coefficients"]).tolist(),
                "target_covariance_sha256": canon(row["target"].tolist()),
            }
            for row in rows
        ],
        "development_target_series_accessed": False,
        "confirmation_target_series_accessed": False,
    }
    evidence = {
        "schema_version": "a13m0-evidence-1",
        "selected_ridge_alpha": selected_alpha,
        "candidate_fit_cross_validation_mean_rmse_c2": cross_validation,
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
            "schema_version": "a13m0-execution-receipt-1",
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
