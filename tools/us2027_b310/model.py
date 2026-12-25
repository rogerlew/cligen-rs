"""Apply frozen B3.8 on either axis. Match native complete months first."""

import hashlib
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
import pandas as pd
from calendar_window import DATES, DAYMET, ROOT, preflight

WORK = ROOT / "docs/work-packages"
PROMOTION = WORK / "20261224-us-2027-b38-promotion/artifacts"
PROOF = WORK / "20261224-us-2027-b310/artifacts"
HOME = Path.home() / ".local/share/cligen-rs"
STORE = HOME / "B310-1"
sys.path[:0] = [str(ROOT / "tools" / n) for n in ("us2027_b38", "us2027_b5")]
from promote import catalog, joint, parameters

# isort: split
from adapter import render
from climate import GROUPS as METRICS
from climate import RECORD, SCALE, Stats, divide, legacy, rain_counts, rain_metrics
from inputs import SOURCES, Snapshot, digest, verified
from preflight import AXIS, DAYS

OLD = json.loads((PROMOTION / "releases.json").read_bytes())["2027.b6.2"]
ODDS = [OLD["recipe"][k] for k in ("odds_ww", "odds_wd")]
FIELDS = ("p", "low", "high", "solar", "td")
WINDOW = np.array(DATES, dtype="datetime64[D]")
TAIL = int((WINDOW[-1] - AXIS[-1]).astype(int))
LENGTHS = np.array([31, 28 + 8 / 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31])
GROUPS = {"P": ("p",), "T": ("high", "low"), "S": ("solar",), "H": ("td",)}


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


class Calendar:
    def __init__(self, updated):
        dates = WINDOW if updated else AXIS
        self.native = np.array(DAYMET) if updated else DAYS
        months = dates.astype("datetime64[M]").astype(int)
        self.month = months - months[0]
        self.index = self.month % 12
        self.first = np.flatnonzero(np.r_[True, np.diff(self.month) != 0])
        assert self.month[-1] == 359 and len(self.first) == 360
        assert np.array_equal(np.bincount(self.index) / 30, LENGTHS)

    def complete(self, series, daymet):
        valid = np.logical_and.reduce([np.isfinite(v) for v in series])
        if daymet:
            valid |= ~self.native
        return np.logical_and.reduceat(valid, self.first)


def moments(x, mask, days):
    index = calendar.index[mask]
    a = x[mask]
    mean = divide(np.bincount(index, weights=a, minlength=12), days)
    variance = divide(
        np.bincount(index, weights=(a - mean[index]) ** 2, minlength=12), days
    )
    return mean, np.sqrt(variance)


def sample(inputs, good, group):
    ids = list(inputs)
    mask = good[calendar.month]
    if 2 in ids:
        mask &= calendar.native
    days = np.bincount(calendar.index[mask], minlength=12)
    counts = None
    if group == "P":
        counts = np.array(
            [rain_counts(x[0], mask, False, calendar.index) for x in inputs.values()]
        )
        values = np.array([rain_metrics(c, days) for c in counts])
        for i, (x,) in enumerate(inputs.values()):
            wet = (x > 0) & mask
            lo, hi = np.full(12, np.inf), np.full(12, -np.inf)
            np.minimum.at(lo, calendar.index[wet], x[wet])
            np.maximum.at(hi, calendar.index[wet], x[wet])
            values[i, lo == hi, 1:3] = [0, np.nan]
    else:
        values = []
        for row in inputs.values():
            stats = [moments(x, mask, days) for x in row]
            values.append(np.array(stats).transpose(1, 0, 2).reshape(-1, 12).T)
        values = np.array(values)
        if group == "H":
            values = values[:, :, :1]
    years = good.reshape(30, 12)
    bits = (years * (1 << np.arange(30))[:, None]).sum(axis=0)
    return Stats(ids, years.sum(axis=0), bits, days, values, counts)


def common_sample(grids, group):
    columns = GROUPS[group]
    inputs = {i: [r[x] for x in columns] for i, r in grids.items() if columns[0] in r}
    if not inputs or (group == "P" and len(inputs) != 3):
        return None
    good = np.logical_and.reduce(
        [calendar.complete(v, i == 2) for i, v in inputs.items()]
    )
    return inputs, good, sample(inputs, good, group)


