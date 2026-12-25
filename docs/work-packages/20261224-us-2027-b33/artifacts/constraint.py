"""B3.3: reconcile stationary occurrence with common-date precipitation depth."""

import calendar
import hashlib
import io
import json
import sys
from pathlib import Path

import numpy as np
import pandas as pd

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[1]
B3 = WORK / "20261224-us-2027-b3a-b3b/artifacts"
B6 = WORK / "20261224-us-2027-b5a-b6/artifacts"
sys.path[:0] = [str(B3), str(WORK.parents[1] / "tools/us2027_b5")]
from adapter import column, file_units
from climate import SCALE, P, convert
from develop import decide
from preflight import check

if not __debug__:
    raise RuntimeError("Enable assertions")
KEY = ["block", "par", "month"]
FIX = json.loads((HERE / "fixtures.json").read_bytes())
DIGEST = "f109bf902b296fe7dd2fdb1351143b49b8999cee041be181c602de3512b37649"
LENGTHS = np.array(
    [[calendar.monthrange(y, m)[1] for m in range(1, 13)] for y in range(1991, 2021)]
)


def load():
    assert check() == json.loads((HERE / "preflight.json").read_bytes())
    assert LENGTHS.sum() == 10958
    assert json.loads((B6 / "science.json").read_bytes())["fit.parquet"] == DIGEST
    path = Path.home() / ".local/share/cligen-rs/B6-1/science/fit.parquet"
    if path.resolve() != path:
        raise ValueError("unexpected input location")
    blob = path.read_bytes()
    if hashlib.sha256(blob).hexdigest() != DIGEST:
        raise ValueError("fit digest")
    return pd.read_parquet(
        io.BytesIO(blob), filters=[("method", "in", ["baseline", "common"])]
    )


def matched(frame, tag):
    sample = frame[frame.threshold == tag]

    def rows(method):
        return (
            sample[sample.method == method]
            .set_index([*KEY, "field"], verify_integrity=True)
            .sort_index()
        )

    b, d = rows("baseline"), rows("common")
    mask = ["years", "days", "bits", "point"]
    assert b[mask].equals(d[mask]) and (b.years >= 10).all()
    assert b.groupby(level=KEY)[mask[:3]].nunique().eq(1).all().all()

    def wide(series):
        x = series.unstack("field")[list(P)]
        assert np.isfinite(x.values).all()
        assert [
            len(x),
            x.index.unique("par").size,
            x.index.unique("block").size,
        ] == FIX["support"][tag]
        np.testing.assert_allclose(x.p_mean * x.wet, x.yield_mm)
        return x

    return wide(b.estimate), wide(d.estimate), wide(b.point)


def frequency(ww, wd):
    if not (
        np.isfinite(ww) & np.isfinite(wd) & (ww >= 0) & (ww <= 1) & (wd > 0) & (wd <= 1)
    ).all():
        raise ValueError("invalid transitions or zero wet frequency")
    return wd / (1 - ww + wd)


def implied(x):
    q = frequency(x.ww, x.wd)
    return x.assign(wet=q, yield_mm=q * x.p_mean)


def variants(b, d):
    split = b.assign(
        p_mean=d.p_mean, p_sd=d.p_sd, p_skew=d.p_skew, yield_mm=b.wet * d.p_mean
    )
    q = frequency(b.ww, b.wd)
    control = b.assign(p_mean=d.yield_mm / q, wet=q)
    control["yield_mm"] = control.p_mean * q
    candidate = control.assign(p_sd=d.p_sd, p_skew=d.p_skew)
    np.testing.assert_allclose(candidate.yield_mm, d.yield_mm, rtol=1e-13)
    return {
        "B3.1": b,
        "B3.2": d,
        "split": split,
        "B3.3": candidate,
        "mean_only": control,
    }


