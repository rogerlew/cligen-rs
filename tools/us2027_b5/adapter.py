"""Private transport of candidate slots through legacy fixed columns."""

import math

import numpy as np


def file_units(field, value):
    if field in ("p_mean", "p_sd"):
        return value / 25.4
    if field in ("tmax", "tmin", "dew"):
        return value * 1.8 + 32
    if field in ("sdmax", "sdmin"):
        return value * 1.8
    if field in ("solar", "solar_sd"):
        return value / 0.04184
    if field in ("ww", "wd") and not 0 <= value <= 1:
        raise ValueError("invalid probability")
    if field not in ("ww", "wd", "p_skew"):
        raise ValueError("unknown field")
    return value


def column(value):
    if math.isfinite(value):
        for places in (4, 3, 2):
            text = f"{value:6.{places}f}"
            if len(text) == 6:
                assert abs(float(text) - value) <= 0.5 * 10**-places + 1e-12
                return text.encode()
    raise ValueError("transport overflow")


def render(original, slots):
    from climate import RECORD, convert

    lines = original.splitlines(keepends=True)
    seen = set()
    loss = {}
    for row in slots:
        field, m, flag = row["field"], row["month"], row["final_flag"]
        key = (field, m)
        assert row["record"] == RECORD[field] and 1 <= m <= 12 and key not in seen
        seen.add(key)
        if flag == "E":
            assert row["final_value"] == row["historical"]
            continue
        if flag not in tuple("ABCD"):
            raise ValueError("unsupported slot")
        i = RECORD[field] - 1
        start = 8 + 6 * (m - 1)
        target = row["final_value"]
        raw = column(file_units(field, target))
        lines[i] = lines[i][:start] + raw + lines[i][start + 6 :]
        loss.setdefault(field, []).append(
            abs(float(convert(field, float(np.float32(float(raw))))) - target)
        )
    assert len(seen) == 144
    output = b"".join(lines)
    assert len(output) == len(original)
    return output, loss
