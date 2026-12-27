"""Normalize US GHCNh report times to UTC interval starts for the research pilot."""

import pandas as pd

START = pd.Timestamp("1980-01-01")
STOP = pd.Timestamp("2026-01-01")


def normalize(frame, key):
    """Return accepted observations only. Never sum METAR running totals."""
    t = frame.ts
    v = pd.to_numeric(frame[key], errors="coerce")
    q = frame[key + "_Quality_Code"].fillna("")
    m = frame[key + "_Measurement_Code"].fillna("")
    source = frame[key + "_Source_Code"].fillna("")
    report = frame[key + "_Report_Type"].fillna("")
    # Source codes refer to NOAA GHCNh 1.1.0 tables 2 and 3.
    isd = source.isin(["313", "314", "315", "322", "335", "343", "344", "346"])
    syn = source.isin(["220", "221", "222", "223", "347", "348"])
    accepted = (
        (q == "")
        | (isd & q.isin(["0", "1", "4", "5", "9"]))
        | (syn & q.eq("1"))
        | (source.eq("345") & q.eq("0"))
    )
    good = accepted & v.notna() & (v != -9999)
    if key == "precipitation":
        metar = report.isin(["FM15", "FM16", "SA", "SAO"])
        # Discard unsupported report conventions for this pilot.
        ending = source.isin(["345", "382"]) & t.dt.minute.eq(0)
        good &= (
            (metar | ending)
            & (v >= 0)
            & (
                m.isin(["", "T"])
                | (source.eq("382") & m.eq("01"))
                | ((isd | syn) & m.eq("2"))
            )
        )
        bucket = t.dt.floor("h") - pd.to_timedelta(ending.astype(int), unit="h")
        # A failed final METAR invalidates the hour, even if an earlier partial total passed.
        reported = v.notna() & metar
        good &= ~metar | (
            t.eq(t.where(reported).groupby(bucket).transform("max"))
            & (t.dt.minute >= 45)
        )
    else:
        bucket = t.dt.round("h")
        if key == "relative_humidity":
            good &= v.between(0, 100)
        if key == "wind_direction":
            good &= v.between(0, 360)
        if key == "wind_speed":
            good &= v >= 0
    good &= (bucket >= START) & (bucket < STOP)
    table = pd.DataFrame(
        {"ts": t, "slot": bucket, "value": v, "distance": (bucket - t).abs()}
    )[good]
    order = ["slot", "ts"] if key == "precipitation" else ["slot", "distance", "ts"]
    table = table.sort_values(
        order,
        ascending=[True, False] if key == "precipitation" else [True, True, False],
    )
    return table.drop_duplicates("slot").set_index("slot").value


def interior(values):
    if values.empty:
        return values
    return values.reindex(
        pd.date_range(values.index.min(), values.index.max(), freq="h")
    )
