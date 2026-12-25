"""A4d admission, exact source windows and explicit masks."""

from calendar import monthrange
from datetime import date, datetime, timedelta
import json
from pathlib import Path
import subprocess
import sys

import numpy as np
import pyarrow.parquet as pq
from fetch import SITES, IDS, ROOT as TMP

HERE = Path(__file__).resolve().parent
C = HERE.parents[1] / "20261224-a4c-stochastic-joint/artifacts"
sys.path.insert(0, str(C))
from preflight import ARCH, B, KERNEL, DAY, check, sha, pinned


def encode(v):
    return (
        json.dumps(v, allow_nan=False, sort_keys=True, separators=(",", ":")) + "\n"
    ).encode()


def sealed(i, product, role):
    phase = "dev" if i < 2 else "fish"
    key = SITES[i]["id"] + "-" + product
    return json.loads(pinned(B / f"{phase}-{role}.json"))[key]


def solar(i):
    site = SITES[i]
    raw = subprocess.check_output([KERNEL, str(site["lat"])])
    check(
        sha(raw)
        == json.loads(pinned(B / "vectors.json"))["solar"][site["id"]]["sha256"],
        "solar drift",
    )
    return [None] + [float(s.split()[2]) for s in raw.splitlines()]


def companion(i):
    site = SITES[i]
    phase = "dev" if i < 2 else "fish"
    file = ARCH / "runs" / phase / "first" / (site["id"] + "-prism")
    seal = sealed(i, "prism", "seal")
    side = (file / "station.weather.json").read_bytes()
    data = file / "station.weather.parquet"
    check(
        sha(side) == seal["metadata_sha256"]
        and sha(data.read_bytes()) == seal["parquet_sha256"],
        "paired identities",
    )
    meta = json.loads(side)
    check(
        sha(Path(site["station"]).read_bytes()) == site["sha256"]
        and meta["site"] == site
        and meta["logical_sha256"] == seal["logical_sha256"],
        "donor drift",
    )
    return meta, pq.read_table(data).to_pylist()


def axis(start, end):
    return [start + j * DAY for j in range((end - start).days)]


def power(i):
    site = SITES[i]
    file = TMP / (site["id"] + ".json")
    info = json.loads(file.with_suffix(".meta").read_bytes())
    check(sha(file.read_bytes()) == info["sha256"], "POWER hash")
    raw = json.loads(file.read_bytes())
    header = raw["header"]
    check(
        raw["geometry"]["coordinates"][:2] == [site["lon"], site["lat"]]
        and header["time_standard"] == "LST"
        and header["fill_value"] == -999,
        "POWER binding",
    )
    data = raw["properties"]["parameter"]
    labels = [
        (datetime(2021, 1, 1) + timedelta(hours=h)).strftime("%Y%m%d%H")
        for h in range(43824)
    ]
    fields = dict(
        T2M="C", T2MDEW="C", RH2M="%", PRECTOTCORR="mm/hour", ALLSKY_SFC_SW_DWN="MJ/hr"
    )
    for k, u in fields.items():
        check(
            raw["parameters"][k]["units"] == u and list(data[k]) == labels,
            "POWER hourly axis or units",
        )
    array = np.array([list(data[k].values()) for k in fields], dtype=float).reshape(
        5, -1, 24
    )
    t, d, rh, rain, solar = array
    check(
        np.isfinite(array).all()
        and np.min(array) > -237.3
        and np.min(rain) >= 0
        and np.min(solar) >= 0
        and 0 < rh.min() <= rh.max() <= 100,
        "POWER field domain or fill",
    )
    text = "".join(f"{x}\n" for x in t.ravel())
    sat = np.fromstring(
        subprocess.check_output([KERNEL], input=text, text=True), sep=" "
    ).reshape(t.shape)
    deficit = sat * (1 - rh / 100.0)
    rows = np.column_stack(
        [
            rain.sum(1),
            t.min(1),
            t.max(1),
            solar.sum(1),
            d.mean(1),
            deficit.min(1),
            deficit.max(1),
            rh.min(1),
            rh.max(1),
        ]
    )
    return (
        axis(date(2021, 1, 1), date(2026, 1, 1)),
        rows.tolist(),
        dict(
            **info,
            header=header,
            geometry=raw["geometry"],
            hours=len(labels),
            units=fields,
            missing=[0] * 5,
        ),
    )


