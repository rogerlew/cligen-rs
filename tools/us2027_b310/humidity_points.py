"""Compare only ADPT within the original development roster and dated NOAA links."""

import csv
import io
import json
from datetime import datetime
from zipfile import ZipFile

import model as m
import numpy as np
import pyarrow.parquet as pq
from acquire import AUDIT, BASE, PROOF
from calendar_window import DATES, preflight
from humidity_inputs import ROOT

# isort: split
from history import parse
from inputs import point_name


def labels(allowed):
    raw = m.verified(
        AUDIT,
        "ghcn_support.csv",
        "e335f2263a93850d114f7dd6f0fb8a57eba20b0220f9f37c89ada1c67760abcb",
    )
    pins = {
        (r["par"], r["cell"]): r["sha256"]
        for r in csv.DictReader(io.StringIO(raw.decode()))
    }
    ids = {key.encode() for key in allowed.values()}
    path = BASE / "mshr_enhanced.txt.zip"
    assert m.sha(path) == json.loads((AUDIT / "sources.json").read_bytes())[path.name]
    linked = {key: np.zeros(len(DATES), bool) for key in allowed.values()}
    with ZipFile(path) as archive:
        (name,) = archive.namelist()
        with archive.open(name) as file:
            for b in file:
                if b[239:259].strip() in ids and b[21:31].strip() == b"MMS":
                    h = parse(b, "ghcn")
                    if h["begin"] < "20260101" and h["end"] > "19960101":
                        lo, hi = [
                            (datetime.strptime(h[k], "%Y%m%d").date() - DATES[0]).days
                            for k in ("begin", "end")
                        ]
                        linked[h["ghcn"]][max(0, lo) : hi] = True
    return linked, pins


def adpt(raw, key, calendar):
    obs = np.full(len(DATES), np.nan)
    months = set()
    for line in raw.splitlines():
        if line[17:21] != b"ADPT" or not b"1996" <= line[11:15] <= b"2025":
            continue
        assert len(line) == 269 and line[:11] == key.encode()
        year, month = int(line[11:15]), int(line[15:17])
        j = (year - 1996) * 12 + month - 1
        assert 1 <= month <= 12 and j not in months
        months.add(j)
        for i, day in enumerate(np.flatnonzero(calendar.month == j)):
            a = 21 + i * 8
            v = int(line[a : a + 5])
            if (
                v != -9999
                and line[a + 6 : a + 7] == b" "
                and line[a + 5 : a + 6] != b"L"
            ):
                obs[day] = v / 10
    return obs


def run():
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    snap = m.Snapshot(True)
    clock = m.Calendar(True)
    linked, pins = labels(snap.allowed)
    out = {}
    for par, key in snap.allowed.items():
        name = point_name(snap.allowed, par)
        original = m.verified(BASE, name, snap.hashes[name])
        table = pq.ParquetFile(io.BytesIO(original)).read(
            columns=["date", "linked", "td"]
        )
        assert np.array_equal(table["date"].to_numpy(), m.AXIS)
        raw = m.verified(BASE, "obs/" + key + ".dly", pins[par, key])
        x = adpt(raw, key, clock)
        np.testing.assert_array_equal(x[: -m.TAIL], table["td"].to_numpy()[m.TAIL :])
        np.testing.assert_array_equal(
            linked[key][: -m.TAIL], table["linked"].to_numpy()[m.TAIL :]
        )
        x[~linked[key]] = np.nan
        if np.isfinite(x).any():
            out[par] = x
    np.savez(ROOT / "fit.npz", **out)
    print(
        "fit, ADPT sites, days, extension days",
        len(snap.allowed),
        len(out),
        sum(np.isfinite(x).sum() for x in out.values()),
        sum(np.isfinite(x[-m.TAIL :]).sum() for x in out.values()),
    )


if __name__ == "__main__":
    run()
