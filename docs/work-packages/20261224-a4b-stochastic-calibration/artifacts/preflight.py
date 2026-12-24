"""A4b fixture checks only. No network, fitting, or access to real weather."""
from datetime import date, timedelta
from hashlib import sha256
import json
import math
from pathlib import Path

import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
A3 = HERE.parents[1] / "20261223-a3-observed-parquet/artifacts/inputs"
DAY = timedelta(days=1)


def check(condition, message):
    if not condition:
        raise ValueError(message)


def rejects(reason, operation):
    try:
        operation()
    except ValueError as error:
        if str(error) == reason:
            return
        raise
    raise AssertionError(f"accepted {reason}")


def coverage(start, end, dates, mask):
    check(len(dates) == len(mask) == (end - start).days, "wrong length")
    bad_months, bad_years = set(), set()
    pairs = 0
    for i, (day, valid) in enumerate(zip(dates, mask)):
        check(day == start + DAY * i, "wrong date")
        check(type(valid) is bool, "invalid mask")
        if not valid:
            bad_months.add((day.year, day.month))
            bad_years.add(day.year)
        elif i and mask[i - 1]:
            pairs += 1
    years = end.year - start.year
    return [len(dates), sum(mask), pairs, 12 * years - len(bad_months), years - len(bad_years)]


def normalize(source, values):
    check(all(math.isfinite(v) for v in values), "nonfinite")
    rain, low, high, solar, dew, a, b = values
    check(rain >= 0 and low <= high and solar >= 0, "invalid weather")
    if source == "prism":
        check(0 <= a <= b, "invalid VPD")
        return rain, low, high, solar, dew, a * 100, b * 100
    check(source == "gridmet" and 0 < a <= b <= 100, "invalid RH")
    return rain, low, high, solar * 0.0864, dew, a, b


def fixture(source, mapping, filename, year):
    data = pq.read_table(A3 / filename)
    fields = [mapping["date"], *mapping["columns"]]
    check(set(fields) <= set(data.column_names), "missing field")
    dates, mask, weather = [], [], []
    for row in data.select(fields).to_pylist():
        dates.append(row[mapping["date"]].date())
        values = [row[k] for k in mapping["columns"]]
        # These two A3 fixtures declare complete synthetic series.
        mask.append(None not in values)
        if mask[-1]:
            weather.append(normalize(source, values))
    counts = coverage(date(year, 1, 1), date(year + 1, 1, 1), dates, mask)
    expected = 366 if year == 2020 else 365
    check(counts == [expected, expected, expected - 1, 12, 1], "fixture counts")
    first = {"prism": (25.4, 0, 10, 8.368, -3, 150, 400),
             "gridmet": (25.4, 0, 10, 8.64, 0, 30, 90)}[source]
    check(weather[0] == first, "unit conversion")
    return dict(counts=counts, first=first, sha256=sha256((A3 / filename).read_bytes()).hexdigest())


def main():
    design = json.loads((HERE / "pilot.json").read_bytes())
    for site in design["sites"]:
        station = (ROOT / site["station"]).read_bytes()
        check(sha256(station).hexdigest() == site["sha256"], "station hash")
        tokens = station.splitlines()[1].replace(b"=", b" ").split()
        check((float(tokens[1]), float(tokens[3])) == (site["lat"], site["lon"]), "location")
    windows = {}
    for window in design["windows"]:
        start, end = map(date.fromisoformat, (window["start"], window["end_exclusive"]))
        days = [start + DAY * i for i in range(window["axis"])]
        counts = coverage(start, end, days, [True] * len(days))
        check(counts[:3] == [window[k] for k in ("axis", "expected_complete", "pairs_if_complete")],
              "window counts")
        windows[window["role"]] = counts
    check(design["windows"][0]["end_exclusive"] == design["windows"][1]["start"], "split")
    check(sum(c[2] for c in windows.values()) == 14608, "lag crosses split")

    start, end = date(2020, 1, 1), date(2021, 1, 1)
    days = [start + DAY * i for i in range(366)]
    valid = [True] * 366
    valid[59] = False
    check(days[59] == date(2020, 2, 29), "leap day")
    leap = coverage(start, end, days, valid)
    check(leap == [366, 365, 363, 11, 0], "leap mask")
    valid[0] = valid[-1] = False
    edges = coverage(start, end, days, valid)
    check(edges == [366, 363, 361, 9, 0], "window edges")
    rejects("wrong date", lambda: coverage(start, end, days[1:] + [end], valid))
    rejects("wrong date", lambda: coverage(start, end, days[:59] + days[58:59] + days[60:], valid))
    rejects("wrong length", lambda: coverage(start, end, days[:-1], valid[:-1]))
    rejects("invalid mask", lambda: coverage(start, end, days, [1] * 366))
    rejects("invalid VPD", lambda: normalize("prism", [0, 1, 2, 3, -1, 2, 1]))
    rejects("invalid RH", lambda: normalize("gridmet", [0, 1, 2, 3, -1, 10, 101]))
    rejects("nonfinite", lambda: normalize("prism", [0, 1, 2, math.nan, -1, 1, 2]))
    # The A3 example has TD == Tmin. Exercise a separate dry case.
    dry = normalize("gridmet", [0, 3.729, 12.89, 100, 0.652288, 30.13, 86.9])
    check(dry[4:] == (0.652288, 30.13, 86.9) and dry[4] < dry[1], "humidity changed")
    sources = design["sources"]
    rejects("missing field", lambda: fixture("prism", sources["prism"], "prism.prn.parquet", 2021))
    checks = {s: fixture(s, sources[s], sources[s]["fixture"], y)
              for s, y in [("prism", 2021), ("gridmet", 2020)]}
    print(json.dumps(dict(scope="synthetic_only", pilot_sha256=sha256((HERE / "pilot.json").read_bytes()).hexdigest(),
                          count_order=["axis", "valid", "pairs", "complete_months", "complete_years"],
                          complete_windows=windows, masked_leap=leap, masked_edges_and_leap=edges,
                          dry_gridmet=dry, fixtures=checks), indent=2))


if __name__ == "__main__":
    main()
