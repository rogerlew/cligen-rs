#!/usr/bin/env python3
"""Execute the A11E17 observed monthly-coherence diagnostic."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import os
import platform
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
A1 = ROOT / "docs/work-packages/20260825-a11e1-observed-strategy-comparison/artifacts/execute.py"
A2 = ROOT / "docs/work-packages/20260825-a11e2-nearest-candidate-forcing/artifacts"
A9 = ROOT / "docs/work-packages/20260910-a11e9-thermal-mean-regression-attribution/artifacts/execute.py"
A14 = ROOT / "docs/work-packages/20260910-a11e14-ar1-parameter-transfer/artifacts"
A15 = ROOT / "docs/work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/artifacts"
A16 = ROOT / "docs/work-packages/20261208-a11e16-regime-loading-transfer/artifacts"
DEPS = {
    "a11e1_executor": A1,
    "a11e2_executor": A2 / "execute.py",
    "a11e2_manifest": A2 / "execution-manifest-v1.json",
    "a11e14_analyzer": A14 / "analyze.py",
    "a11e14_manifest": A14 / "execution-manifest-v1.json",
    "a11e15_bundle": A15 / "replay-input-bundle-v1.json",
    "a11e15_decision": A15 / "development-decision-v1.json",
    "a11e15_evidence": A15 / "development-evidence-v1.json",
    "a11e15_executor": A15 / "execute.py",
    "a11e16_loading_fit": A16 / "loading-fit-v1.json",
    "a11e16_evidence": A16 / "transfer-evidence-v1.json",
    "a11e16_decision": A16 / "transfer-decision-v1.json",
    "a11e9_executor": A9,
}
TRIU = np.triu_indices(12, 1)


class Error(RuntimeError):
    """The frozen diagnostic contract was violated."""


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


def safe_corr(left: Any, right: Any) -> float:
    x = np.asarray(left, dtype=np.float64)
    y = np.asarray(right, dtype=np.float64)
    if x.shape != y.shape or x.ndim != 1 or x.size < 2:
        raise Error("correlation vectors must be equal one-dimensional arrays")
    if float(np.std(x)) == 0.0 or float(np.std(y)) == 0.0:
        return 0.0
    result = float(np.corrcoef(x, y)[0, 1])
    if not math.isfinite(result):
        raise Error("nonfinite correlation")
    return result


def corr_matrix(values: Any) -> np.ndarray:
    matrix = np.asarray(values, dtype=np.float64)
    if matrix.ndim != 2 or matrix.shape[1] != 12 or matrix.shape[0] < 3 or not np.isfinite(matrix).all():
        raise Error("monthly temperature input must be finite N by 12")
    result = np.eye(12, dtype=np.float64)
    variable = np.flatnonzero(np.std(matrix, axis=0) != 0.0)
    if variable.size > 1:
        block = np.asarray(np.corrcoef(matrix[:, variable], rowvar=False), dtype=np.float64)
        result[np.ix_(variable, variable)] = block
    if not np.isfinite(result).all():
        raise Error("nonfinite correlation matrix")
    return result


def corr_vector(values: Any) -> np.ndarray:
    return corr_matrix(values)[TRIU]


def rmse(left: Any, right: Any) -> float:
    x = np.asarray(left, dtype=np.float64)
    y = np.asarray(right, dtype=np.float64)
    if x.shape != (66,) or y.shape != (66,):
        raise Error("coherence RMSE requires 66-element vectors")
    return float(np.sqrt(np.mean(np.square(x - y))))


def describe(values: Any) -> dict[str, float]:
    array = np.asarray(values, dtype=np.float64)
    if array.ndim != 1 or not array.size or not np.isfinite(array).all():
        raise Error("distribution must be finite and nonempty")
    points = np.quantile(array, [0.025, 0.05, 0.25, 0.5, 0.75, 0.95, 0.975])
    return {
        "minimum": float(np.min(array)),
        "q025": float(points[0]),
        "q05": float(points[1]),
        "q25": float(points[2]),
        "median": float(points[3]),
        "q75": float(points[4]),
        "q95": float(points[5]),
        "q975": float(points[6]),
        "maximum": float(np.max(array)),
        "mean": float(np.mean(array)),
    }


def lag_means(matrix: Any) -> dict[str, float]:
    value = np.asarray(matrix, dtype=np.float64)
    if value.shape != (12, 12) or not np.isfinite(value).all():
        raise Error("lag means require a finite 12 by 12 matrix")
    grouped: dict[int, list[float]] = defaultdict(list)
    for left, right in zip(*TRIU):
        separation = min(int(right - left), 12 - int(right - left))
        grouped[separation].append(float(value[left, right]))
    if {key: len(rows) for key, rows in grouped.items()} != {1: 12, 2: 12, 3: 12, 4: 12, 5: 12, 6: 6}:
        raise Error("circular lag partition is incomplete")
    return {str(key): float(np.mean(grouped[key])) for key in range(1, 7)}


def coherence(values: Any) -> dict[str, Any]:
    matrix = corr_matrix(values)
    vector = matrix[TRIU]
    eigenvalues = np.linalg.eigvalsh((matrix + matrix.T) / 2.0)
    return {
        "mean_off_diagonal": float(np.mean(vector)),
        "median_off_diagonal": float(np.median(vector)),
        "leading_correlation_eigen_fraction": float(eigenvalues[-1] / 12.0),
        "circular_lag_mean": lag_means(matrix),
        "correlation_vector": vector.tolist(),
    }


def rankdata(values: Any) -> np.ndarray:
    array = np.asarray(values, dtype=np.float64)
    order = np.argsort(array, kind="mergesort")
    ranks = np.empty(array.size, dtype=np.float64)
    start = 0
    while start < array.size:
        end = start + 1
        while end < array.size and array[order[end]] == array[order[start]]:
            end += 1
        ranks[order[start:end]] = (start + end - 1) / 2.0 + 1.0
        start = end
    return ranks


def spearman(left: Any, right: Any) -> float:
    return safe_corr(rankdata(left), rankdata(right))


def moving_block_indices(years: int, block: int, rng: np.random.Generator) -> np.ndarray:
    if years < 3 or block < 1 or block > years:
        raise Error("invalid moving-block dimensions")
    starts = rng.integers(0, years, size=math.ceil(years / block))
    return np.concatenate([(start + np.arange(block)) % years for start in starts])[:years]


def classify_ratio(values: Any, boundary: float) -> str:
    summary = describe(values)
    if summary["q025"] > boundary:
        return "COHERENCE_PENALTY_RESAMPLING_ROBUST"
    if summary["q975"] < boundary:
        return "COHERENCE_GAIN_RESAMPLING_ROBUST"
    return "COHERENCE_RANKING_PROXY_SENSITIVE"


def validate(manifest: dict[str, Any]) -> None:
    expected = manifest.get("expected", {})
    resampling = manifest.get("resampling", {})
    if (
        manifest.get("schema_version") != 1
        or manifest.get("execution_id") != "a11e17-observed-monthly-coherence-v1"
        or manifest.get("coherence_id") != "off_diagonal_monthly_temperature_pearson_v1"
        or expected
        != {
            "candidate_fit_objects": 1200,
            "candidate_fit_half_histories": 2400,
            "fit_validation_objects": 240,
            "fit_validation_half_histories": 480,
            "development_objects": 20,
            "fit_years": 30,
            "development_years": 16,
            "month_pairs": 66,
            "downstream_rows": 640,
        }
        or resampling
        != {
            "algorithm": "numpy_philox_circular_moving_block_v1",
            "block_years": 5,
            "replicates": 1000,
            "seed_domain": "cligen-rs/a11e17/development-proxy-v1\\0",
            "ratio_boundary": 1.0,
        }
        or manifest.get("confirmation_target_access") is not False
    ):
        raise Error("manifest identity differs")
    if set(manifest.get("dependencies", {})) != set(DEPS):
        raise Error("dependency set differs")
    for name, path in DEPS.items():
        if sha(path) != manifest["dependencies"][name]:
            raise Error(f"dependency drift: {name}")


def source(commit: str) -> dict[str, str]:
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    remote = subprocess.check_output(["git", "rev-parse", "origin/main"], cwd=ROOT, text=True).strip()
    if len(commit) != 40 or commit != head or commit != remote:
        raise Error("source is not exact published main")
    required = (
        Path(__file__),
        HERE / "test_analyze.py",
        MANIFEST,
        HERE.parent / "package.md",
        ROOT / "docs/specifications/SPEC-A11-OBSERVED-MONTHLY-COHERENCE.md",
        ROOT / "docs/exec-plans/20261208-a11e17-observed-monthly-coherence.md",
    )
    for path in required:
        relative = path.relative_to(ROOT).as_posix()
        published = subprocess.check_output(["git", "show", f"{commit}:{relative}"], cwd=ROOT)
        if published != path.read_bytes():
            raise Error(f"working source differs: {relative}")
    tree = subprocess.check_output(["git", "rev-parse", f"{commit}^{{tree}}"], cwd=ROOT, text=True).strip()
    return {"source_commit": commit, "source_tree": tree}


def load_observed(manifest: dict[str, Any]) -> tuple[list[dict[str, Any]], list[dict[str, Any]], dict[str, Any]]:
    prediction = load("a11e17_a2", A2 / "execute.py")
    prediction_manifest = prediction.validate_manifest(json.loads((A2 / "execution-manifest-v1.json").read_text()))
    _, development_rows, _ = prediction.verify_inputs(prediction_manifest)
    base = prediction.ensure_base_loaded()
    fit, fit_preflight = base.load_fit_corpus()
    development, development_preflight = base.load_development(development_rows)
    roles = Counter(row["role"] for row in fit)
    regimes = Counter((row["role"], row["regime"]) for row in fit)
    expected = manifest["expected"]
    if roles != {"candidate_fit": expected["candidate_fit_objects"], "fit_validation": expected["fit_validation_objects"]}:
        raise Error("fit role count differs")
    if any(value != (200 if role == "candidate_fit" else 40) for (role, _), value in regimes.items()) or len(regimes) != 12:
        raise Error("fit regime count differs")
    if len(development) != expected["development_objects"]:
        raise Error("development count differs")
    preflight = {
        "schema_version": "a11e17-calendar-preflight-1",
        "calendar_profile": "daymet_official_365_v1",
        "fit": fit_preflight,
        "development": development_preflight,
        "fit_period": {"start": "1980-01-01", "end_inclusive": "2009-12-31"},
        "development_period": {"start": "2010-01-01", "end_inclusive": "2025-12-31"},
        "eligibility": "required-field mask then complete month/year aggregation",
        "confirmation_target_series_accessed": False,
    }
    return fit, development, preflight


def object_evidence(record: dict[str, Any]) -> dict[str, Any]:
    values = np.asarray(record["tmean"], dtype=np.float64)
    summary = coherence(values)
    split = values.shape[0] // 2
    early = corr_vector(values[:split])
    late = corr_vector(values[split:])
    return {
        "point_id": record["point_id"],
        "role": record["role"],
        "regime": record["regime"],
        "years": int(values.shape[0]),
        "mean_off_diagonal": summary["mean_off_diagonal"],
        "median_off_diagonal": summary["median_off_diagonal"],
        "leading_correlation_eigen_fraction": summary["leading_correlation_eigen_fraction"],
        "circular_lag_mean": summary["circular_lag_mean"],
        "split_half_correlation_rmse": rmse(early, late),
        "correlation_vector": summary["correlation_vector"],
    }


def group_summary(rows: list[dict[str, Any]]) -> dict[str, Any]:
    return {
        "object_count": len(rows),
        "pooled_off_diagonal_correlation": describe([value for row in rows for value in row["correlation_vector"]]),
        "object_mean_off_diagonal": describe([row["mean_off_diagonal"] for row in rows]),
        "object_median_off_diagonal": describe([row["median_off_diagonal"] for row in rows]),
        "leading_correlation_eigen_fraction": describe([row["leading_correlation_eigen_fraction"] for row in rows]),
        "split_half_correlation_rmse": describe([row["split_half_correlation_rmse"] for row in rows]),
        "circular_lag_mean": {
            str(lag): describe([row["circular_lag_mean"][str(lag)] for row in rows]) for lag in range(1, 7)
        },
    }


def history_evidence(point_id: str, role: str, regime: str, values: Any) -> dict[str, Any]:
    summary = coherence(values)
    return {
        "point_id": point_id,
        "role": role,
        "regime": regime,
        "years": int(np.asarray(values).shape[0]),
        "mean_off_diagonal": summary["mean_off_diagonal"],
        "median_off_diagonal": summary["median_off_diagonal"],
        "leading_correlation_eigen_fraction": summary["leading_correlation_eigen_fraction"],
        "circular_lag_mean": summary["circular_lag_mean"],
        "correlation_vector": summary["correlation_vector"],
    }


def history_group_summary(rows: list[dict[str, Any]]) -> dict[str, Any]:
    output = group_summary([{**row, "split_half_correlation_rmse": 0.0} for row in rows])
    del output["split_half_correlation_rmse"]
    return output


def percentile(value: float, reference: Any) -> float:
    array = np.asarray(reference, dtype=np.float64)
    return float(100.0 * (np.sum(array < value) + 0.5 * np.sum(array == value)) / array.size)


def observed_distribution(fit: list[dict[str, Any]], development: list[dict[str, Any]]) -> dict[str, Any]:
    rows = [object_evidence(record) for record in [*fit, *development]]
    by_role = {role: group_summary([row for row in rows if row["role"] == role]) for role in sorted({row["role"] for row in rows})}
    by_role_regime = {
        role: {
            regime: group_summary([row for row in rows if row["role"] == role and row["regime"] == regime])
            for regime in sorted({row["regime"] for row in rows if row["role"] == role})
        }
        for role in sorted({row["role"] for row in rows})
    }
    halves = []
    for record in fit:
        values = np.asarray(record["tmean"], dtype=np.float64)
        for half, subset in (("early", values[:15]), ("late", values[15:])):
            halves.append(
                history_evidence(
                    f"{record['point_id']}/{half}", record["role"], record["regime"], subset
                )
            )
    expected_halves = {"candidate_fit": 2400, "fit_validation": 480}
    if Counter(row["role"] for row in halves) != expected_halves:
        raise Error("record-length-matched history count differs")
    half_by_role = {
        role: history_group_summary([row for row in halves if row["role"] == role]) for role in sorted(expected_halves)
    }
    half_by_role_regime = {
        role: {
            regime: history_group_summary(
                [row for row in halves if row["role"] == role and row["regime"] == regime]
            )
            for regime in sorted({row["regime"] for row in halves if row["role"] == role})
        }
        for role in sorted(expected_halves)
    }
    candidate = [row for row in halves if row["role"] == "candidate_fit"]
    station_context = []
    for row in [value for value in rows if value["role"] == "development"]:
        regime = [value for value in candidate if value["regime"] == row["regime"]]
        regime_center = np.median(np.asarray([value["correlation_vector"] for value in regime]), axis=0)
        distances = [rmse(value["correlation_vector"], regime_center) for value in regime]
        distance = rmse(row["correlation_vector"], regime_center)
        station_context.append(
            {
                "station_id": row["point_id"],
                "regime": row["regime"],
                "mean_off_diagonal": row["mean_off_diagonal"],
                "mean_off_diagonal_regime_percentile": percentile(
                    row["mean_off_diagonal"], [value["mean_off_diagonal"] for value in regime]
                ),
                "leading_correlation_eigen_fraction": row["leading_correlation_eigen_fraction"],
                "leading_eigen_fraction_regime_percentile": percentile(
                    row["leading_correlation_eigen_fraction"],
                    [value["leading_correlation_eigen_fraction"] for value in regime],
                ),
                "correlation_rmse_to_candidate_regime_median": distance,
                "record_length_matched_regime_distance_percentile": percentile(distance, distances),
                "split_half_correlation_rmse": row["split_half_correlation_rmse"],
            }
        )
    return {
        "schema_version": "a11e17-coherence-distribution-1",
        "coherence_definition": "66 off-diagonal Pearson correlations of annual monthly-mean temperature anomalies",
        "object_count": len(rows),
        "roles": by_role,
        "role_regimes": by_role_regime,
        "record_length_matched_15_year_halves": {
            "roles": half_by_role,
            "role_regimes": half_by_role_regime,
            "history_count": len(halves),
            "history_evidence_sha256": canon(halves),
        },
        "development_station_context": station_context,
        "object_evidence_sha256": canon(rows),
        "confirmation_target_series_accessed": False,
    }


def reconstructed_rows(manifest: dict[str, Any]) -> tuple[list[dict[str, Any]], dict[str, np.ndarray]]:
    bundle = json.loads((A15 / "replay-input-bundle-v1.json").read_text())
    a15_evidence = json.loads((A15 / "development-evidence-v1.json").read_text())
    a16_evidence = json.loads((A16 / "transfer-evidence-v1.json").read_text())
    loading_fit = json.loads((A16 / "loading-fit-v1.json").read_text())
    a15 = load("a11e17_a15", A15 / "execute.py")
    a9 = load("a11e17_a9", A9)
    key = lambda row: (row["station_id"], int(row["cohort_id"]), int(row["candidate_index"]))
    e15 = {key(row): row for row in a15_evidence["rows"]}
    e16 = {key(row): row for row in a16_evidence["rows"]}
    observed: dict[str, np.ndarray] = {}
    output = []
    maximum_metric_difference = 0.0
    for row in bundle["rows"]:
        identity = key(row)
        faithful = np.asarray(row["faithful_tmean"], dtype=np.float64)
        target = np.asarray(row["observed_tmean"], dtype=np.float64)
        station = row["station_id"]
        if station in observed and not np.array_equal(observed[station], target):
            raise Error("station observed target differs across streams")
        observed[station] = target
        states = a15.ar1(row["innovations"], row["phi"])
        q15 = a9.balanced_tenths(np.asarray(row["loading_c"], dtype=np.float64), states)
        q16 = a9.balanced_tenths(
            np.asarray(loading_fit["regime_loading_c"][row["regime"]], dtype=np.float64), states
        )
        vectors = {
            "observed": corr_vector(target),
            "faithful": corr_vector(faithful),
            "a11e15_target_fitted": corr_vector(faithful + q15 / 10.0),
            "a11e16_transferred": corr_vector(faithful + q16 / 10.0),
        }
        errors = {name: rmse(vector, vectors["observed"]) for name, vector in vectors.items() if name != "observed"}
        differences = (
            abs(errors["faithful"] - float(e15[identity]["faithful_metrics"]["temperature_cross_month_correlation_rmse"])),
            abs(errors["a11e15_target_fitted"] - float(e15[identity]["candidate_metrics"]["temperature_cross_month_correlation_rmse"])),
            abs(errors["faithful"] - float(e16[identity]["faithful_metrics"]["temperature_cross_month_correlation_rmse"])),
            abs(errors["a11e16_transferred"] - float(e16[identity]["candidate_metrics"]["temperature_cross_month_correlation_rmse"])),
        )
        maximum_metric_difference = max(maximum_metric_difference, *differences)
        output.append(
            {
                "station_id": station,
                "regime": row["regime"],
                "cohort_id": row["cohort_id"],
                "candidate_index": row["candidate_index"],
                "faithful_correlation": vectors["faithful"].tolist(),
                "a11e15_target_fitted_correlation": vectors["a11e15_target_fitted"].tolist(),
                "a11e16_transferred_correlation": vectors["a11e16_transferred"].tolist(),
                "errors": errors,
                "annual_dispersion_gain": float(
                    e16[identity]["faithful_metrics"]["annual_temperature_dispersion_error"]
                    - e16[identity]["candidate_metrics"]["annual_temperature_dispersion_error"]
                ),
                "coherence_penalty": float(errors["a11e16_transferred"] - errors["faithful"]),
            }
        )
    if len(output) != manifest["expected"]["downstream_rows"] or len(observed) != manifest["expected"]["development_objects"]:
        raise Error("reconstructed grid differs")
    if maximum_metric_difference > 1e-12:
        raise Error(f"reconstructed metric drift: {maximum_metric_difference}")
    return output, observed


def aggregate_lags(vectors: list[list[float]]) -> dict[str, Any]:
    matrices = []
    for vector in vectors:
        matrix = np.eye(12)
        matrix[TRIU] = vector
        matrix[(TRIU[1], TRIU[0])] = vector
        matrices.append(lag_means(matrix))
    return {str(lag): describe([row[str(lag)] for row in matrices]) for lag in range(1, 7)}


def seed_bytes(domain: str) -> bytes:
    if not domain.endswith("\\0"):
        raise Error("seed domain lacks terminator notation")
    return domain[:-2].encode() + b"\0"


def proxy_sensitivity(manifest: dict[str, Any], rows: list[dict[str, Any]], observed: dict[str, np.ndarray]) -> dict[str, Any]:
    settings = manifest["resampling"]
    replicates = settings["replicates"]
    block = settings["block_years"]
    domain = seed_bytes(settings["seed_domain"])
    boot_targets: dict[str, np.ndarray] = {}
    index_receipts = []
    station_proxy = {}
    for station, values in sorted(observed.items()):
        seed = int.from_bytes(hashlib.sha256(domain + station.encode()).digest()[:8], "big")
        rng = np.random.Generator(np.random.Philox(seed))
        full = corr_vector(values)
        targets = np.empty((replicates, 66), dtype=np.float64)
        indices = []
        for replicate in range(replicates):
            selected = moving_block_indices(values.shape[0], block, rng)
            indices.append(selected.tolist())
            targets[replicate] = corr_vector(values[selected])
        boot_targets[station] = targets
        station_proxy[station] = describe(np.sqrt(np.mean(np.square(targets - full), axis=1)))
        index_receipts.append({"station_id": station, "seed_u64": seed, "indices": indices})
    station_ids = [row["station_id"] for row in rows]
    generated = {
        "faithful": np.asarray([row["faithful_correlation"] for row in rows], dtype=np.float64),
        "a11e15_target_fitted": np.asarray(
            [row["a11e15_target_fitted_correlation"] for row in rows], dtype=np.float64
        ),
        "a11e16_transferred": np.asarray(
            [row["a11e16_transferred_correlation"] for row in rows], dtype=np.float64
        ),
    }
    medians = {name: np.empty(replicates, dtype=np.float64) for name in generated}
    for replicate in range(replicates):
        targets = np.asarray([boot_targets[station][replicate] for station in station_ids])
        for name, vectors in generated.items():
            errors = np.sqrt(np.mean(np.square(vectors - targets), axis=1))
            medians[name][replicate] = np.median(errors)
    ratios = {
        "a11e15_target_fitted_over_faithful": medians["a11e15_target_fitted"] / medians["faithful"],
        "a11e16_transferred_over_faithful": medians["a11e16_transferred"] / medians["faithful"],
    }
    unresampled = {
        name: float(np.median([row["errors"][name] for row in rows])) for name in generated
    }
    unresampled["a11e15_target_fitted_over_faithful"] = (
        unresampled["a11e15_target_fitted"] / unresampled["faithful"]
    )
    unresampled["a11e16_transferred_over_faithful"] = unresampled["a11e16_transferred"] / unresampled["faithful"]
    return {
        "resampling": settings,
        "bootstrap_index_sha256": canon(index_receipts),
        "station_target_correlation_rmse_from_full_history": station_proxy,
        "pooled_station_target_correlation_rmse_from_full_history": describe(
            [value for station in boot_targets for value in np.sqrt(np.mean(np.square(boot_targets[station] - corr_vector(observed[station])), axis=1))]
        ),
        "unresampled_median_errors_and_ratios": unresampled,
        "resampled_median_error": {name: describe(values) for name, values in medians.items()},
        "resampled_ratio": {
            name: {"distribution": describe(values), "values": values.tolist()} for name, values in ratios.items()
        },
        "a11e16_proxy_classification": classify_ratio(
            ratios["a11e16_transferred_over_faithful"], settings["ratio_boundary"]
        ),
        "a11e15_reference_classification": classify_ratio(
            ratios["a11e15_target_fitted_over_faithful"], settings["ratio_boundary"]
        ),
    }


def tradeoff(manifest: dict[str, Any], rows: list[dict[str, Any]]) -> dict[str, Any]:
    annual = np.asarray([row["annual_dispersion_gain"] for row in rows])
    penalty = np.asarray([row["coherence_penalty"] for row in rows])
    stations = sorted({row["station_id"] for row in rows})
    station_rows = []
    centered_annual = []
    centered_penalty = []
    within = []
    for station in stations:
        selected = [row for row in rows if row["station_id"] == station]
        x = np.asarray([row["annual_dispersion_gain"] for row in selected])
        y = np.asarray([row["coherence_penalty"] for row in selected])
        station_rows.append(
            {
                "station_id": station,
                "regime": selected[0]["regime"],
                "median_annual_dispersion_gain": float(np.median(x)),
                "median_coherence_penalty": float(np.median(y)),
                "within_station_spearman": spearman(x, y),
            }
        )
        centered_annual.extend((x - np.mean(x)).tolist())
        centered_penalty.extend((y - np.mean(y)).tolist())
        within.append(station_rows[-1]["within_station_spearman"])
    station_annual = np.asarray([row["median_annual_dispersion_gain"] for row in station_rows])
    station_penalty = np.asarray([row["median_coherence_penalty"] for row in station_rows])
    observed_rho = spearman(station_annual, station_penalty)
    domain = seed_bytes(manifest["resampling"]["seed_domain"])
    seed = int.from_bytes(hashlib.sha256(domain + b"tradeoff-station-bootstrap").digest()[:8], "big")
    rng = np.random.Generator(np.random.Philox(seed))
    bootstrap = []
    for _ in range(manifest["resampling"]["replicates"]):
        indices = rng.integers(0, len(stations), size=len(stations))
        bootstrap.append(spearman(station_annual[indices], station_penalty[indices]))
    interval = describe(bootstrap)
    association = "TRADEOFF_ASSOCIATION_UNRESOLVED"
    if interval["q025"] > 0.0:
        association = "POSITIVE_TRADEOFF_ASSOCIATION_RESOLVED"
    elif interval["q975"] < 0.0:
        association = "NEGATIVE_TRADEOFF_ASSOCIATION_RESOLVED"
    return {
        "definition": {
            "annual_dispersion_gain": "faithful error minus A11E16 error; positive is improvement",
            "coherence_penalty": "A11E16 error minus faithful error; positive is deterioration",
        },
        "all_streams": {"pearson": safe_corr(annual, penalty), "spearman": spearman(annual, penalty)},
        "within_station_centered_pearson": safe_corr(centered_annual, centered_penalty),
        "within_station_spearman_distribution": describe(within),
        "station_medians": station_rows,
        "station_median_spearman": observed_rho,
        "station_bootstrap_seed_u64": seed,
        "station_median_spearman_bootstrap": {"distribution": interval, "values": bootstrap},
        "association": association,
        "causal_or_unavoidable_tradeoff_claimed": False,
    }


def analyze(manifest: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], dict[str, Any]]:
    fit, development, preflight = load_observed(manifest)
    distribution = observed_distribution(fit, development)
    rows, observed = reconstructed_rows(manifest)
    sensitivity = proxy_sensitivity(manifest, rows, observed)
    sensitivity["generator_circular_lag_correlation"] = {
        "development_observed": aggregate_lags([corr_vector(observed[row["station_id"]]).tolist() for row in rows]),
        "faithful": aggregate_lags([row["faithful_correlation"] for row in rows]),
        "a11e15_target_fitted": aggregate_lags([row["a11e15_target_fitted_correlation"] for row in rows]),
        "a11e16_transferred": aggregate_lags([row["a11e16_transferred_correlation"] for row in rows]),
    }
    sensitivity["tradeoff"] = tradeoff(manifest, rows)
    sensitivity.update(
        schema_version="a11e17-proxy-sensitivity-1",
        reconstructed_row_count=len(rows),
        reconstructed_rows_sha256=canon(rows),
        confirmation_target_series_accessed=False,
    )
    decision = {
        "schema_version": "a11e17-decision-1",
        "terminal": "EXECUTED-COMPLETE",
        "disposition": sensitivity["a11e16_proxy_classification"],
        "a11e16_proxy_classification": sensitivity["a11e16_proxy_classification"],
        "a11e15_reference_classification": sensitivity["a11e15_reference_classification"],
        "tradeoff_association": sensitivity["tradeoff"]["association"],
        "development_target_is_proxy": True,
        "proxy_components": ["Daymet V4 R1 single-pixel product", "finite 16-year history"],
        "changes_a11e16_terminal_disposition": False,
        "successor_model_authorized": False,
        "confirmation_authorized": False,
        "production_authorized": False,
    }
    return preflight, distribution, sensitivity, decision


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
    preflight, distribution, sensitivity, decision = analyze(manifest)
    outputs = {
        "calendar-missingness-preflight-v1.json": preflight,
        "coherence-distribution-v1.json": distribution,
        "proxy-sensitivity-v1.json": sensitivity,
        "coherence-decision-v1.json": decision,
    }
    for name, value in outputs.items():
        write(HERE / name, value)
    receipt = {
        "schema_version": "a11e17-execution-receipt-1",
        "mode": "replay" if arguments.replay else "execute",
        **source_identity,
        "runtime": runtime,
        "inputs": {name: sha(path) for name, path in DEPS.items()},
        "outputs": {name: sha(HERE / name) for name in outputs},
        "confirmation_target_series_accessed": False,
    }
    write(HERE / "execution-receipt-v1.json", receipt)


if __name__ == "__main__":
    main()
