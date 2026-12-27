"""Research pilot. Only a masked development target and donor observations enter the fit."""

import argparse
import json
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd
from sklearn.ensemble import ExtraTreesClassifier, ExtraTreesRegressor

from .archive import DAYS, FIELDS, NA, RAW
from .era5 import hourly
from .fixture import PILOT


def check_window(start, end, bounds):
    if (
        not bounds
        or not 0 <= start <= end < len(DAYS)
        or any(a > start or b < end for a, b in bounds)
    ):
        raise ValueError("requested dates extend outside station/element support")


def panel(con, sid, lo, hi):
    rows = con.execute(
        "select element,first_index,vals from panels where station=?", [sid]
    ).fetchall()
    if {k for k, _, _ in rows} != set(FIELDS):
        raise ValueError("incomplete station")
    values = np.full((3, len(DAYS)), np.nan)
    bounds = []
    for k, a, v in rows:
        values[FIELDS.index(k), a : a + len(v)] = v
        bounds.append((a, a + len(v) - 1))
    values[values == NA] = np.nan
    return values[:, lo : hi + 1] / 10, bounds


def load_inputs(db, sid, first, last):
    if not 1980 <= first <= last <= 2025:
        raise ValueError("outside study")
    lo = int((np.datetime64(f"{first}-01-01") - DAYS[0]).astype(int))
    hi = int((np.datetime64(f"{last + 1}-01-01") - DAYS[0]).astype(int)) - 1
    with duckdb.connect(str(db), read_only=True) as c:
        sites = (
            c.execute(
                "select * from sites where split='donor' or (split='dev' and station=?)",
                [sid],
            )
            .fetchdf()
            .set_index("station")
        )
        site = sites.loc[sid]
        if site.split != "dev":
            raise ValueError("only development targets are enabled")
        x, bounds = panel(c, sid, lo, hi)
        check_window(lo, hi, bounds)
        dlat = np.radians(sites.lat - site.lat)
        dlon = np.radians(sites.lon - site.lon)
        h = (
            np.sin(dlat / 2) ** 2
            + np.cos(np.radians(site.lat))
            * np.cos(np.radians(sites.lat))
            * np.sin(dlon / 2) ** 2
        )
        distances = 6371 * 2 * np.arcsin(np.sqrt(np.clip(h, 0, 1)))
        nearby = distances[(distances >= 1) & (distances <= 250)].sort_values(
            kind="stable"
        )
        donors = {}
        for other, km in nearby.items():
            y, _ = panel(c, other, lo, hi)
            if np.isfinite(y).sum(axis=1).min() >= 180:
                donors[other] = (km, y)
            if len(donors) == 8:
                break
    if len(donors) < 2:
        raise ValueError("insufficient regional support")
    return x, donors, site


def predict(x, donors, era):
    days = era.index[::24]
    temp = era.temperature_2m.to_numpy().reshape(-1, 24)
    rain = era.precipitation.to_numpy().reshape(-1, 24)
    phase = days.day_of_year.to_numpy() * 2 * np.pi / 365.25
    grid = np.array([rain.sum(1), temp.min(1), temp.max(1)])
    weights = np.array([1 / km for km, _ in donors.values()])[:, None, None]
    data = np.array([v for _, v in donors.values()])
    w = weights * np.isfinite(data)
    total = w.sum(0)
    region = np.divide(
        np.nansum(w * data, axis=0), total, out=grid.copy(), where=total > 0
    )
    wet = np.divide(
        (w[:, 0] * (data[:, 0] > 0)).sum(0),
        total[0],
        out=np.zeros(len(days)),
        where=total[0] > 0,
    )
    features = np.vstack(
        [
            np.sin(phase),
            np.cos(phase),
            grid,
            region,
            total,
            wet,
            rain.max(1),
            era.dew_point_2m.to_numpy().reshape(-1, 24).mean(1),
            era.shortwave_radiation.to_numpy().reshape(-1, 24).mean(1),
        ]
    ).T
    filled = x.copy()
    for k, y in enumerate(x):
        ok = np.isfinite(y)
        if ok.all():
            continue
        if ok.sum() < 180:
            raise ValueError("too little local training data")
        params = {
            "n_estimators": 160,
            "min_samples_leaf": 3,
            "random_state": 548 + k,
            "n_jobs": 2,
        }
        if k == 0:
            rainy = ok & (y > 0)
            if min(rainy.sum(), (ok & ~rainy).sum()) < 10:
                raise ValueError("insufficient wet/dry training data")
            classifier = ExtraTreesClassifier(**params).fit(features[ok], y[ok] > 0)
            amount = ExtraTreesRegressor(**params).fit(features[rainy], y[rainy])
            wet_prob = classifier.predict_proba(features[~ok])[:, 1]
            filled[k, ~ok] = np.where(
                wet_prob >= 0.5, amount.predict(features[~ok]), 0.0
            )
        else:
            residual = ExtraTreesRegressor(**params).fit(
                features[ok], y[ok] - grid[k, ok]
            )
            filled[k, ~ok] = grid[k, ~ok] + residual.predict(features[~ok])
    bad = filled[1] > filled[2]
    if (bad & np.isfinite(x[1]) & np.isfinite(x[2])).any():
        raise ValueError("inverted observations")
    mid = (filled[1] + filled[2]) / 2
    for k in [1, 2]:
        change = bad & np.isnan(x[k])
        filled[k, change] = np.where(np.isnan(x[3 - k]), mid, x[3 - k])[change]
    if not np.isfinite(filled).all() or not np.array_equal(
        filled[np.isfinite(x)], x[np.isfinite(x)]
    ):
        raise ValueError("missing prediction or changed observation")
    return filled, grid, region


