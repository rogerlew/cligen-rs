"""Split by station, run the standard national screen and merge whole histories."""

import shutil
import subprocess
import sys
import time

import duckdb
import pandas as pd

from research.ghcn.hourly_source import ROOT

PARTS = 6


def screen(root):
    base = root / "national"
    base.mkdir(exist_ok=True)
    manifest = pd.read_csv(root / "manifest.csv")
    sizes = (
        pd.read_csv(root / "receipts.csv")
        .groupby("station")
        .reports.sum()
        .sort_values(ascending=False, kind="stable")
    )
    if (
        len(sizes) != 5543
        or sizes.sum() != 3690678711
        or set(manifest.station) != set(sizes.index)
    ):
        raise ValueError("incomplete inventory")
    partitions = []
    for i in range(PARTS):
        sub = base / f"part{i}"
        sub.mkdir(exist_ok=True)
        rows = manifest[manifest.station.isin(sizes.index[i::PARTS])]
        link = sub / "parquet"
        cache = (root / "parquet").resolve(strict=True)
        if not link.is_symlink() and not link.exists():
            link.symlink_to(cache)
        if not link.is_symlink() or link.resolve(strict=True) != cache:
            raise ValueError(f"wrong Parquet cache for {sub}")
        if not (sub / "manifest.csv").exists():
            rows.to_csv(sub / "manifest.csv", index=False)
        if not pd.read_csv(sub / "manifest.csv").equals(rows.reset_index(drop=True)):
            raise ValueError("station partition changed")
        partitions.append(sub)
    workers = []
    for sub in partitions:
        with (sub / "screen.log").open("a") as log:
            workers.append(
                subprocess.Popen(
                    [
                        sys.executable,
                        "-u",
                        "-m",
                        "research.ghcn.hourly_panels",
                        "--root",
                        str(sub),
                    ],
                    stdout=log,
                    stderr=subprocess.STDOUT,
                )
            )
    try:
        while any(w.poll() is None for w in workers):
            if shutil.disk_usage(root).free < 20 * 2**30:
                raise OSError("low disk")
            time.sleep(10)
    finally:
        for w in workers:
            if w.poll() is None:
                w.terminate()
            w.wait()
    if any(w.returncode for w in workers):
        raise RuntimeError("check part*/screen.log, then resume")


def merge(root):
    base = root / "national"
    dest = base / "panels.duckdb"
    temp = base / "panels.building"
    if dest.exists() or temp.exists():
        raise FileExistsError("inspect prior national build first")
    files = [base / f"part{i}" / "national/panels.duckdb" for i in range(PARTS)]
    if any(not p.is_file() or p.with_suffix(".duckdb.wal").exists() for p in files):
        raise RuntimeError("need all six closed databases")
    if shutil.disk_usage(root).free < sum(p.stat().st_size for p in files) + 16 * 2**30:
        raise OSError("low disk")
    expected = set(pd.read_csv(root / "manifest.csv").station)
    if len(expected) != 5543:
        raise ValueError("expected 5,543 unique stations")
    shutil.copyfile(files[0], temp)
    with duckdb.connect(str(temp)) as db:
        db.execute(
            "set threads=1;set memory_limit='1800MB';set preserve_insertion_order=true"
        )
        for path in files[1:]:
            sql_path = str(path).replace("'", "''")
            db.execute(f"attach '{sql_path}' as part (read_only)")
            for table in ["processed", "quality", "gaps", "panels"]:
                db.execute(f"insert into {table} select * from part.{table}")
            db.execute("detach part")
        if {
            s for (s,) in db.execute("select station from processed").fetchall()
        } != expected:
            raise ValueError("incomplete station screen")
        print(db.execute("select count(*) from targets").fetchone()[0], "joint targets")
    temp.replace(dest)


if __name__ == "__main__":
    screen(ROOT.resolve())
    merge(ROOT.resolve())
