"""Independent numerical and decision cross-check using the second run."""

from collections import defaultdict
import json

import numpy as np
import pyarrow.parquet as pq

from inputs import TMP, HERE, check, sha, SITES

root = TMP / "second"
decision = json.loads((HERE / "decision.json").read_bytes())
check(
    sha((root / "scores.jsonl").read_bytes()) == decision["scores_sha256"],
    "scores digest",
)
cases = list(map(json.loads, (root / "scores.jsonl").read_bytes().splitlines()))
scores = defaultdict(list)
names = ["tmin_c", "tmax_c", "td_c", "solar_mj"]
problems = 0
protected = 0


def targets(i):
    text = open(SITES[i]["station"]).readlines()
    values = []
    for field in ["TMIN AV", "TMAX AV", "DEW PT", "SOL.RAD"]:
        (line,) = [s for s in text if s.strip().startswith(field)]
        a = np.fromstring(line.split(field)[1], sep=" ")
        check(a.shape == (12,), "target")
        values.append(a * 0.04184 if field == "SOL.RAD" else (a - 32) / 1.8)
    return np.array(values).T


def verify_station(frame, i, x):
    monthly = (
        frame.groupby("month")[["tmin_c", "tmax_c", "tdew_c", "solar_langley_day"]]
        .mean()
        .to_numpy()
    )
    monthly[:, 3] *= 0.04184
    mae = np.abs(monthly - targets(i)).mean(axis=0)
    np.testing.assert_allclose(
        mae, np.array(x["station_mean_mae"])[[0, 1, 4, 3]], rtol=0, atol=1e-9
    )
    return mae


for r in cases:
    i, n, f, b = r["scenario"]
    j = r["index"]
    folder = root / str(j)
    if "parent_failure" in r:
        check(not (folder / "joint.study.parquet").exists(), "failed case has output")
        continue
    check(
        sha((folder / "monthly.json").read_bytes()) == r["monthly_sha256"],
        "monthly digest",
    )
    a = pq.read_table(folder / "weather.cli.parquet").to_pandas()
    c = pq.read_table(folder / "joint.study.parquet").to_pandas()
    for k in [
        "precip_mm",
        "duration_h",
        "time_to_peak_fraction",
        "peak_intensity_ratio",
        "wind_velocity_m_s",
        "wind_direction_deg",
    ]:
        check(a[k].to_numpy().tobytes() == c[k].to_numpy().tobytes(), f"{j} {k}")
    protected += len(c)
    delta = verify_station(c, i, r["a4c"]) - verify_station(a, i, r["a4a"])
    scores[SITES[i]["id"], n, f].append(delta)

    def sat(t):
        return 611 * np.exp(17.3 * t / (237.3 + t))

    bad = (sat(c.tmin_c) <= c.vpdmin_pa) | (sat(c.tmax_c) <= c.vpdmax_pa)
    check(int(bad.sum()) == r["a4c"]["nonpositive"], "pressure")
    problems += int(bad.sum())
    for tag in ("above", "below"):
        check((c.depth_category == tag).sum() == r["a4c"][tag]["n"], "amount")
    for product in ("power", "prism"):
        for field, values in r["errors"][product].items():
            check(all(0 <= d["months"] <= 12 for d in values), "month coverage")

for group in decision["groups"]:
    delta = np.median(scores[group["site"], group["years"], group["family"]], axis=0)
    np.testing.assert_allclose(
        delta, [group["station_delta"][k] for k in names], rtol=0, atol=1e-9
    )
    check(
        [k for k, d in zip(names, delta) if d > 0.5] == group["failed_station"],
        "gate disagreement",
    )
    check(group["station_pass"] == bool(max(delta) <= 0.5), "gate flag")
check(
    len(scores) == 12
    and protected == json.loads((HERE / "checks.json").read_bytes())["days"],
    "coverage",
)
print(
    json.dumps(
        dict(
            groups=len(scores),
            protected_days=protected,
            nonpositive=problems,
            failures=decision["failed_parents"],
            gate=decision["disposition"],
        ),
        indent=2,
    )
)
