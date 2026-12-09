#!/usr/bin/env python3
"""Execute A13M3 fresh generation for independent monthly states."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import os
import platform
import shutil
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

os.environ.update(OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1", VECLIB_MAXIMUM_THREADS="1")
import numpy as np

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "execution-manifest-v1.json"
RUN = ROOT / "target/a13m3-runtime"
M2 = ROOT / "docs/work-packages/20261209-a13m2-station-available-predictors/artifacts"
M0 = ROOT / "docs/work-packages/20261209-a13m0-cyclic-state-predictability/artifacts"
A15 = ROOT / "docs/work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/artifacts"
A14 = ROOT / "docs/work-packages/20260910-a11e14-ar1-parameter-transfer/artifacts"
A8 = ROOT / "docs/work-packages/20260904-a11e8-deterministic-cohort-joint-foundation/artifacts"
A2 = ROOT / "docs/work-packages/20260825-a11e2-nearest-candidate-forcing/artifacts"
A9 = ROOT / "docs/work-packages/20260910-a11e9-thermal-mean-regression-attribution/artifacts"
A5 = ROOT / "docs/work-packages/20260827-a11e5-interannual-family-stability/artifacts/execute.py"
PANEL = ROOT / "docs/work-packages/20260715-a8a-dry-regime-applicability/artifacts/panel-v1.json"
DEPS = {
    "a13m2_analyzer": M2 / "analyze.py", "a13m2_manifest": M2 / "execution-manifest-v1.json",
    "a13m2_decision": M2 / "predictability-decision-v1.json", "a13m2_feature_target": M2 / "feature-target-v1.json",
    "a13m0_analyzer": M0 / "analyze.py", "a11e15_executor": A15 / "execute.py",
    "a11e15_manifest": A15 / "execution-manifest-v1.json", "a11e14_phi_fit": A14 / "phi-fit-v1.json",
    "a11e8_contract": A8 / "contract.py", "a11e8_executor": A8 / "execute.py",
    "a11e2_executor": A2 / "execute.py", "a11e2_manifest": A2 / "execution-manifest-v1.json",
    "a11e9_executor": A9 / "execute.py", "metrics": A5, "panel": PANEL,
}
DOMAIN = b"cligen-rs/a13m3/independent-monthly-state-v1\0"
METRICS = (
    "monthly_temperature_dispersion_error", "annual_temperature_dispersion_error",
    "temperature_cross_month_correlation_rmse", "annual_temperature_lag1_error",
    "annual_temperature_low_frequency_error", "monthly_temperature_mean_absolute_error_c",
)
NONANNUAL = tuple(name for name in METRICS if name != "annual_temperature_dispersion_error")


class Error(RuntimeError):
    """The frozen generation contract was violated."""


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
    decision = json.loads(DEPS["a13m2_decision"].read_text())
    burns = [burn for cohort in manifest["cohorts"] for burn in cohort["burns"]]
    previous = json.loads(DEPS["a11e15_manifest"].read_text())
    previous_burns = {burn for cohort in previous["cohorts"] for burn in cohort["burns"]}
    if (
        manifest.get("schema_version") != 1
        or manifest.get("confirmation_target_access") is not False
        or manifest.get("seed_domain") != DOMAIN[:-1].decode() + "\\0"
        or len(burns) != 32 or len(set(burns)) != 32 or set(burns) & previous_burns
        or decision.get("disposition") != "STATION_AVAILABLE_PREDICTABILITY_SUPPORTED"
    ):
        raise Error("manifest identity or authority invalid")
    for name, path in DEPS.items():
        if sha(path) != manifest["dependencies"][name]:
            raise Error(f"dependency drift: {name}")


def source(commit: str) -> dict[str, str]:
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    remote = subprocess.check_output(["git", "rev-parse", "origin/main"], cwd=ROOT, text=True).strip()
    if commit != head or commit != remote or len(commit) != 40:
        raise Error("source is not exact published main")
    required = (
        Path(__file__), HERE / "test_execute.py", MANIFEST, HERE.parent / "package.md",
        ROOT / "docs/specifications/SPEC-A13-INDEPENDENT-MONTHLY-FRESH-GENERATION.md",
        ROOT / "docs/exec-plans/20261209-a13-transferable-cyclic-state.md",
    )
    for path in required:
        relative = path.relative_to(ROOT).as_posix()
        if subprocess.check_output(["git", "show", f"{commit}:{relative}"], cwd=ROOT) != path.read_bytes():
            raise Error(f"working source differs: {relative}")
    return {"source_commit": commit, "source_tree": subprocess.check_output(["git", "rev-parse", f"{commit}^{{tree}}"], cwd=ROOT, text=True).strip()}


def monthly_seed(station: str, model: str, root: str, index: int, month: int) -> int:
    payload = DOMAIN + station.encode() + b"\0" + model.encode() + b"\0"
    payload += int(root, 16).to_bytes(8, "big") + index.to_bytes(4, "big") + month.to_bytes(1, "big")
    return int.from_bytes(hashlib.sha256(payload).digest()[:8], "big")


def balanced_tenths(amplitudes: Any, states: Any) -> np.ndarray:
    amplitude = np.asarray(amplitudes, dtype=np.float64)
    state = np.asarray(states, dtype=np.float64)
    if amplitude.shape != (12,) or state.shape != (16, 12) or not np.isfinite(amplitude).all() or not np.isfinite(state).all():
        raise Error("independent monthly state shape invalid")
    raw = state * amplitude[None, :] * 10.0
    rendered = np.rint(raw).astype(np.int64)
    for month in range(12):
        while int(np.sum(rendered[:, month])) != 0:
            direction = -1 if np.sum(rendered[:, month]) > 0 else 1
            choices = sorted(
                range(16),
                key=lambda year: (
                    abs((rendered[year, month] + direction) - raw[year, month])
                    - abs(rendered[year, month] - raw[year, month]),
                    year,
                ),
            )
            rendered[choices[0], month] += direction
    return rendered


def station_features(document: dict[str, Any], regime: str, basis: np.ndarray, regimes: list[str]) -> np.ndarray:
    parameters = document["parameters"]
    location = parameters["location"]
    temperature = parameters["temperature"]
    maximum = np.asarray(temperature["maximum_mean"], dtype=np.float64)
    minimum = np.asarray(temperature["minimum_mean"], dtype=np.float64)
    tmean_c = (((maximum + minimum) / 2.0) - 32.0) * (5.0 / 9.0)
    weights = np.asarray([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31], dtype=np.float64)
    weights /= np.sum(weights)
    values = [float(location["latitude"]), float(location["longitude"]), float(weights @ tmean_c)]
    values.extend(float(value) for value in basis.T @ tmean_c)
    values.extend(1.0 if regime == value else 0.0 for value in regimes)
    result = np.asarray(values, dtype=np.float64)
    if result.shape != (13,) or not np.isfinite(result).all():
        raise Error("station feature surface invalid")
    return result


def summary(rows: list[dict[str, Any]], gate: dict[str, Any], annual_max: float, station_gate: bool = False) -> dict[str, Any]:
    ratios = {
        name: float(np.median([row["candidate_metrics"][name] for row in rows]))
        / max(float(np.median([row["faithful_metrics"][name] for row in rows])), 1e-12)
        for name in METRICS
    }
    improved = sum(row["candidate_metrics"]["annual_temperature_dispersion_error"] < row["faithful_metrics"]["annual_temperature_dispersion_error"] for row in rows)
    output: dict[str, Any] = {
        "metric_median_ratios_candidate_over_faithful": ratios,
        "annual_improved": improved,
        "annual_improvement_fraction": improved / len(rows),
    }
    passed = (
        ratios["annual_temperature_dispersion_error"] <= annual_max
        and all(ratios[name] <= gate["noninferiority_max"] for name in NONANNUAL)
        and output["annual_improvement_fraction"] >= gate["improvement_fraction_min"]
    )
    if station_gate:
        station_ratios = {
            station: float(np.median([row["candidate_metrics"]["annual_temperature_dispersion_error"] for row in rows if row["station_id"] == station]))
            / max(float(np.median([row["faithful_metrics"]["annual_temperature_dispersion_error"] for row in rows if row["station_id"] == station])), 1e-12)
            for station in sorted({row["station_id"] for row in rows})
        }
        output["station_annual_error_ratios"] = station_ratios
        passed = passed and max(station_ratios.values()) <= gate["station_annual_max"]
    output["passes"] = bool(passed)
    return output


def fit_coefficients(manifest: dict[str, Any], m2: Any, m0: Any) -> tuple[Any, list[str], list[dict[str, Any]], float]:
    m2_manifest = json.loads(DEPS["a13m2_manifest"].read_text())
    m2.validate(m2_manifest)
    m1, _, rows, regimes = m2.reduced_rows(m2_manifest)
    candidate = [row for row in rows if row["role"] == "candidate_fit"]
    alpha = float(json.loads(DEPS["a13m2_decision"].read_text())["selected_ridge_alpha"])
    return m1, regimes, candidate, alpha


def analyze(bundle: dict[str, Any], manifest: dict[str, Any], metric: Any, a9: Any) -> tuple[dict[str, Any], dict[str, Any]]:
    weights = np.asarray([31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31], dtype=np.float64)
    weights /= np.sum(weights)
    rows = []
    for record in bundle["rows"]:
        faithful = np.asarray(record["faithful_tmean"], dtype=np.float64)
        precipitation = np.asarray(record["faithful_precipitation"], dtype=np.float64)
        observed = {"tmean": np.asarray(record["observed_tmean"]), "precipitation": np.asarray(record["observed_precipitation"])}
        candidate = faithful + np.asarray(record["delta_tenths"], dtype=np.float64) / 10.0
        rows.append({
            "station_id": record["station_id"], "regime": record["regime"], "cohort_id": record["cohort_id"],
            "candidate_index": record["candidate_index"], "burn": record["burn"],
            "delta_tenths_sha256": canon(record["delta_tenths"]),
            "balanced_delta_sum_tenths": [int(value) for value in np.sum(record["delta_tenths"], axis=0)],
            "faithful_metrics": a9.metrics(precipitation, faithful, observed, weights, metric),
            "candidate_metrics": a9.metrics(precipitation, candidate, observed, weights, metric),
        })
    if len(rows) != 640 or any(any(value for value in row["balanced_delta_sum_tenths"]) for row in rows):
        raise Error("generation grid incomplete or unbalanced")
    overall = summary(rows, manifest["gate"], manifest["gate"]["annual_max"], True)
    cohorts = {str(value): summary([row for row in rows if row["cohort_id"] == value], manifest["gate"], manifest["gate"]["annual_max"]) for value in range(4)}
    regimes = {value: summary([row for row in rows if row["regime"] == value], manifest["gate"], manifest["gate"]["regime_annual_max"]) for value in sorted({row["regime"] for row in rows})}
    passed = overall["passes"] and all(value["passes"] for value in cohorts.values()) and all(value["passes"] for value in regimes.values())
    decision = {
        "schema_version": "a13m3-decision-1", "terminal": "EXECUTED-COMPLETE",
        "disposition": "INDEPENDENT_MONTHLY_FRESH_GENERATION_VALIDATED" if passed else "INDEPENDENT_MONTHLY_FRESH_GENERATION_REJECTED",
        "overall": overall, "cohorts": cohorts, "regimes": regimes,
        "cohort_stability_passes": all(value["passes"] for value in cohorts.values()),
        "regime_stability_passes": all(value["passes"] for value in regimes.values()),
        "station_schema_revision_authorized": passed, "confirmation_authorized": False, "production_authorized": False,
    }
    evidence = {"schema_version": "a13m3-evidence-1", "record_count": len(rows), "rows": rows, "decision": decision, "confirmation_target_series_accessed": False}
    evidence["evidence_sha256"] = canon(evidence)
    return evidence, decision


def execute(commit: str, replay: bool) -> None:
    manifest = json.loads(MANIFEST.read_text()); validate(manifest)
    runtime = {
        "python": platform.python_version(), "numpy": np.__version__, "system": platform.system(), "machine": platform.machine(),
        "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(), "cargo": subprocess.check_output(["cargo", "--version"], text=True).strip(),
    }
    if runtime != manifest["runtime"]: raise Error(f"runtime drift: {runtime}")
    identity = source(commit)
    bundle_path = HERE / "replay-input-bundle-v1.json"
    m2 = load("a13m3_m2", DEPS["a13m2_analyzer"]); m0 = load("a13m3_m0", DEPS["a13m0_analyzer"])
    a15 = load("a13m3_a15", DEPS["a11e15_executor"]); a8 = load("a13m3_a8", DEPS["a11e8_executor"])
    contract = load("a13m3_contract", DEPS["a11e8_contract"]); a9 = load("a13m3_a9", DEPS["a11e9_executor"]); metric = load("a13m3_metric", DEPS["metrics"])
    if replay:
        bundle = json.loads(bundle_path.read_text())
    else:
        if RUN.exists(): raise Error("runtime exists")
        try:
            pred = load("a13m3_pred", DEPS["a11e2_executor"])
            pred_manifest = pred.validate_manifest(json.loads(DEPS["a11e2_manifest"].read_text()))
            inherited, development_rows, _ = pred.verify_inputs(pred_manifest)
            base = pred.ensure_base_loaded(); development, preflight = base.load_development(development_rows)
            observed = {row["point_id"]: row for row in development}
            panel = json.loads(PANEL.read_text())["stations"]
            phi_by_regime = json.loads(DEPS["a11e14_phi_fit"].read_text())["regime_phi"]
            m1, regimes, candidate_fit, alpha = fit_coefficients(manifest, m2, m0)
            basis = m0.cyclic_basis(); RUN.mkdir(parents=True)
            build = RUN / "build"
            subprocess.run(["cargo", "build", "--release", "--locked", "--bin", "cligen", "--target-dir", str(build)], cwd=ROOT, check=True)
            binary = build / "release/cligen"
            station_root = Path(os.environ.get("CLIGEN_DATA_DIR", str(Path.home() / ".cache/cligen"))) / "stations/us-2015/2026.07"
            coefficients = []; bundle_rows = []
            for station in panel:
                station_id = station["station_id"]; regime = observed[station_id]["regime"]
                par = station_root / f"{station_id}.par"
                if sha(par) != station["parameter_sha256"]: raise Error(f"station parameter drift: {station_id}")
                document_path = RUN / "stations" / f"{station_id}.station.json"; document_path.parent.mkdir(parents=True, exist_ok=True)
                subprocess.run([str(binary), "stations", "convert", str(par), str(document_path)], cwd=ROOT, check=True, capture_output=True, text=True)
                document = json.loads(document_path.read_text()); features = station_features(document, regime, basis, regimes)
                encoded = m1.ridge_predict([row["features"] for row in candidate_fit], [row["coefficients"] for row in candidate_fit], [features], alpha)[0]
                variances = m1.decode(encoded, 0.01); amplitudes = np.sqrt(variances); phi = float(phi_by_regime[regime])
                coefficients.append({"station_id": station_id, "regime": regime, "source_par_sha256": sha(par), "features": features.tolist(), "monthly_variance_c2": variances.tolist(), "monthly_amplitude_c": amplitudes.tolist(), "phi": phi})
                for cohort in manifest["cohorts"]:
                    for index, burn in enumerate(cohort["burns"]):
                        directory = RUN / "runs" / station_id / str(cohort["cohort_id"]) / str(index); directory.mkdir(parents=True)
                        shutil.copyfile(par, directory / "source.par"); a8.write_runspec(directory / "run.yaml", burn)
                        subprocess.run([str(binary), "run", "run.yaml"], cwd=directory, check=True, capture_output=True, text=True)
                        generated = a8.parse_cli(directory / "faithful.cli")
                        states = np.empty((16, 12), dtype=np.float64); seeds = []
                        for month in range(12):
                            value = monthly_seed(station_id, manifest["candidate_model_id"], cohort["root_seed_hex"], index, month)
                            seeds.append(value); states[:, month] = a15.ar1(contract.annual_states(value, 16), phi)
                        delta = balanced_tenths(amplitudes, states)
                        bundle_rows.append({
                            "station_id": station_id, "regime": regime, "cohort_id": cohort["cohort_id"], "candidate_index": index, "burn": burn,
                            "monthly_seed_u64": seeds, "states_sha256": canon(states.tolist()), "delta_tenths": delta.tolist(),
                            "faithful_precipitation": generated[0].tolist(), "faithful_tmean": generated[1].tolist(),
                            "observed_precipitation": observed[station_id]["precipitation"].tolist(), "observed_tmean": observed[station_id]["tmean"].tolist(),
                            "faithful_cli_sha256": sha(directory / "faithful.cli"),
                        })
            bundle = {
                "schema_version": "a13m3-replay-input-1", "source": identity, "binary_sha256": sha(binary), "inherited": inherited,
                "preflight": preflight, "selected_ridge_alpha": alpha, "station_coefficients": coefficients, "rows": bundle_rows,
                "confirmation_target_series_accessed": False,
            }
            bundle["bundle_sha256"] = canon(bundle); write(bundle_path, bundle)
        finally:
            if RUN.exists(): shutil.rmtree(RUN)
    evidence, decision = analyze(bundle, manifest, metric, a9)
    coefficient_bundle = {"schema_version": "a13m3-coefficient-bundle-1", "stations": bundle["station_coefficients"], "confirmation_target_series_accessed": False}
    preflight_output = {"schema_version": "a13m3-preflight-1", "observed": bundle["preflight"], "station_count": 20, "record_count": 640, "confirmation_target_series_accessed": False}
    outputs = {"calendar-missingness-preflight-v1.json": preflight_output, "station-coefficient-bundle-v1.json": coefficient_bundle, "development-evidence-v1.json": evidence, "development-decision-v1.json": decision}
    for name, value in outputs.items(): write(HERE / name, value)
    write(HERE / "execution-receipt-v1.json", {
        "schema_version": "a13m3-execution-receipt-1", "mode": "replay" if replay else "execute", **identity, "runtime": runtime,
        "inputs": {name: sha(path) for name, path in DEPS.items()}, "bundle_sha256": sha(bundle_path),
        "outputs": {name: sha(HERE / name) for name in outputs}, "confirmation_target_series_accessed": False,
    })


def main() -> None:
    parser = argparse.ArgumentParser(); parser.add_argument("--source-commit"); parser.add_argument("--execute", action="store_true"); parser.add_argument("--replay", action="store_true"); parser.add_argument("--validate-manifest", action="store_true")
    arguments = parser.parse_args(); manifest = json.loads(MANIFEST.read_text()); validate(manifest)
    if arguments.validate_manifest: print(canon(manifest)); return
    if not arguments.source_commit or arguments.execute == arguments.replay: parser.error("choose execute or replay with source commit")
    execute(arguments.source_commit, arguments.replay)


if __name__ == "__main__": main()
