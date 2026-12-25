"""Generate strict parents first. Isolate failed traces, never substitute."""

import shutil
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor
from datetime import date

import numpy as np
import pyarrow.parquet as pq
from common import HERE, KEYS, STAGE, D, H, L, R, X, digest, read, save, sha

from fixtures import wind_tests

HAND = R / "harder-pomeroy-20261225/tahoe"
PROFILES = ["stochastic_parquet_v1", "stochastic_parquet_wepppy_k10_v1"]
CASES = [r["scenario"] for r in read(D / "manifest.json")] + [
    [3, 46, f, 17] for f in ("continuous", "k10")
]
EXPECTED = {
    119: (36012, 22),
    122: (36012, 22),
    132: (32313, 44),
    135: (32313, 44),
    0: (15592, 28),
}


def valid(w, speed, known=None):
    return (
        np.isfinite(w)
        and np.isfinite(speed)
        and speed >= 0
        and (0 <= w <= 360 or w == known)
    )


def trace(folder, stem, idx):
    day, ulp = EXPECTED[idx]
    path = folder / (stem + ".cli.parquet")
    arr = pq.read_table(path).to_pandas()
    w = arr.wind_direction_deg.to_numpy()
    angle = 360 + ulp / 32768
    assert (
        np.flatnonzero((w > 360) | (w < 0)).tolist() == [day - 1]
        and w[day - 1] == angle
    )
    assert np.isfinite(arr.select_dtypes("number")).all().all()
    assert (arr.tmax_c >= arr.tmin_c).all() and (
        arr[["solar_langley_day", "precip_mm", "wind_velocity_m_s"]] >= 0
    ).all().all()
    row = arr.iloc[day - 1]
    assert row.sim_day_index == day and valid(
        row.wind_direction_deg, row.wind_velocity_m_s, angle
    )
    text = (folder / (stem + ".cli")).read_text().splitlines()[14 + day]
    assert float(text[58:64]) == 360
    par = next(folder.glob("*.par"))
    north = par.read_text().splitlines()[17].split()[int(row.month) + 1]
    draws = read(folder / (stem + ".cli.quality.json"))["process"]["randn_draws"][5]
    bits = int(np.float32(angle).view("u4"))
    hits = subprocess.check_output(
        [X / "reader", str(draws), north, str(bits)], text=True
    ).splitlines()
    assert len(hits) == 1, hits
    return {
        "index": idx,
        "day": day,
        "raw": angle,
        "bits": hex(bits),
        "printed": 360,
        "draw_fx_g_th_deg": hits[0],
        "draws": draws,
        "station": digest(par),
        "spec": digest(folder / "inp.yaml"),
        "diagnostic": digest(path),
    }


def invoke(folder, spec):
    (folder / "inp.yaml").write_text(spec)
    run = subprocess.run(
        [X / "station-cligen", "run", "inp.yaml"],
        cwd=folder,
        capture_output=True,
        check=False,
    )
    log = run.stdout + run.stderr
    (folder / "messages").write_bytes(log)
    return run.returncode, log.decode().splitlines()


def diagnostic(folder, spec, idx, stem):
    path = folder / "diagnostic"
    path.mkdir()
    shutil.copy(next(folder.glob("*.par")), path)
    v1 = spec.replace(PROFILES[0], "faithful_5_32_3").replace(
        PROFILES[1], "wepppy_k10_v1"
    )
    assert invoke(path, v1)[0] == 0
    return trace(path, stem, idx)


def parent(job):
    root, idx = job
    i, years, family, burn = CASES[idx - 100 if idx else 36]
    profile = PROFILES[family == "k10"]
    folder = root / str(idx)
    folder.mkdir(parents=True)
    key = KEYS[i]
    tahoe = i == 3
    stem = "tahoe" if tahoe else "weather"
    name = key if tahoe else "station.par"
    par = folder / name
    shutil.copy(STAGE / key, par)
    assert digest(par) == read(HERE / "admission.json")["sites"][i]["par"]
    if tahoe:
        spec = (HAND / profile / "run.yaml").read_text()
        if idx == 0:
            burn = 0
            spec = spec.replace("burn: 17", "burn: 0")
    else:
        spec = (L / "a4d/first" / str(idx) / "inp.yaml").read_text()
    status, log = invoke(folder, spec)
    path = folder / (stem + ".cli.parquet")
    rec = {
        "index": idx,
        "scenario": [i, years, family, burn],
        "spec": sha(spec.encode()),
        "station": digest(par),
        "messages": digest(folder / "messages"),
    }
    if status:
        assert not path.exists() and log[-1].endswith("invalid weather domain")
        rec.update(parent_failure=log[-1], warnings=log[:-1])
        if idx in EXPECTED:
            assert f"day {EXPECTED[idx][0]}:" in log[-1]
            rec["wind"] = diagnostic(folder, spec, idx, stem)
        return rec
    assert idx != 0
    prov = read(folder / (stem + ".cli.provenance.json"))
    gen = prov["generation"]
    assert (
        gen["profile"],
        gen["burn_per_stream"],
        gen["qc_policy"],
        gen["interpolation"],
    ) == (profile, burn, "faithful", "fourier" if tahoe else "none")
    assert prov["station"]["input_sha256"] == digest(par)
    n = int(subprocess.check_output([X / "reader", "read", path]))
    y = 1980 if tahoe else 1
    assert n == (date(y + years, 1, 1) - date(y, 1, 1)).days
    text = folder / (stem + ".cli")
    assert digest(text) == prov["artifact"]["content_sha256"]
    quality = folder / (stem + ".cli.quality.json")
    rec.update(
        days=n,
        warnings=log,
        parquet=digest(path),
        text=digest(text),
        quality=digest(quality),
        parameter_set=prov["station"]["parameter_set_sha256"],
        retries=len(read(quality)["process"]["cap_give_ups"]),
    )
    if tahoe:
        for p in (path, text, quality, folder / "tahoe.cli.provenance.json"):
            assert digest(p) == digest(HAND / profile / p.name)
        assert rec["parquet"] == read(H / "check.json")[profile]["parquet"]
    return rec


if __name__ == "__main__":
    wind_tests(valid)
    assert np.float32(6.283185) * np.float32(57.296) == 360 + 45 / 32768
    assert digest(X / "station-cligen") == digest(L / "a4c/cligen")
    root = X / sys.argv[1] / "parents"
    if sys.argv[2] == "wind":
        old = [
            trace(L / "a4d/domain" / str(idx), "weather", idx)
            for idx in EXPECTED
            if idx
        ]
        zero = parent((root, 0))
        save(root / "wind.json", {"legacy": old, "tahoe": zero})
    else:
        assert read(root / "wind.json")["tahoe"]["wind"]["day"] == 15592
        with ProcessPoolExecutor(8) as pool:
            records = list(pool.map(parent, [(root, i) for i in range(100, 138)]))
        save(root / "manifest.json", records)
        print(
            [
                (r["index"], r["parent_failure"])
                for r in records
                if "parent_failure" in r
            ]
        )
