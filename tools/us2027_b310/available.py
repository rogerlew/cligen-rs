"""Extend the reviewed snapshot over the available native precipitation grids."""

import argparse
import json
from pathlib import Path

import model as m
import numpy as np
import pandas as pd
from comparisons import series
from develop import save_json
from humidity_inputs import PARENT, ROOT

PROOF = m.WORK / "20261225-us-2027-single-source/artifacts"

# isort: split
from climate import weights

VERSION = "2027.b6.6"


def parameters(st):
    """Use the B3.8 weighting within each pool, only on present grids."""
    result = st.blend(np.zeros(3), "rain")
    depth = np.array([3, 1, 0])[st.ids]
    if not depth.any():
        depth[:] = 1
    total = np.average(st.values[:, :, 6], axis=0, weights=depth)
    pair = np.einsum("i,ijk->jk", np.array([3, 0, 4])[st.ids], st.counts)
    if 1 in st.ids:
        missing = pair[:, 1] == 0
        pair[missing] = st.counts[st.ids.index(1), missing]
    ww = m.joint.adjust(m.divide(pair[:, 3], pair[:, 1]), m.ODDS[0])
    wd = m.joint.adjust(result[:, 4], m.ODDS[1])
    freq = m.divide(wd, 1 - ww + wd)
    result[:, [0, 3, 4, 5, 6]] = np.column_stack(
        (m.divide(total, freq), ww, wd, freq, total)
    )
    return result


def rain(ids, counts, days):
    # Express each product's event counts and moments on the same exposure
    # without borrowing any dates from another product.
    exposure = 30 * m.LENGTHS
    equivalent = counts * (exposure / days)[:, :, None]
    metrics = np.stack(
        [m.rain_metrics(x, n) for x, n in zip(counts, days, strict=True)]
    )
    st = m.Stats(ids, None, None, exposure, metrics, equivalent)
    y = parameters(st)
    constant = (counts[:, :, 0].sum(0) == 1) | (y[:, 1] == 0)
    y[constant, 1:3] = 0
    use = np.isfinite(y).all(1) & (y[:, 5] > 0)
    assert np.array_equal(use, counts[:, :, 0].sum(0) > 0)
    y[~use] = np.nan
    m.joint.valid(*y[use][:, [3, 4, 5, 0]].T, 0)
    np.testing.assert_allclose(y[use, 0] * y[use, 5], y[use, 6], rtol=1e-13)
    return y[:, :5].T, metrics, constant


def ranges(values):
    valid = np.isfinite(values)
    count = valid.sum(0)
    high = np.max(np.where(valid, values, -np.inf), axis=0)
    low = np.min(np.where(valid, values, np.inf), axis=0)
    return count, np.where(count >= 2, high - low, np.nan)


def select_dew(ids, contributors):
    """Limit agreement to the chosen inputs, leaving the raw chart data intact."""
    if len(ids) > 1 and 2 in ids:
        contributors[ids.index(2)] = np.nan
    if 0 in ids and 1 in ids:
        return 0.75 * contributors[ids.index(0)] + 0.25 * contributors[ids.index(1)]
    return contributors[0]


def station(values, days, counts, delta, paired_dew=False):
    ids = np.flatnonzero(np.isfinite(delta)).tolist()
    if not ids:
        return None
    x = values[ids]
    y, metrics, constant = rain(ids, counts[ids], days[ids])
    adjusted = x.copy()
    adjusted[:, 5:7] -= 0.003 * np.clip(delta[ids], -200, 200)[:, None, None]
    family = weights(ids)
    candidate = np.einsum("i,ijk->jk", family, adjusted)
    candidate[:5] = y
    terrain = candidate[5:7] - np.einsum("i,ijk->jk", family, x[:, 5:7])
    # Distinguish the displayed estimates from the continuation inputs.
    primary = adjusted[[i != 1 for i in ids], 3]
    fallback = ~np.isfinite(primary).any(0)
    if 1 in ids:
        adjusted[ids.index(1), 3, ~fallback] = np.nan
    if paired_dew:
        candidate[-1] = select_dew(ids, adjusted[:, -1])
    direct, spread = ranges(adjusted)
    spread[5:7] = np.maximum(spread[5:7], np.abs(terrain))
    score = spread / np.array([m.SCALE[k] for k in m.RECORD])[:, None]
    native = np.full((12, 4, 3), np.nan)
    for i, j in enumerate(ids):
        native[:, :2, j] = metrics[i][:, [6, 5]] * m.LENGTHS[:, None]
        native[:, 2:, j] = x[i, 5:7].T
    sparse = {}
    for month in np.flatnonzero(
        (counts[ids, :, :3] < 30).any((0, 2)) | ~np.isfinite(x[:, :5]).all((0, 1))
    ):
        info = {"counts": counts[:, month, 0].astype(int).tolist()}
        if np.isfinite(y[0, month]):
            info.update(
                constant=bool(constant[month]),
                gridmet_ww=bool(fallback[month]),
                direct=np.isfinite(x[:, :5, month]).sum(0).tolist(),
            )
        sparse[str(month + 1)] = info
    return candidate, direct, score, native, sparse