def ghcn(i):
    year = 2011 if i == 2 else 2021
    dates = axis(date(year, 1, 1), date(year + 5, 1, 1))
    station = IDS[i]
    file = TMP / (station + ".dly")
    columns = {k: {} for k in ["PRCP", "TMIN", "TMAX"]}
    flags = {k: 0 for k in columns}
    traces = 0
    for row in file.read_text().splitlines():
        y, m, k = int(row[11:15]), int(row[15:17]), row[17:21]
        if not (year <= y < year + 5 and k in columns):
            continue
        check(row[:11] == station and len(row) == 269, "station or record length")
        for j in range(monthrange(y, m)[1]):
            day = date(y, m, j + 1)
            x = row[21 + 8 * j : 29 + 8 * j]
            check(day not in columns[k], "duplicate GHCN")
            flags[k] += x[6] != " "
            good = int(x[:5]) != -9999 and x[6] == " "
            columns[k][day] = int(x[:5]) / 10 if good else None
            traces += int(good and k == "PRCP" and x[5] == "T")
    for col in columns.values():
        check(list(col) == sorted(col), "GHCN date reversal")
    rows = []
    rejected = []
    for dt in dates:
        x = [c.get(dt) for c in columns.values()]
        if None in x:
            rows.append(None)
        elif x[0] < 0 or x[1] > x[2]:
            rejected.append(str(dt))
            rows.append(None)
        else:
            rows.append(x)
    return (
        dates,
        rows,
        dict(
            station=station,
            sha256=sha(file.read_bytes()),
            traces=traces,
            missing_or_flagged={
                k: sum(c.get(dt) is None for dt in dates) for k, c in columns.items()
            },
            flags=flags,
            rejected=rejected,
            url=f"https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/{station}.dly",
        ),
    )


def pilot(i, product, role):
    r = sealed(i, product, role)
    src = ARCH / "normalized" / role / (SITES[i]["id"] + "-" + product + ".jsonl")
    check(sha(src.read_bytes()) == r["normalized_sha256"], "A4b binding")
    dates, rows = [], []
    for line in src.read_bytes().splitlines():
        dt, flag, available, v = json.loads(line)
        check(
            available == [True] * 7
            and flag == (dt not in r["rejected"]) == (v is not None),
            "mask drift",
        )
        dates.append(date.fromisoformat(dt))
        rows.append(v)
    check(
        len(dates) == r["axis"] and sum(v is not None for v in rows) == r["joint"],
        "pilot counts",
    )
    return (
        dates,
        rows,
        dict(
            sha256=r["normalized_sha256"], disposition=r["S0"], rejected=r["rejected"]
        ),
    )


def coverage(dates, rows):
    year = dates[0].year
    n = dates[-1].year + 1 - year
    check(
        dates == axis(date(year, 1, 1), date(year + n, 1, 1))
        and len(dates) == len(rows),
        "calendar",
    )
    missing = [d for d, v in zip(dates, rows) if v is None]
    mask = [v is not None for v in rows]
    return dict(
        first=str(dates[0]),
        last=str(dates[-1]),
        axis=len(rows),
        valid=sum(mask),
        pairs=sum(a and b for a, b in zip(mask, mask[1:])),
        months=12 * n - len({(d.year, d.month) for d in missing}),
        years=n - len({d.year for d in missing}),
        mask_sha256=sha(encode(mask)),
    )


def main():
    leap = axis(date(2024, 1, 1), date(2025, 1, 1))
    check(len(leap) == 366 and leap[59] == date(2024, 2, 29), "leap")
    x = [None if i in (0, 59, 365) else 1 for i in range(366)]
    test = coverage(leap, x)
    check(
        [test[k] for k in ("valid", "pairs", "months", "years")] == [363, 361, 9, 0],
        "edge mask",
    )
    report = {}
    for i, site in enumerate(SITES):
        meta, donors = companion(i)
        solar(i)
        entries = {}
        for name, (dates, rows, info) in [
            ("fit", pilot(i, "prism", "fit")),
            ("prism", pilot(i, "prism", "temporal_validation")),
            ("gridmet", pilot(i, "gridmet", "temporal_validation")),
            ("power", power(i)),
            ("ghcn", ghcn(i)),
        ]:
            counts = coverage(dates, rows)
            if name == "fit":
                check(
                    counts["valid"] == [10953, 10947, 10957][i]
                    and str(dates[-1]) == "2010-12-31",
                    "fit counts",
                )
                good = {d for d, v in zip(dates, rows) if v is not None}
                check(
                    [v["date"] for v in donors] == sorted(good)
                    and all(
                        v["lag_index"] == (j - 1 if v["date"] - DAY in good else None)
                        for j, v in enumerate(donors)
                    ),
                    "donor links",
                )
            else:
                check(
                    len(dates) == (1826 if name in ("power", "ghcn") else 3653)
                    and dates[0].year >= 2011,
                    "later dates",
                )
            payload = encode([[str(d), x] for d, x in zip(dates, rows, strict=True)])
            if name != "fit":
                (TMP / f"{i}-{name}.rows").write_bytes(payload)
            entries[name] = dict(**counts, source=info, rows_sha256=sha(payload))
            print(
                site["id"],
                name,
                *[counts[k] for k in ("axis", "valid", "pairs", "months", "years")],
            )
        report[site["id"]] = dict(inputs=entries, companion=meta["logical_sha256"])
    (TMP / "inputs.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
