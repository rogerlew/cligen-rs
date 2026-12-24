"""Daily to common monthly statistics. No disk, role or policy decisions."""

from dataclasses import dataclass

import numpy as np
from preflight import DAYS, MONTH, eligible, pairs

P = ("p_mean", "p_sd", "p_skew", "ww", "wd", "wet", "yield_mm")
T = ("tmax", "tmin", "sdmax", "sdmin")
S = ("solar", "solar_sd")
H = ("dew",)
GROUPS = {"P": P, "T": T, "S": S, "H": H}
RECORD = {
    **dict(zip(P[:5], range(4, 9))),
    **dict(zip(T, range(9, 13))),
    "solar": 13,
    "solar_sd": 14,
    "dew": 16,
}
SCALE = dict(
    zip(
        P + T + S + H,
        [1.5, 2, 0.75, 0.05, 0.05, 0.05, 0.3, 1, 1, 1, 1, 1.5, 1, 1],
        strict=True,
    )
)
VARS = {"P": ["p"], "T": ["high", "low"], "S": ["solar"], "H": ["td"]}
CIVIL = np.ones_like(DAYS)
INDEX = MONTH % 12
PERIOD = np.arange(360)
SEASON = np.array(["DJF", "MAM", "JJA", "SON"])[((np.arange(12) + 1) // 3) % 4]


def convert(field, x):
    if field in P[:2]:
        return x * 25.4
    if field in T or field == "dew":
        return (x - (32 if field in ("dew", "tmax", "tmin") else 0)) * 5 / 9
    if field in S:
        return x * 0.04184
    return x


def legacy(raw):
    records = raw.splitlines()
    assert len(records) >= 83
    # Historical printed values, not generator f32 state.
    result = {}
    for k, r in RECORD.items():
        line = records[r - 1]
        values = [float(line[j : j + 6].replace(b" ", b"")) for j in range(8, 80, 6)]
        result[k] = convert(k, np.array(values))
        assert np.isfinite(result[k]).all()
    return result


def weights(ids, kind="family"):
    ids = np.asarray(ids)
    if kind == "equal":
        return np.full(len(ids), 1 / len(ids))
    base = np.array([0.75, 0.25] if kind == "rain" else [0.5, 0.5])
    w = np.where(ids == 2, 1.0, base[np.minimum(ids, 1)])
    family = ids != 2
    if family.any():
        w[family] /= w[family].sum()
    return w / w.sum()


def divide(a, b):
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where(b > 0, a / b, np.nan)


def rain_counts(x, mask, mm1, index=INDEX):
    wet = x >= 1 if mm1 else x > 0
    selected = wet & mask
    prior = np.r_[False, wet[:-1]]
    adjacent = pairs(mask)

    def total(take, power=0):
        w = x[take] ** power if power else None
        return np.bincount(index[take], weights=w, minlength=12)

    return np.column_stack(
        [
            total(selected),
            total(adjacent & prior),
            total(adjacent & ~prior),
            total(adjacent & prior & wet),
            total(adjacent & ~prior & wet),
            total(selected, 1),
            total(selected, 2),
            total(selected, 3),
        ]
    )


def rain_metrics(count, days):
    n, a, b, ww, wd, s1, s2, s3 = count.T
    mean = divide(s1, n)
    second = divide(s2, n)
    sd = np.sqrt(np.maximum(second - mean**2, 0))
    skew = divide(divide(s3, n) - 3 * mean * second + 2 * mean**3, sd**3)
    return np.column_stack(
        [
            mean,
            sd,
            skew,
            divide(ww, a),
            divide(wd, b),
            divide(n, days),
            divide(s1, days),
        ]
    )


def other_metrics(series, mask, days):
    def moments(x):
        v = x[mask]
        i = INDEX[mask]
        m = divide(np.bincount(i, weights=v, minlength=12), days)
        sd = np.sqrt(
            divide(np.bincount(i, weights=(v - m[i]) ** 2, minlength=12), days)
        )
        return m, sd

    return np.array([moments(x) for x in series]).transpose(1, 0, 2).reshape(-1, 12).T


@dataclass
class Stats:
    ids: list
    years: np.ndarray
    bits: np.ndarray
    days: np.ndarray
    values: np.ndarray
    counts: np.ndarray | None

    def ok(self, years, n=30):
        complete = (self.years >= years) & np.isfinite(self.values).all(axis=(0, 2))
        if self.counts is not None:
            complete &= (self.counts[:, :, :3] >= n).all(axis=(0, 2))
        return complete

    def adjusted(self, delta):
        v = self.values[: len(self.ids)].copy()
        if v.shape[-1] == len(T):
            v[:, :, :2] += -0.003 * np.clip(delta[self.ids], -200, 200)[:, None, None]
        return v

    def blend(self, delta, kind="family", terrain=True):
        w = weights(self.ids, kind)
        if self.counts is not None:
            return rain_metrics(
                np.einsum("i,ijk->jk", w, self.counts[: len(w)]), self.days
            )
        v = self.adjusted(delta) if terrain else self.values[: len(w)]
        return np.einsum("i,ijk->jk", w, v)


def stats(grids, group, point=None, mm1=False, half=None):
    keys = VARS[group]
    ids = [i for i, g in grids.items() if keys[0] in g]
    if not ids:
        return None
    data = [grids[i] for i in ids]
    if point is not None:
        data.append(point)
    good = np.ones(360, bool)
    for i, row in enumerate(data):
        valid = np.logical_and.reduce([np.isfinite(row[k]) for k in keys])
        if i == len(ids):
            valid &= row["linked"]
        good &= eligible(valid, DAYS if i < len(ids) and ids[i] == 2 else CIVIL)
    if half is not None:
        good &= PERIOD // 180 == half
    mask = good[MONTH] & (DAYS if 2 in ids else CIVIL)
    days = np.bincount(INDEX[mask], minlength=12)
    counts = None
    if group == "P":
        counts = np.array([rain_counts(row["p"], mask, mm1) for row in data])
        values = np.array([rain_metrics(c, days) for c in counts])
        # Raw moments can cancel imperfectly for identical decimal depths.
        # A constant wet sample has zero SD and undefined skew.
        for i, row in enumerate(data):
            x = row["p"]
            wet = mask & ((x >= 1) if mm1 else (x > 0))
            lo, hi = np.full(12, np.inf), np.full(12, -np.inf)
            np.minimum.at(lo, INDEX[wet], x[wet])
            np.maximum.at(hi, INDEX[wet], x[wet])
            values[i, lo == hi, 1] = 0.0
            values[i, lo == hi, 2] = np.nan
    else:
        values = np.array(
            [other_metrics([row[k] for k in keys], mask, days) for row in data]
        )
        if group == "H":
            values = values[:, :, :1]
    months = good.reshape(30, 12)
    bits = (months * (1 << np.arange(30))[:, None]).sum(0)
    return Stats(ids, months.sum(0), bits, days, values, counts)
