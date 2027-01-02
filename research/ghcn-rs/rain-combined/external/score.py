"""Independent scorer for one private WEPP breakpoint file per station.

The only exported data is a signed, all-or-nothing aggregate. The gate sends
a one-attempt key on stdin after the isolated station processes have exited.
"""
import csv
import datetime as dt
import hashlib
import hmac
import json
import math
from pathlib import Path
import sys


def require(test):
    if not test:
        raise ValueError("invalid comparison data")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rows(path, columns):
    with path.open(encoding="utf-8", newline="") as source:
        reader = csv.reader(source, strict=True)
        require(next(reader) == columns.split())
        for row in reader:
            require(len(row) == len(columns.split()))
            yield row


def depth(s):
    value = float(s)
    require(math.isfinite(value) and value >= 0)
    return value


def forecast_day(points):
    """Integrate a complete WEPP cumulative breakpoint day into 24 bins."""
    if not points:  # explicit zero-break day
        return [0.0] * 24
    a, p = points[0]
    require(len(points) >= 2 and 0 <= a < 24 and p == 0)
    amounts = [0.0] * 24
    for b, q in points[1:]:
        require(a < b <= 24 and p <= q and math.isfinite(q))
        for i in range(math.floor(a), math.ceil(b)):
            overlap = min(b, i + 1) - max(a, i)
            amounts[i] += (q - p) * overlap / (b - a)
        a, p = b, q
    require(math.isclose(math.fsum(amounts), p, rel_tol=1e-10, abs_tol=1e-10))
    return amounts


def intervals(path, dates):
    require(path.is_file() and not path.is_symlink() and path.stat().st_nlink == 1)
    with path.open(encoding="utf-8") as f:
        for _ in range(13):
            next(f)
        require(next(f).split()[:4] == ["Day", "Month", "Year", "Breaks"])
        next(f)
        for date in dates:
            record = next(f).split()
            require(len(record) == 10)
            d, m, y, n = map(int, record[:4])
            require(dt.date(y, m, d) == date and 0 <= n <= 10000)
            points = [tuple(map(depth, next(f).split())) for _ in range(n)]
            for hour, value in enumerate(forecast_day(points), start=1):
                end = dt.datetime.combine(date, dt.time()) + dt.timedelta(hours=hour)
                yield end.isoformat(), depth(value)
        require(not f.read().strip())


def table(path):
    result = {}
    for site, end, amount in rows(path, "site end_local rain_mm"):
        key = site, end
        require(key not in result)
        result[key] = depth(amount)
    return result


def manifest(root, req):
    require(digest(root / "truth.csv") == req["truth"])
    require(digest(root / "native.csv") == req["native"])
    truth = table(root / "truth.csv")
    require(truth.keys() == table(root / "native.csv").keys())
    require(len(truth) == req["hours"] and len({k[0] for k in truth}) == req["sites"])
    cases = "".join(f"{site},{end}\n" for site, end in sorted(truth))
    return truth, hashlib.sha256(cases.encode("ascii")).hexdigest()


def evaluate(truth, bundle, outputs):
    sites = {k[0] for k in truth}
    require({p.name for p in outputs.iterdir()} == sites)
    errors = []
    for site in sorted(sites):
        folder = outputs / site / "Output"
        require(not folder.is_symlink() and not folder.parent.is_symlink())
        cli, = folder.iterdir()
        require(cli.suffix == ".cli")
        dates = [dt.date.fromisoformat(row[0]) for row in rows(
            bundle / f"{site}.weather.csv",
            "date tmax_c tmin_c solar_mj_m2 wind_m_s wind_deg dewpoint_c")]
        pred = intervals(cli, dates)
        observed = rows(bundle / f"{site}.rain.csv", "end_local rain_mm")
        wet = matches = 0
        for (end, value), (stamp, visible) in zip(pred, observed, strict=True):
            require(end == stamp)
            if (site, end) in truth:
                require(visible == "")
                errors.append(value - truth.pop((site, end)))
            elif visible and depth(visible) >= 0.1:
                wet += 1
                matches += abs(value - depth(visible)) <= 0.051
        require(wet and matches * 10 >= wet * 9)
    require(not truth and errors)
    count = len(errors)
    return dict(bias=math.fsum(errors) / count, mae=math.fsum(map(abs, errors)) / count,
                rmse=math.sqrt(math.fsum(x * x for x in errors) / count))


def main(request, answers, bundle, outputs, destination, elapsed):
    key = sys.stdin.buffer.read()
    require(len(key) == 32)
    req = json.loads(request.read_bytes())
    truth, cases = manifest(answers, req)
    require(cases == req["keys"])
    metrics = evaluate(truth, bundle, outputs)
    receipt = dict(version=1, request_sha256=digest(request), method=req["method"],
                   status="ok", sites=req["sites"], hours=req["hours"],
                   elapsed_ms=elapsed, precip_mm=metrics)
    body = json.dumps(receipt, allow_nan=False, sort_keys=True).encode("utf-8")
    destination.write_bytes(hmac.digest(key, body, "sha256") + body)


if __name__ == "__main__":
    try:
        if sys.argv[1] == "--manifest":
            _, result = manifest(Path(sys.argv[2]), json.loads(Path(sys.argv[3]).read_bytes()))
            print(result)
        else:
            main(*map(Path, sys.argv[1:6]), int(sys.argv[6]))
    except (ValueError, OSError, RuntimeError, StopIteration, OverflowError):
        sys.exit(3)
