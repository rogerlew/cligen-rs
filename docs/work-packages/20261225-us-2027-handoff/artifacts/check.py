"""Verify generated Tahoe control pairs and copied Blackwood hillslope runs."""

import datetime
import hashlib
import json
import sys
import tomllib
from pathlib import Path

import pyarrow.parquet as pq


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(work):
    cli = work / "tahoe.cli"
    data = work / "tahoe.cli.parquet"
    prov = json.loads((work / "tahoe.cli.provenance.json").read_bytes())
    quality = json.loads((work / "tahoe.cli.quality.json").read_bytes())
    assert prov["artifact"]["content_sha256"] == sha(cli)
    assert quality["identity"]["content"]["station_source_sha256"] == sha(
        work / "ca048758.par"
    )
    table = pq.read_table(data)
    assert table.schema.metadata[b"cligen.output_schema_version"] == b"2"
    assert table.shape == (16802, 23)
    lines = cli.read_text().splitlines()[15 : 15 + 16802]
    dates = []
    for i, (r, line) in enumerate(zip(table.to_pylist(), lines, strict=True)):
        date = datetime.date(1980, 1, 1) + datetime.timedelta(days=i)
        stamp = date.year, date.month, date.day
        dates.append(stamp)
        assert (r["year"], r["month"], r["day_of_month"]) == stamp
        assert (int(line[6:12]), int(line[3:6]), int(line[:3])) == stamp
        assert r["generation_profile"] == work.name and r["source_observed"] is False
        assert 0 < r["rhmin_pct"] <= r["rhmax_pct"] <= 100
        assert r["vpdmin_pa"] is None and r["vpdmax_pa"] is None
        assert abs(float(line[12:18]) - r["precip_mm"]) <= 0.0501
        assert abs(float(line[-6:]) - r["tdew_c"]) <= 0.0501
    for mode in ("distributed", "standard"):
        deck = work / mode
        water = pq.read_table(
            deck / "out/interchange/H.wat.parquet",
            columns=["wepp_id", "year", "month", "day_of_month"],
        )
        seen = {195: set(), 417: set()}
        for r in water.to_pylist():
            seen[r["wepp_id"]].add((r["year"], r["month"], r["day_of_month"]))
        for hill, days in seen.items():
            spec = tomllib.loads((deck / f"p{hill}.run.toml").read_text())
            assert (
                spec["inputs"]["snow"]["precipitation_phase"] == "harder_pomeroy_hourly"
            )
            assert (deck / spec["inputs"]["climate"]).resolve() == cli.resolve()
            assert sorted(days) == dates
    return {
        "text": sha(cli),
        "parquet": sha(data),
        "generated_days": len(dates),
        "retry_cap_events": len(quality["process"]["cap_give_ups"]),
    }


if __name__ == "__main__":
    profiles = ("stochastic_parquet_v1", "stochastic_parquet_wepppy_k10_v1")
    print(json.dumps({p: check(Path(sys.argv[1]) / p) for p in profiles}, indent=2))
