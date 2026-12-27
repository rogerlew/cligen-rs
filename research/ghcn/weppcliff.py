"""Run only in the separate WEPPCLIFF environment. No truth or derived weather as input."""

import argparse
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pandas as pd

REF = "a82362114d495c7d41c1ff1f18c5853e905b9970"


def run(repo, out):
    head = subprocess.check_output(
        ["git", "-C", repo, "rev-parse", "HEAD"], text=True
    ).strip()
    if head != REF or subprocess.check_output(
        ["git", "-C", repo, "status", "--porcelain", "Source", "priors"]
    ):
        raise ValueError("use a clean WEPPCLIFF source tree at " + REF)
    sys.path.insert(0, str(repo.resolve()))
    from Source.weppcliff_impute.experiment_matrix.engines import run_panel_engine

    panel = pd.read_csv(out / "masked.csv", dtype={"YYYYMMDD": str})
    site = json.loads((out / "site.json").read_text())
    names = ["PRECIP", "MIN_TEMP", "MAX_TEMP", "SO_RAD"]
    result = run_panel_engine(
        "midastouch_post_cluster",
        panel.copy(),
        panel.copy(),
        names,
        seed=42,
        lat=site["lat"],
        io=20,
    )
    if result.cluster_mode != "post":
        raise ValueError("unsafe clustering")
    result.imputed[["YYYYMMDD", *names]].to_csv(out / "weppcliff.csv", index=False)

    # Use the upstream L3 and L4 daily stages. No invented storm breakpoints.
    from Source.config import WeppcliffConfig
    from Source.phigi.l3_daily import impute_daily_temperature
    from Source.phigi.l4_precip_hurdle import (
        impute_precip_hurdle,
        impute_wet_event_characteristics,
    )
    from Source.weppcliff_impute.temporal import apply_temporal_neighbor_blend

    cfg = WeppcliffConfig(gf="phigi", lat=site["lat"], lon=site["lon"], seed=42)
    panel["CLUSTER"] = panel.YYYYMMDD.str[4:6].astype(int)
    panel["EVENT"] = np.where(
        panel.PRECIP.isna(), np.nan, (panel.PRECIP > 0).astype(float)
    )
    params = {"lat_deg": site["lat"], "elev_m": site["elevation"], "config": cfg}
    t = impute_daily_temperature(panel, panel.YYYYMMDD, **params)
    t = apply_temporal_neighbor_blend(panel, t)
    events, pcp = impute_precip_hurdle(t, panel.copy(), panel.YYYYMMDD, **params)
    wet = events.EVENT == 1
    amounts = impute_wet_event_characteristics(
        pcp.loc[wet], lat_deg=site["lat"], rng=np.random.default_rng(42)
    )
    t["PRECIP"] = pcp.PRECIP
    t.loc[wet, "PRECIP"] = amounts.PRECIP
    t[["YYYYMMDD", *names]].to_csv(out / "phigi_daily.csv", index=False)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("repo", type=Path)
    ap.add_argument("out", type=Path)
    run(**vars(ap.parse_args()))