def run(parent, out, paired_dew=False):
    assert m.preflight() == json.loads((m.PROOF / "preflight.json").read_bytes())
    assert out.resolve().is_relative_to(m.STORE) and __debug__
    science = out / "science"
    science.mkdir(parents=True)
    recipe = json.loads((PARENT / "releases.json").read_bytes())["2027.b6.5"]["recipe"]
    source = parent / "science"
    assert m.sha(source / "parameters.parquet") == recipe["parameters"]
    (science / "locations.json").write_bytes((PARENT / "locations.json").read_bytes())
    charts = json.loads(
        m.verified(
            parent,
            "comparisons.json",
            (PARENT / "comparisons.sha256").read_text().strip(),
        )
    )
    frame = pd.read_parquet(source / "parameters.parquet")
    evidence = json.loads((PROOF / "native.json").read_bytes())
    arrays = {}
    for key in ("bits", "days", "counts", "values", "delta"):
        path = ROOT / (key + ".npy")
        assert m.sha(path) == evidence[key]
        arrays[key] = np.load(path)
    masks = arrays.pop("bits")
    names = frame.par.unique()
    snap = m.Snapshot(False)
    assert names.tolist() == snap.keys
    loc = json.loads((PARENT / "locations.json").read_bytes())
    native = np.full((len(names), 12, 4, 3), np.nan)
    support = {}
    estimates = frame.historical.to_numpy().copy().reshape(-1, 12, 12)
    flags = frame.final_flag.to_numpy().copy().reshape(estimates.shape)
    scores = np.full_like(estimates, np.nan)
    bits = np.zeros_like(estimates, dtype=int)
    direct = np.zeros_like(bits)
    for i, key in enumerate(names):
        if key not in charts:
            assert (flags[i] == "U").all()
            continue
        site = loc.get(key, snap.stations[key])
        inputs = {k: x[i] for k, x in arrays.items()}
        data = station(**inputs, paired_dew=paired_dew)
        chart = inputs["values"].copy()
        if data is not None:
            candidate, n, score, native[i], sparse = data
            if sparse:
                support[key] = sparse
            available = np.isfinite(candidate)
            assert available[5:].all() and (available[:5] == available[0]).all(), (
                key,
                candidate,
            )
            estimates[i, available] = candidate[available]
            scores[i, available] = score[available]
            direct[i, available] = n[available]
            caution = (n < 2) | (site["location"] != "candidate")
            for month in sparse:
                caution[:5, int(month) - 1] = True
            screen = m.catalog.grade(
                score,
                np.zeros_like(score),
                caution,
                "elevation" in site["location"].split("|"),
            )
            flags[i] = np.where(available, screen, "E")
            chart[:, ~available] = np.nan
            group_bits = np.bitwise_and.reduce(
                masks[i, np.isfinite(inputs["delta"])], axis=0
            )
            bits[i] = np.repeat(group_bits, [5, 4, 2, 1], axis=0)
        else:
            assert (flags[i] == "E").all()
        charts[key][VERSION] = {
            name: series(a) for name, a in zip(m.SOURCES, chart, strict=True)
        }
    frame["bits"] = bits.ravel()
    frame["years"] = [int(x).bit_count() for x in frame.bits]
    frame["final_flag"] = flags.ravel()
    frame["final_value"] = estimates.ravel()
    frame["direct"] = direct.ravel()
    frame["score"] = scores.ravel()
    frame.to_parquet(science / "parameters.parquet", index=False, compression="zstd")
    np.save(science / "native.npy", native)
    save_json(science / "support.json", support)
    if paired_dew:
        save_json(
            science / "dew.json",
            {"prism": 0.75, "gridmet_sph": 0.25, "fallback": "daymet_vp"},
        )
    save_json(science / "available.json", evidence)
    save_json(
        science / "grid_reads.json",
        {
            name: m.sha(PROOF / name)
            for name in ("daily.sha256", "gridmet_files.json", "native.json")
        },
    )
    (out / "comparisons.json").write_text(
        json.dumps(charts, separators=(",", ":"), allow_nan=False)
    )
    print(frame.groupby(["final_flag", "direct"]).size())


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("parent", type=Path)
    cli.add_argument("out", type=Path)
    cli.add_argument("--paired-dew", action="store_true")
    run(**vars(cli.parse_args()))
