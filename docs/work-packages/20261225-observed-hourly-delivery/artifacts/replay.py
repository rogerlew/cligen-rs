"""Generate two identical projects plus an A3 control and identity mutations."""

from pathlib import Path
import json
import shutil
import subprocess
import sys
import tempfile

import duckdb
import jsonschema
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from referencing import Registry, Resource
import yaml

from decode import sha

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SPEC = ROOT / "docs/specifications"
H1 = HERE.parents[1] / "20261225-observed-hourly-contract/artifacts"
CLI = Path(sys.argv[1]).resolve()


def validate(name, value):
    registry = Registry()
    for stem in [
        "provenance-v1",
        "observed-parquet-v1",
        "provenance-v6",
        "climate-header-v2",
        "quality-report-s2-m3",
        "quality-report-s7-m3",
        "runspec",
    ]:
        schema = json.loads((SPEC / (stem + ".schema.json")).read_text())
        registry = registry.with_resource(schema["$id"], Resource.from_contents(schema))
        if stem == name:
            target = schema
    jsonschema.Draft202012Validator(target, registry=registry).validate(value)


def run(path, control=False, change=""):
    path.mkdir()
    shutil.copy(ROOT / "fixtures/mt-wilson-ca/ca046006.par", path / "station.par")
    y = yaml.safe_load((H1 / "inp.yaml").read_text())
    obs = y["observed"]
    for key, name in [("daily", obs["parquet"]), ("hourly", obs["hourly"]["parquet"])]:
        source = H1 / "inputs" / name
        if key == change:
            # Only physical serialization changes. Keep every weather value.
            pq.write_table(pq.read_table(source), path / name, compression="zstd")
        else:
            shutil.copy(source, path / name)
    if control:
        del obs["hourly"]
        y["generation_profile"] = "observed_parquet_v1"
    if change == "vpd":
        file = path / obs["parquet"]
        daily = pq.read_table(file)
        for key, value in [("vpdmin_pa", 20.0), ("vpdmax_pa", 100.0)]:
            obs["columns"][key] = key
            daily = daily.append_column(key, pa.array([value] * len(daily)))
        pq.write_table(daily, file)
        obs["humidity"] = "linear_vpd_v1"
    if change == "mapping":
        obs["hourly"]["air_temperature"]["column"] = "alternate"
    validate("runspec", y)
    if control or change:
        (path / "inp.yaml").write_text(yaml.safe_dump(y, sort_keys=False))
    else:
        shutil.copy(H1 / "inp.yaml", path / "inp.yaml")
    for action in ["validate", "run"]:
        subprocess.run(
            [CLI, action, "inp.yaml"], cwd=path, check=True, stdout=subprocess.DEVNULL
        )
    return {f.name: f.read_bytes() for f in path.glob("site.cli*")}


def verify(base):
    output = run(base / "one")
    assert output == run(base / "two")
    assert len(output) == 4
    print("identical replay")
    for name, data in sorted(output.items()):
        print(sha(data), len(data), name)
    alone = base / "alone"
    alone.mkdir()
    path = alone / "site.cli.parquet"
    path.write_bytes(output[path.name])
    decoded = json.loads(
        subprocess.check_output(
            [sys.executable, HERE / "decode.py", path.name], cwd=alone
        )
    )
    assert list(alone.iterdir()) == [path]
    h, p, rows = (decoded[k] for k in ["header", "provenance", "rows"])
    validate("climate-header-v2", h)
    validate("provenance-v6", p)
    text = json.loads(output["site.cli.provenance.json"])
    validate("provenance-v6", text)
    assert text["artifact"]["content_sha256"] == sha(output["site.cli"])
    assert text | {"artifact": p["artifact"]} == p
    e = p["effective_runspec"]
    for key, name in [
        ("observed", "daily.prn.parquet"),
        ("hourly", "hourly.parquet"),
        ("station", "station.par"),
    ]:
        assert e[key]["input_sha256"] == sha((base / "one" / name).read_bytes())
    print("original", p["effective_runspec_sha256"])
    print("hourly_air_sha256", p["diagnostics"]["hourly_air_sha256"])
    assert e["hourly"]["utc_offset_minutes"] == -480
    fields = json.loads((SPEC / "cli-parquet-v3.fields.json").read_text())["fields"]
    table = pq.read_table(path)
    assert len(fields) == len(table.schema)
    for f, expected in zip(table.schema, fields):
        assert (f.name, f.nullable) == (expected["name"], expected["nullable"])
        for key in ["description", "units"]:
            assert f.metadata[key.encode()].decode() == expected[key], f.name
    x = np.array([r["hourly_air_c"] for r in rows])
    np.testing.assert_array_equal(
        x,
        [
            r[0]
            for r in duckdb.read_parquet(str(path)).select("hourly_air_c").fetchall()
        ],
    )
    oracle = np.fromfile(H1 / "inputs/air.f64le", dtype="<f8").reshape(-1, 24)
    np.testing.assert_allclose(x, oracle, atol=5e-12, rtol=0)
    print("max absolute difference (C)", abs(x - oracle).max())
    original = run(base / "control", control=True)
    print(
        "daily control",
        sha(original["site.cli.parquet"]),
        len(original["site.cli.parquet"]),
    )
    assert (
        output["site.cli"].replace(
            b"observed-hourly-parquet-v1", b"observed-parquet-v1"
        )
        == original["site.cli"]
    )
    assert table.select(range(2, 23)).equals(
        pq.read_table(base / "control/site.cli.parquet").select(range(2, 23))
    )
    quality = json.loads(output["site.cli.quality.json"])
    validate("quality-report-s7-m3", quality)
    assert quality["identity"]["provenance"] == text
    control = json.loads(original["site.cli.quality.json"])
    for key in [
        "par_convergence",
        "interannual",
        "covariation",
        "tails",
        "process",
        "metrics_version",
    ]:
        assert quality[key] == control[key], key
    d = p["diagnostics"]
    for key in [
        "observed_days",
        "masked_days",
        "saturated_at_tmin",
        "saturated_at_tmax",
        "typed_wet_days",
        "text_wet_days",
    ]:
        assert d[key] == control["identity"]["provenance"]["diagnostics"][key]
        print(key, d[key])
    ids = {p["effective_runspec_sha256"]}
    for change in ["daily", "hourly", "mapping"]:
        result = run(base / change, change=change)
        identity = json.loads(result["site.cli.provenance.json"])[
            "effective_runspec_sha256"
        ]
        assert identity not in ids
        ids.add(identity)
        print(change, identity)
        assert table.select(range(1, 24)).equals(
            pq.read_table(base / change / path.name).select(range(1, 24))
        )
    vpd = run(base / "vpd", change="vpd")
    other = pq.read_table(base / "vpd" / path.name)
    assert vpd["site.cli"] == output["site.cli"]
    assert table.select([*range(2, 17), 22, 23]).equals(
        other.select([*range(2, 17), 22, 23])
    )
    assert other["rhmax_pct"].null_count == len(other)
    assert other["vpdmin_pa"].to_pylist() == [20.0] * len(other)
    assert other["vpdmax_pa"].to_pylist() == [100.0] * len(other)
    print("linear VPD retained supplied scalar, storms and hourly air")
    if len(sys.argv) == 3:
        export = Path(sys.argv[2])
        export.mkdir()
        shutil.copy(path, export)
        (export / "expected.json").write_text(
            json.dumps([rows[i] for i in (0, 1, 2, 3, 364, 365, 424, 730)], indent=2)
            + "\n"
        )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(tmp))
