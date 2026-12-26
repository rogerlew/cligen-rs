"""Private scalar forcing adapter and paired, pinned Blackwood decks."""

import shutil
import subprocess
import tomllib
from concurrent.futures import ProcessPoolExecutor
from datetime import date, timedelta

import numpy as np
import pyarrow.parquet as pq
from common import HERE, STAGE, X, digest, read, save
from probe import BIN, DECK, pinned

DAYS = 16802
DATES = [date(1980, 1, 1) + timedelta(days=j) for j in range(DAYS)]
MODES = ["D", "HD", "S", "HS"]
HILLS = (195, 417)
ARMS = ["control", "center", "dew"]


def validate(line, original, arm):
    assert (
        len(line) == 70
        and line[:36] == original[:36]
        and line[53:64] == original[53:64]
    )
    if arm != "center":
        assert line[:64] == original[:64]
    a = list(map(float, line.split()))
    assert len(a) == 13 and np.isfinite(a).all()
    assert a[7] >= a[8] and a[12] <= a[7] and min(a[8], a[12]) > -237.3 and a[9] >= 0
    return a


def adapt(root, idx, arm):
    base = root / "parents" / str(idx)
    folder = root / "forest" / str(idx) / arm
    folder.mkdir(parents=True)
    rec = read(root / "parents/manifest.json")[idx - 100]
    original = base / "tahoe.cli"
    assert digest(original) == rec["text"]
    table = base / "tahoe.cli.parquet"
    expect = rec["parquet"]
    if arm != "control":
        table = root / arm / str(idx) / "joint.study.parquet"
        entry = next(x for x in read(root / arm / "manifest.json") if x["index"] == idx)
        expect = entry["seal"]["parquet_sha256"]
    assert digest(table) == expect
    data = pq.read_table(table)
    lines = original.read_text().splitlines(keepends=True)
    family = rec["scenario"][2]
    parent_profile = {
        "continuous": "stochastic_parquet_v1",
        "k10": "stochastic_parquet_wepppy_k10_v1",
    }[family]
    profile = parent_profile
    if arm != "control":
        profile = f"a4e_{arm}_v1"
        lines[4] = (
            lines[4][: lines[4].index("-r17")]
            + f"a4e_text_v1 {profile} parent {rec['parquet']}\n"
        )
    path = folder / "tahoe.cli"
    count = 0
    for j, (day, row) in enumerate(zip(DATES, data.to_pylist(), strict=True), 15):
        orig = lines[j].rstrip("\n")
        assert (row["year"], row["month"], row["day_of_month"]) == (
            day.year,
            day.month,
            day.day,
        )
        assert row["generation_profile"] == profile and not row["source_observed"]
        line = orig
        if arm != "control":
            assert 0 < row["rhmin_pct"] <= row["rhmax_pct"] <= 100
            assert (
                0 <= row["vpdmin_pa"] <= row["vpdmax_pa"]
                and min(row["vp_warm_pa"], row["vp_cold_pa"]) > 0
            )
            line = orig[:64] + f" {row['tdew_c']:5.1f}"
            if arm == "center":
                line = (
                    line[:36]
                    + f" {row['tmax_c']:5.1f} {row['tmin_c']:5.1f} {row['solar_langley_day']:3.0f}"
                    + "."
                    + line[53:]
                )
        a = validate(line, orig, arm)
        assert date(int(a[2]), int(a[1]), int(a[0])) == day
        for ix, key in [
            (3, "precip_mm"),
            (7, "tmax_c"),
            (8, "tmin_c"),
            (9, "solar_langley_day"),
            (12, "tdew_c"),
        ]:
            assert abs(a[ix] - row[key]) <= (0.500001 if ix == 9 else 0.050001)
        count += int(row["precip_mm"] > 0 and a[3] == 0)
        lines[j] = line + "\n"
    path.write_text("".join(lines))
    if arm == "control":
        assert digest(path) == rec["text"]
    shutil.copy(table, folder / table.name)
    shutil.copy(STAGE / "SOURCES.md", folder)
    save(
        folder / "forcing.json",
        {
            "profile": profile,
            "parent_profile": parent_profile,
            "scenario": rec["scenario"],
            "index": idx,
            "adapter": "a4e_text_v1" if arm != "control" else None,
            "station": rec["station"],
            "parent": rec["parquet"],
            "control_text": rec["text"],
            "full_precision": expect,
            "cli": digest(path),
            "method": digest(HERE / "forest.py"),
            "trace_to_zero": count,
            "days": DAYS,
            "consumer": "Forest 1.3.3 reads scalar TD only",
            "synthetic": True,
        },
    )
    return folder


def run(job):
    folder, mode = job
    deck = folder / mode
    deck.mkdir()
    suffix = ".standard" if mode.endswith("S") else ""
    for name in ["gwcoeff.txt", "pmetpara.txt"] + [
        f"p{h}.{ext}" for h in HILLS for ext in ("man", "slp", "sol")
    ]:
        (deck / name).write_bytes(pinned(DECK + name))
    for h in HILLS:
        text = (
            pinned(f"{DECK}p{h}{suffix}.run.toml")
            .decode()
            .replace(f'climate = "p{h}.cli"', 'climate = "../tahoe.cli"')
        )
        if mode.startswith("H"):
            text += '\nprecipitation_phase = "harder_pomeroy_hourly"\n'
        spec = tomllib.loads(text)
        assert spec["inputs"]["climate"] == "../tahoe.cli" and spec["years"] == 46
        assert spec.get("distributed_hydrology", False) == mode.endswith("D")
        snow = spec["inputs"]["snow"]
        assert snow.pop("precipitation_phase", "legacy_rst") == (
            "harder_pomeroy_hourly" if mode.startswith("H") else "legacy_rst"
        )
        assert snow == {"rst": -1.5, "newsnw": 100.0, "ssd": 250.0}
        (deck / f"p{h}.run.toml").write_text(text)
    save(deck / "deck.json", {p.name: digest(p) for p in deck.iterdir()})
    with (deck / "run.log").open("wb") as log:
        subprocess.run(
            [BIN, "hillslopes", "out", "p195.run.toml", "p417.run.toml"],
            cwd=deck,
            stdout=log,
            stderr=subprocess.STDOUT,
            check=True,
        )
    print(*deck.parts[-4:], flush=True)


if __name__ == "__main__":
    assert digest(BIN) == read(X / "probe/build.json")["forest"]
    jobs = []
    for name in ("first", "second"):
        for idx in (136, 137):
            for arm in ARMS:
                folder = adapt(X / name, idx, arm)
                jobs.extend((folder, m) for m in MODES)
    with ProcessPoolExecutor(8) as pool:
        list(pool.map(run, jobs))
