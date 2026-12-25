"""Derive normals from actual station exports on common two-period support."""

import csv
import json
import sys
from pathlib import Path

import numpy as np
from model import HOME, LENGTHS, PROMOTION, STORE, legacy, sha, verified

# isort: split
from inputs import selector
from normals import DAYS, REGIONS, expected, summary, table


def flags(folder):
    with (folder / "revision.csv").open() as f:
        return {r["par"]: r["flags"] for r in csv.DictReader(f)}


def complete(row):
    return not set(row[:84]) & set("EU")


def comparison(science, release, out):
    out.mkdir()
    names = list(selector("stations.csv"))
    roles = selector("partitions.csv")
    old = flags(PROMOTION)
    new = flags(science)
    assert names == list(old) == list(new)
    assert np.array_equal(LENGTHS, DAYS)
    prior = table(HOME / "B38-promotion/stage", "2027.b6.2")
    [(version, receipt)] = json.loads((release / "releases.json").read_bytes()).items()
    assert sha(science / "parameters.parquet") == receipt["recipe"]["parameters"]
    folder = release / version
    manifest = json.loads(verified(folder, "manifest.json", receipt["manifest"]))
    assert (
        prior.keys()
        == manifest["stations"].keys()
        == {p for p in names if "U" not in new[p]}
    )
    model = np.full((len(names), 12, 4, 2), np.nan)
    public = {}
    for i, p in enumerate(names):
        if p not in prior:
            continue
        model[i, :, :, 0] = expected(prior[p])
        current = legacy(verified(folder, p, manifest["stations"][p]["par"]))
        model[i, :, :, 1] = expected(current)
        row = model[i, :, :, 1].round(4).tolist()
        for m, values in enumerate(row):
            for j, k in enumerate((0, 0, 60, 72)):
                if new[p][k + m] == "E":
                    values[j] = None
        public[p] = row
    (out / "station_normals.json").write_text(
        json.dumps(public, separators=(",", ":"), sort_keys=True, allow_nan=False)
        + "\n"
    )
    previous = np.load(STORE / "control/native.npy")
    latest = np.load(science / "native.npy")
    periods = np.stack((previous, latest), axis=-1)
    mask0 = np.array([complete(old[p]) for p in names])
    mask1 = np.array([complete(new[p]) for p in names])
    assert mask0.sum() == 2416
    paired = mask0 & mask1
    assert np.isfinite(periods[paired]).all()
    rain = np.array([[v not in "EU" for v in new[p][:12]] for p in names])
    depth = (3 * latest[:, :, 0, 0] + latest[:, :, 0, 1]) / 4
    if (science / "available.json").exists():
        p, g, d = latest[:, :, 0].transpose(2, 0, 1)
        depth = np.where(
            np.isfinite(depth),
            depth,
            np.where(np.isfinite(p), p, np.where(np.isfinite(g), g, d)),
        )
    residual = np.abs(model[:, :, 0, 1] - depth)[rain]
    assert np.isfinite(residual).all()
    data = np.concatenate([model[:, :, :, None, :], periods], axis=3)
    states = " ".join(REGIONS.values())
    withheld = np.array(
        [roles.get(p, {}).get("role") in ("calibration", "evaluation") for p in names]
    )
    result = {
        "sources": ["B3.8", "PRISM", "gridMET", "Daymet"],
        "periods": ["1991–2020", "1996–2025"],
        "regions": {},
        "eligible": [int(mask0.sum()), int(mask1.sum())],
        "paired": int(paired.sum()),
        "max_depth_drift_mm": float(residual.max()),
    }
    original = json.loads((PROMOTION / "normals.json").read_bytes())["regions"]
    for label, area in {"All regions": states, **REGIONS}.items():
        region = {"states": area}
        inside = np.array([p[:2].upper() in area.split() for p in names])
        for scope, mask in (("all", inside), ("withheld", inside & withheld)):
            before = original[label][scope]
            assert (mask0 & mask).sum() == before["count"]
            if before["normals"]:
                ref = summary(data[mask0 & mask, :, :, :, 0].mean(0))
                np.testing.assert_allclose(
                    ref,
                    np.array(before["normals"])[:, :, [6, 1, 2, 3]],
                    atol=0.000051,
                    rtol=0,
                )
            n = int((paired & mask).sum())
            region[scope] = {"count": n, "normals": None}
            if n >= 3:
                mean = summary(data[paired & mask].mean(0))
                region[scope]["normals"] = mean.round(4).tolist()
                if scope == "all":
                    print(label, n, mean[0, :, 0].round(2).tolist())
        result["regions"][label] = region
    (out / "windows.json").write_text(
        json.dumps(result, separators=(",", ":"), allow_nan=False) + "\n"
    )
    print("Maximum rounding difference (mm)", residual.max())


if __name__ == "__main__":
    comparison(*map(Path, sys.argv[1:]))
