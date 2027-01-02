"""Standalone v3 transport example. Only argument is the climate file."""

from datetime import date, timedelta
import hashlib
import json
import math
from pathlib import Path
import struct
import sys

import pyarrow as pa
import pyarrow.parquet as pq


def sha(data):
    return hashlib.sha256(data).hexdigest()


def unique(items):
    result = dict(items)
    assert len(items) == len(result)
    return result


def read(path):
    table = pq.read_table(path)
    meta = pq.read_metadata(path).metadata
    assert meta[b"cligen.output_schema"] == b"org.openwepp.cligen.cli.parquet"
    assert meta[b"cligen.output_schema_version"] == b"3"
    assert meta[b"cligen.provenance_schema_version"] == b"6"
    assert meta[b"cligen.calendar"] == b"proleptic_gregorian"
    assert meta[b"cligen.precipitation_representation"] == b"parametric"
    header = meta[b"cligen.climate_header"]
    h = json.loads(header, object_pairs_hook=unique)
    raw = meta[b"cligen.provenance"].decode()
    p = json.loads(raw, object_pairs_hook=unique)
    e, d = p["effective_runspec"], p["diagnostics"]
    start = raw.index('"effective_runspec":') + len('"effective_runspec":')
    _, end = json.JSONDecoder().raw_decode(raw, start)
    identity = sha(raw[start:end].encode())
    assert (
        p["provenance_schema_version"] == 6
        and p["effective_runspec_sha256"] == identity
    )
    assert sha(header) == d["climate_header_sha256"]
    assert p["artifact"]["output_schema"] == dict(
        id="org.openwepp.cligen.cli.parquet", version="3"
    )
    assert (
        e["generation_profile"]
        == p["generation"]["profile"]
        == "observed_hourly_parquet_v1"
    )
    assert e["observed"]["input_sha256"] == p["observed_input"]["input_sha256"]
    assert p["generation"]["rng_scheme"] == "cligen_randn_5_32_3"
    assert e["burn"] == h["burn"] == p["generation"]["burn_per_stream"]
    assert e["hourly"]["method"] == "bounded_smooth_v1"
    assert e["hourly"]["seed_set"] == "cligen_5_32_3_block_data"
    offset = e["hourly"]["utc_offset_minutes"]
    assert -840 <= offset <= 840
    field = table.schema.field("hourly_air_c")
    assert not field.nullable and field.metadata[b"units"] == b"degree_Celsius"
    assert field.type == pa.list_(pa.field("element", pa.float64(), False), 24)
    first = date(h["begin_year"], 1, 1)
    limit = date(h["begin_year"] + h["simulated_years"], 1, 1)
    assert len(table) == (limit - first).days == p["actual"]["emitted_day_count"]
    digest = hashlib.sha256()
    observed = 0
    rows = table.to_pylist()
    for i, r in enumerate(rows):
        assert date(r["year"], r["month"], r["day_of_month"]) == first + timedelta(
            days=i
        )
        assert r["sim_day_index"] == i + 1 and r["run_id"] == identity
        assert r["generation_profile"] == e["generation_profile"]
        assert r["station_parameter_set_sha256"] == p["station"]["parameter_set_sha256"]
        assert r["humidity_method"] == e["observed"]["humidity_method"]
        rh = (r["rhmin_pct"], r["rhmax_pct"])
        vpd = (r["vpdmin_pa"], r["vpdmax_pa"])
        if r["humidity_method"] == "melodist_h4_v1":
            assert 0 < rh[0] <= rh[1] <= 100 and vpd == (None, None)
        else:
            assert r["humidity_method"] == "linear_vpd_v1" and rh == (None, None)
            assert 0 <= vpd[0] <= vpd[1] and math.isfinite(vpd[1])
        observed += r["source_observed"]
        air = r["hourly_air_c"]
        assert len(air) == 24 and all(map(math.isfinite, air))
        assert min(air) == r["tmin_c"] and max(air) == r["tmax_c"]
        digest.update(struct.pack("<24d", *air))
    assert digest.hexdigest() == d["hourly_air_sha256"]
    assert observed == d["observed_days"] and len(rows) - observed == d["masked_days"]
    return dict(header=h, provenance=p, rows=rows)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    json.dump(
        read(Path(sys.argv[1])), sys.stdout, allow_nan=False, separators=(",", ":")
    )
