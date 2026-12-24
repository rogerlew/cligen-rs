"""Offline v1 types, canonical bytes, frozen solar and rejection vectors."""

import json
import subprocess
from hashlib import sha256
import pyarrow as pa
from acquire import BASE, PILOT
from preflight import check, normalize, rejects, coverage
from datetime import date

COMPONENTS = ["midpoint", "range", "solar_ratio", "td", "moisture_min", "moisture_max"]
SCHEMA = pa.schema(
    [
        pa.field("date", pa.date32(), False),
        pa.field("rain_mm", pa.float64(), False),
        pa.field("wet", pa.bool_(), False),
        pa.field("wet_rank", pa.float64()),
        pa.field("lag_index", pa.int32()),
        pa.field("solar_max_mj", pa.float64(), False),
        *(pa.field("residual_" + name, pa.float64(), False) for name in COMPONENTS),
    ]
)


def encode(obj):
    return (
        json.dumps(
            obj,
            sort_keys=True,
            separators=(",", ":"),
            ensure_ascii=False,
            allow_nan=False,
        )
        + "\n"
    ).encode()


def digest(obj):
    return sha256(encode(obj)).hexdigest()


def solar(site):
    raw = subprocess.check_output([BASE / "kernel", str(site["lat"])])
    rows = [line.split() for line in raw.decode().splitlines()]
    check([int(x[0]) for x in rows] == list(range(1, 367)), "solar dates")
    return [None] + [float(x[2]) for x in rows], dict(
        sha256=sha256(raw).hexdigest(),
        vectors=[rows[i - 1] for i in (1, 59, 60, 61, 365, 366)],
    )


def check_td(scalar, reference):
    check(abs(scalar - reference) <= 1e-10, "unverified dew point")


def check_binding(actual, expected):
    check(actual == expected, "wrong partition")


def tests():
    for values, reason in [
        ([-1, 1, 2, 3, 4, 5, 6], "invalid weather"),
        ([0, 2, 1, 3, 4, 5, 6], "invalid weather"),
        ([0, 1, 2, -1, 4, 5, 6], "invalid weather"),
        ([0, 1, 2, 3, 4, 0, 5], "invalid RH"),
        ([0, 1, 2, 3, 4, 100, 99], "invalid RH"),
    ]:
        rejects(reason, lambda: normalize("gridmet", values))
    rejects("unverified dew point", lambda: check_td(3, 0.2))
    rejects(
        "wrong partition",
        lambda: check_binding(("gridmet", "fit"), ("gridmet", "temporal_validation")),
    )
    rejects(
        "wrong date",
        lambda: coverage(
            date(2000, 1, 1),
            date(2000, 1, 3),
            [date(2000, 1, 2), date(2000, 1, 1)],
            [True] * 2,
        ),
    )
    from sample import read, snap

    site = PILOT["sites"][0]
    file = BASE / "sample/1984/data.csv"
    from unittest.mock import Mock

    changed = Mock()
    changed.read_text.return_value = file.read_text().replace("(hPa)", "(Pa)")
    rejects(
        "PRISM fields/units",
        lambda: list(read(changed, 1984, [snap(site["lon"], site["lat"])])),
    )
    rejects("cell inventory", lambda: list(read(file, 1984, [snap(-116, 44)])))
    print(
        json.dumps(
            dict(
                schema=str(SCHEMA), solar={s["id"]: solar(s)[1] for s in PILOT["sites"]}
            ),
            indent=2,
        )
    )


if __name__ == "__main__":
    tests()
