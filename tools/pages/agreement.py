"""Fixed B3.1 agreement policy. No fitting or percentile calculation here."""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "docs/work-packages"
AUDIT = WORK / "20261224-us-2027-b1-b2/artifacts"
B3 = WORK / "20261224-us-2027-b3a-b3b/artifacts"
B4 = WORK / "20261224-us-2027-b4/artifacts"
sys.path.insert(0, str(B4))
from preflight import PINS

REFERENCE = ROOT / "docs/specifications/us-2027-agreement-v1.csv"
VERSION = "2027.b4.1"
POLICY = "us-2027-agreement-v1"
COMMIT = "ceb97eb219ae3998be0b6f256638c5fda132628a"
COLLECTION = "us-2027"
ORDER = "ABCDF"
SOURCES = ("prism", "gridmet", "daymet")
FIELDS = {
    "p_mean": ("Wet-day mean", "mm", 4),
    "p_sd": ("Wet-day SD", "mm", 5),
    "p_skew": ("Wet-day skew", "skew", 6),
    "ww": ("Wet after wet", "fraction", 7),
    "wd": ("Wet after dry", "fraction", 8),
    "tmax": ("Maximum temp.", "°C", 9),
    "tmin": ("Minimum temp.", "°C", 10),
    "sdmax": ("Max. temp. SD", "°C", 11),
    "sdmin": ("Min. temp. SD", "°C", 12),
    "solar": ("Solar energy", "MJ/m²/day", 13),
    "solar_sd": ("Solar SD", "MJ/m²/day", 14),
    "dew": ("Dew point", "°C", 16),
}
RATIOS = ((1, 16), (1, 9), (29, 144), (13, 48))
PASSES = ("first", "final")
FIXTURE = json.loads((B4 / "fixtures.json").read_bytes())
if not __debug__:
    raise RuntimeError("Run with assertions enabled")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def encode(value):
    return json.dumps(
        value, ensure_ascii=False, allow_nan=False, separators=(",", ":")
    ).encode()


def verified(path, expected):
    if path.resolve() != path.absolute() or sha(path.read_bytes()) != expected:
        raise ValueError(f"Input identity failed for {path.name}")
    return path


def inputs():
    for path, h in PINS.items():
        verified(ROOT / path, h)
    receipt = json.loads((B3 / "coverage.json").read_bytes())
    for key, h in receipt["audit"].items():
        verified(AUDIT / key, h)
    return receipt


def boundaries():
    path = verified(REFERENCE, PINS[REFERENCE.relative_to(ROOT)])
    with path.open() as f:
        rows = [
            (
                r["field"],
                int(r["month"]),
                int(r["n"]),
                *[float(r[c + "_max"]) for c in ORDER[:4]],
            )
            for r in csv.DictReader(f)
        ]
    table = {(k, m): (n, *cuts) for k, m, n, *cuts in rows}
    if len(rows) != 144 or set(table) != {(k, m) for k in FIELDS for m in range(1, 13)}:
        raise ValueError("Invalid reference keys")
    return table


def station(d, n, unresolved=False):
    if unresolved:
        return "U"
    if not 0 <= d <= n <= 144:
        raise ValueError("Invalid D denominator")
    if n == 0:
        return "E"
    for grade, (num, den) in zip(ORDER, RATIOS):
        if d * den <= n * num:
            return grade
    return "F"


def cell(flag, score, cuts):
    if flag in ("E", "U"):
        if score is not None:
            raise ValueError("Ineligible score")
        return flag
    if (
        flag not in tuple("ABCD")
        or score is None
        or not math.isfinite(score)
        or score < 0
    ):
        raise ValueError("Invalid eligible score")
    for grade, upper in zip(ORDER, cuts):
        if score <= upper:
            return grade
    return "F"


def movement(before, after):
    if before not in ORDER or after not in ORDER:
        return "retained" if before == after else "coverage"
    if before == after:
        return "unchanged"
    return "promoted" if ORDER.index(after) < ORDER.index(before) else "demoted"


def summarize(flags, unresolved):
    d = flags.count("D")
    e, u = flags.count("E"), flags.count("U")
    n = len(flags) - e - u
    if len(flags) != 144 or (not n and not unresolved and e != 144):
        raise ValueError("Incomplete station disposition")
    return [station(d, n, unresolved), d, n, e, u]


def comparable(flags, cells):
    """Count severe screens only where the field-month has an agreement grade."""
    eligible = [f for f, c in zip(flags, cells, strict=True) if c in ORDER]
    n, d = len(eligible), eligible.count("D")
    grade = station(d, n, "U" in flags)
    if grade == "E" and "S" in cells:
        grade = "S"
    return [grade, d, n, flags.count("E"), flags.count("U")]
