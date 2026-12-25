"""Daily dew-point diagnostics and source-native normal support."""

import json

import model as m
import numpy as np
from calendar_window import DAYMET
from humidity_inputs import ROOT

CLOCK = m.Calendar(True)
NATIVE = np.asarray(DAYMET)


def invert(pa):
    """Magnus inversion over water, Pa to degrees Celsius."""
    x = np.log(np.where(np.asarray(pa) > 0, pa, np.nan) / 611.2)
    return 243.5 * x / (17.67 - x)


def from_rh(low, high, rmin, rmax):
    def saturation(t):
        return 610.8 * np.exp(17.27 * t / (237.3 + t))

    valid = (low <= high) & (rmin >= 0) & (rmax <= 100) & (rmin <= rmax)
    ea = (saturation(low) * rmax + saturation(high) * rmin) / 200
    return invert(np.where(valid, ea, np.nan))


def from_q(q, z):
    # FAO-56 mean atmospheric pressure at the grid-cell elevation.
    p = 101300 * ((293 - 0.0065 * z) / 293) ** 5.26
    return invert(np.where((q > 0) & (q < 1), p * q / (0.622 + 0.378 * q), np.nan))


def complete(values, daymet):
    days = np.isfinite(values)
    if daymet:
        days |= ~NATIVE
    return np.logical_and.reduceat(days, CLOCK.first, axis=-1)


def monthly(values, daymet, good=None):
    """Average daily estimates over complete native instances of each month."""
    if good is None:
        good = complete(values, daymet)
    use = good[..., CLOCK.month]
    if daymet:
        use &= NATIVE

    def total(x):
        return (
            np.add.reduceat(x, CLOCK.first, axis=-1)
            .reshape((*x.shape[:-1], 30, 12))
            .sum(-2)
        )

    return m.divide(total(np.where(use, values, 0.0)), total(use)), good.reshape(
        (*good.shape[:-1], 30, 12)
    ).sum(-2)


def grid_inputs():
    manifest = json.loads((ROOT / "grid.json").read_bytes())
    permanent = np.ones((7, len(NATIVE)), bool)
    out = np.lib.format.open_memmap(
        ROOT / "gridmet.npy", mode="w+", shape=(2765, 7, len(NATIVE)), dtype=float
    )
    for i, name in enumerate(("pr", "tmmn", "tmmx", "srad", "rmin", "rmax", "sph")):
        at = 0
        for year in range(1996, 2026):
            stem = f"{name}_{year}"
            row = manifest[stem + ".nc"]
            path = ROOT / "slices" / (stem + ".npy")
            assert m.sha(path) == row["slice_sha256"]
            data = np.load(path)
            end = at + data.shape[1]
            if row["permanent"]:
                permanent[i, at + int(row["permanent"]) : end] = False
            out[:, i, at:end] = data
            at = end
        assert at == len(NATIVE)
    out.flush()
    np.save(ROOT / "permanent.npy", permanent)


if __name__ == "__main__":
    grid_inputs()