def estimate(grids, delta, group):
    result = common_sample(grids, group)
    if result is None:
        return None
    inputs, good, main = result

    def predict(st):
        if group != "P":
            return st.blend(delta)
        return parameters(st.blend(delta, "rain"), st.counts, st.values, ODDS)

    target = predict(main)
    if group == "P":
        x = target[main.ok(24)]
        joint.valid(*x[:, [3, 4, 5, 0]].T, 0)
        np.testing.assert_allclose(x[:, 0] * x[:, 5], x[:, 6], rtol=1e-13)
    split = np.full_like(target, np.nan)
    if updated:
        left, right = [
            sample(inputs, good & (np.arange(360) // 180 == i), group) for i in (0, 1)
        ]
        ok = left.ok(8, 10) & right.ok(8, 10)
        split[ok] = (predict(right) - predict(left))[ok]
    return main, target, split


def load_extensions():
    extensions = []
    for source in SOURCES:
        path = STORE / (source + ".npy")
        assert (
            sha(path) == json.loads((PROOF / (source + ".json")).read_bytes())["sha256"]
        )
        extensions.append(np.load(path, mmap_mode="r"))
    return extensions


def shift_window(grids, extensions, i):
    for j, row in grids.items():
        for key, x in row.items():
            row[key] = np.concatenate((x[TAIL:], extensions[j][i, FIELDS.index(key)]))


def station(i):
    par = snapshot.keys[i]
    site = snapshot.stations[par]
    raw, grids, delta, point, reads = snapshot.load(par)
    assert point is None
    if updated:
        shift_window(grids, extensions, i)
    slots, native = calculate(site, raw, grids, delta)
    return par, reads, slots, native


def calculate(site, raw, grids, delta):
    par = site["par"]
    unresolved = bool(catalog.unresolved(site))
    hist = legacy(raw)
    slots = []
    native = np.full((12, 4, 3), np.nan)
    for group in GROUPS:
        names = [k for k in METRICS[group] if k in RECORD]
        result = None if unresolved else estimate(grids, delta, group)
        if result is not None:
            st, prediction, split = result
            use = st.ok(24)
            spread = (
                np.ptp(st.adjusted(delta), axis=0)
                if len(st.ids) > 1
                else np.full_like(prediction, np.nan)
            )
            terrain = (
                prediction - st.blend(delta, terrain=False)
                if group == "T"
                else np.zeros_like(prediction)
            )
            if len(st.ids) == 3 and group in ("P", "T"):
                a, b = (0, 2) if group == "P" else (2, 4)
                index = [6, 5] if group == "P" else [0, 1]
                native[:, a:b] = st.values[:, :, index].transpose(1, 2, 0)
                if group == "P":
                    native[:, a:b] *= LENGTHS[:, None, None]
        for j, k in enumerate(names):
            flags = np.full(12, "U" if unresolved else "E")
            scores = np.full(12, np.nan)
            values = hist[k].copy()
            if result is not None:
                discrepancy = np.fmax(spread[:, j], np.abs(terrain[:, j]))
                if not agreement_only:  # Replay the original release exactly.
                    discrepancy = np.fmax(discrepancy, np.abs(split[:, j]))
                score = discrepancy / SCALE[k]
                limited = (
                    (len(st.ids) < 2)
                    | (site["location"] != "candidate")
                    | np.isnan(split[:, j])
                )
                flags[use] = catalog.grade(
                    score,
                    np.zeros(12),
                    limited,
                    "elevation" in site["location"].split("|"),
                )[use]
                scores[use] = score[use]
                values[use] = prediction[use, j]
            for m in range(12):
                slots.append(
                    {
                        "field": k,
                        "record": RECORD[k],
                        "month": m + 1,
                        "historical": hist[k][m],
                        "final_flag": flags[m],
                        "final_value": values[m],
                        "score": scores[m],
                        "years": st.years[m] if result else 0,
                        "bits": st.bits[m] if result else 0,
                    }
                )
    if not updated:
        if unresolved:
            assert par not in baseline
        else:
            data, _ = render(raw, slots)
            assert digest(data) == baseline[par]["par"], par
        slots = []
    return slots, native


def run(task, out):
    global snapshot, calendar, updated, extensions, baseline, agreement_only
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    assert task in ("baseline", "update", "agreement")
    assert np.array_equal(AXIS[TAIL:], WINDOW[:-TAIL])
    assert np.array_equal(DAYS[TAIL:], DAYMET[:-TAIL])
    assert out.resolve().is_relative_to(STORE)
    out.mkdir()
    snapshot = Snapshot(False)
    agreement_only = task == "agreement"
    updated = task != "baseline"
    calendar = Calendar(updated)
    baseline = json.loads(
        verified(
            HOME / "B38-promotion/stage/2027.b6.2", "manifest.json", OLD["manifest"]
        )
    )["stations"]
    if updated:
        extensions = load_extensions()
    reads = {}
    native = []
    rows = []
    with ProcessPoolExecutor(6) as pool:
        for par, access, slots, values in pool.map(
            station, range(len(snapshot.keys)), chunksize=6
        ):
            reads.update(access)
            native.append(values)
            rows.extend({"par": par, **slot} for slot in slots)
    from develop import save_json

    save_json(out / "grid_reads.json", reads)
    assert sha(out / "grid_reads.json") == OLD["recipe"]["grid_reads.json"]
    np.save(out / "native.npy", native)
    print("grid inputs", len(reads))
    if not updated:
        print("identical .par files", len(baseline))
        return
    frame = pd.DataFrame(rows)
    assert len(frame) == 2765 * 144
    frame.to_parquet(out / "parameters.parquet", index=False, compression="zstd")
    print(frame.final_flag.value_counts())


if __name__ == "__main__":
    run(sys.argv[1], Path(sys.argv[2]))