def reconstruct(era, filled):
    out = era.copy()
    rain, low, high = filled
    t = era.temperature_2m.to_numpy().reshape(-1, 24)
    spread = np.ptp(t, axis=1)
    if np.any((spread == 0) & (high != low)):
        raise ValueError("no ERA5 diurnal temperature shape")
    u = (t - t.min(1)[:, None]) / np.where(spread > 0, spread, 1)[:, None]
    out["temperature_2m"] = (low[:, None] + u * (high - low)[:, None]).ravel()
    out["dew_point_2m"] = np.minimum(out.dew_point_2m, out.temperature_2m)
    p = era.precipitation.to_numpy().reshape(-1, 24).copy()
    wet = np.flatnonzero(p.sum(1) > 0)
    borrowed = (rain > 0) & (p.sum(1) == 0)
    if borrowed.any() and not len(wet):
        raise ValueError("no wet ERA5 template")
    for i in np.flatnonzero(borrowed):
        p[i] = p[wet[np.argmin(abs(wet - i))]]
    out["borrowed_rain_shape"] = np.repeat(borrowed, 24)
    out["precipitation"] = (
        p * (rain / np.where(p.sum(1) > 0, p.sum(1), 1))[:, None]
    ).ravel()
    if not np.allclose(out.precipitation.to_numpy().reshape(-1, 24).sum(1), rain):
        raise ValueError("daily water imbalance")
    return out


def produce(root, sid, first, last, offset, out):
    x, donors, site = load_inputs(root / "features.duckdb", sid, first, last)
    era = pd.concat(
        [
            hourly(root / "era5", sid, site.lat, site.lon, y, offset)
            for y in range(first, last + 1)
        ]
    )
    filled, grid, region = predict(x, donors, era)
    hours = reconstruct(era, filled)
    days = hours.index[::24]

    def mean(v):
        return np.asarray(v).reshape(-1, 24).mean(axis=1)

    angle = np.radians(hours.wind_direction_10m)
    bearing = (
        np.degrees(
            np.arctan2(
                mean(hours.wind_speed_10m * np.sin(angle)),
                mean(hours.wind_speed_10m * np.cos(angle)),
            )
        )
        % 360
    )
    climate = pd.DataFrame(
        {
            "date": days.date,
            "precip_mm": filled[0],
            "tmin_c": filled[1],
            "tmax_c": filled[2],
            "tdew_c": mean(hours.dew_point_2m),
            "solar_langley_day": mean(hours.shortwave_radiation) * 86400 / 41840,
            "wind_velocity_m_s": mean(hours.wind_speed_10m),
            "wind_direction_deg": bearing,
            "source_observed": False,
        }
    )
    out.mkdir(parents=True, exist_ok=False)
    for key, v, base, regional in zip(FIELDS, x, grid, region):
        climate[key + "_observed"] = np.isfinite(v)
        climate[key + "_era5"] = base
        climate[key + "_regional"] = regional
        hours[key + "_daily_observed"] = np.repeat(np.isfinite(v), 24)
    hours["utc_start"] = hours.index - pd.Timedelta(hours=offset)
    hours.rename_axis("local_standard_start").reset_index().to_parquet(
        out / "hourly.parquet", index=False
    )
    climate.to_parquet(out / "site.prn.parquet", index=False)
    pd.DataFrame(
        {
            "YYYYMMDD": days.strftime("%Y%m%d"),
            "PRECIP": x[0],
            "MIN_TEMP": x[1],
            "MAX_TEMP": x[2],
            "SO_RAD": climate.solar_langley_day,
        }
    ).to_csv(out / "masked.csv", index=False)
    info = {
        "station": sid,
        "first": first,
        "last": last,
        "utc_offset": offset,
        "lat": site.lat,
        "lon": site.lon,
        "elevation": site.elev,
        "donor_km": {s: km for s, (km, _) in donors.items()},
    }
    (out / "site.json").write_text(json.dumps(info, indent=2, allow_nan=False) + "\n")
    return climate


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=RAW)
    p.add_argument("--sid", default=PILOT)
    p.add_argument("--first", type=int, default=2019)
    p.add_argument("--last", type=int, default=2021)
    p.add_argument("--offset", type=int, required=True)
    p.add_argument("--out", type=Path, required=True)
    produce(**vars(p.parse_args()))