def score(arms, point):
    summary = {}
    scores = {}
    scales = pd.Series({k: SCALE[k] for k in P})
    for name, x in arms.items():
        error = x - point
        mae = error.abs().groupby(level="block").mean()
        scores[name] = mae.div(scales).mean(axis=1)
        result = {
            "scaled": scores[name].mean(),
            "bias": error.groupby(level="block").mean().mean().to_dict(),
            "mae": mae.mean().to_dict(),
            "p95": error.abs().quantile(0.95).to_dict(),
        }
        if name != "B3.1":
            long = pd.DataFrame(
                {
                    "point": point.stack(),
                    "first": arms["B3.1"].stack(),
                    "trial": x.stack(),
                }
            ).reset_index()
            gate = decide(long, P)
            np.testing.assert_allclose(
                [scores["B3.1"].mean(), result["scaled"]],
                [gate["scaled_before"], gate["scaled_after"]],
            )
            assert int((scores[name] < scores["B3.1"]).sum()) == gate["won"]
            for metric, mult, flag in [
                ("mae", 1.05, "mae_regressions"),
                ("p95", 1.1, "tail_regressions"),
            ]:
                assert (
                    sorted(
                        k
                        for k in P
                        if result[metric][k] > mult * summary["B3.1"][metric][k]
                    )
                    == gate[flag]
                )
            result["gate"] = gate
        summary[name] = result
    return summary


def rounded(x):
    fields = {}
    for k in P[:5]:
        v = np.array(
            [float(column(file_units(k, f))) for f in x[k]], np.float32
        ).astype(float)
        fields[k] = convert(k, v)
    return implied(x.assign(**fields))


def cyclic_occupancy(ww, wd):
    """Expected wet days per calendar month, at a repeating 30-year boundary."""
    q = frequency(ww, wd)
    rho = ww - wd
    steps = rho[None, :, :] ** LENGTHS[:, None, :]
    # Compose all 360 affine updates, then solve p_end = p_start.
    offset = np.zeros(len(q))
    for i in range(360):
        m = i % 12
        offset = q[:, m] + (offset - q[:, m]) * steps[i // 12, :, m]
    slope = steps.prod(axis=(0, 2))
    if (np.abs(slope) >= 1).any():
        raise ValueError("noncontracting annual cycle")
    start = offset / (1 - slope)
    prior = start
    total = np.zeros_like(q)
    for y, lengths in enumerate(LENGTHS):
        for m, days in enumerate(lengths):
            r = steps[y, :, m]
            delta = prior - q[:, m]
            total[:, m] += days * q[:, m] + delta * rho[:, m] * (1 - r) / (
                1 - rho[:, m]
            )
            prior = q[:, m] + delta * r
    np.testing.assert_allclose(start, prior, atol=1e-14)
    return total / len(LENGTHS)


def absolute(values):
    x = np.abs(np.asarray(values))
    return {"mean": x.mean(), "p95": np.quantile(x, 0.95), "max": x.max()}


def closure(candidate, target, threshold):
    lengths = LENGTHS.mean(axis=0)
    days = lengths[candidate.index.get_level_values("month") - 1]
    complete = target.unstack("month").dropna().index

    def annual(series):
        return series.unstack("month").loc[complete, range(1, 13)].to_numpy()

    result = {"complete_stations": len(complete)}
    for name, x in [("exact", candidate), ("readback", rounded(candidate))]:
        cycle = cyclic_occupancy(annual(x.ww), annual(x.wd))
        diff = cycle * annual(x.p_mean) - lengths * annual(target)
        result[name] = {
            "below_threshold": int((x.p_mean < threshold).sum()),
            "monthly_stationary_mm": absolute((x.yield_mm - target) * days),
            "monthly_cyclic_mm": absolute(diff),
            "annual_cyclic_mm": absolute(diff.sum(axis=1)),
        }
    return result


def run():
    frame = load()
    prior = json.loads((B6 / "errors.json").read_bytes())["tests"]
    output = {}
    for tag, t in [("positive", 0), ("mm1", 1)]:
        b, d, point = matched(frame, tag)
        arms = variants(b, d)
        stats = score(arms, point)
        old = prior["common_" + tag]
        np.testing.assert_allclose(
            [stats["B3.1"]["scaled"], stats["B3.2"]["scaled"]],
            [old["scaled_before"], old["scaled_after"]],
        )
        output[tag] = {
            "support": FIX["support"][tag],
            "original": stats,
            "implied": score({k: implied(x) for k, x in arms.items()}, point),
            "closure": closure(arms["B3.3"], d.yield_mm, t),
        }
    return output


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, indent=2, allow_nan=False))
