"""Freeze continuous v1 controls or compare a stochastic climate v2 build."""
import argparse
import datetime as dt
import hashlib
import json
import math
from pathlib import Path
import shutil
import struct
import sys
import subprocess
import tempfile

import pyarrow as pa
import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
DONORS = ("new-meadows-id/id106388.par", "mt-wilson-ca/ca046006.par",
          "fish-springs-ut/ut422852.par", "jeogla-au/ASN00057011.par")
FIELDS = json.loads((ROOT / "docs/specifications/cli-parquet-v2.fields.json").read_bytes())
NAMES = [field["name"] for field in FIELDS["fields"]]
CASES = [
    ("continuous", 1, 31, None, 11322),
    ("k10", 1, 4, 17, 1461),
    ("k10", 100, 1, 0, 365),
    ("continuous", 400, 1, None, 366),
]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def spec(case, candidate):
    family, year, years, burn, _ = case
    template = (HERE / f"{family}.yaml").read_text()
    source = "1, years: 31" if family == "continuous" else "1, years: 4"
    text = template.replace(source, f"{year}, years: {years}")
    if burn is not None:
        text = text.replace("burn: 17", f"burn: {burn}")
    if not candidate:
        text = text.replace("stochastic_parquet_v1", "faithful_5_32_3")
        text = text.replace("stochastic_parquet_wepppy_k10_v1", "wepppy_k10_v1")
    return text


def generate(binary, station, case, candidate):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copyfile(station, work / "station.par")
        (work / "inp.yaml").write_text(spec(case, candidate))
        run = subprocess.run([binary, "run", "inp.yaml"], cwd=work, check=True,
                             capture_output=True)
        path = work / "weather.cli.parquet"
        if candidate:
            isolated = work / "standalone"
            isolated.mkdir()
            path = shutil.copyfile(path, isolated / "copy.cli.parquet")
        file = pq.ParquetFile(path)
        rows = file.read()
        assert rows.column_names == (NAMES if candidate else NAMES[:17])
        assert rows.num_rows == case[-1]
        footer = file.metadata.metadata
        assert footer[b"cligen.output_schema_version"] == (b"2" if candidate else b"1")
        prov = json.loads(footer[b"cligen.provenance"])
        quality = json.loads((work / "weather.cli.quality.json").read_bytes())
        text = (work / "weather.cli").read_bytes()
        companion = json.loads((work / "weather.cli.provenance.json").read_bytes())
        assert companion["artifact"]["content_sha256"] == sha(text)
        assert quality["identity"]["provenance"] == companion
        assert quality["metrics_version"] == 3
        if candidate:
            assert prov["provenance_schema_version"] == 5
            assert quality["quality_report_schema_version"] == 6
            assert prov["observed_input"] is None
            assert prov["generation"]["mode"] == "continuous"
            for field, expected in zip(rows.schema, FIELDS["fields"], strict=True):
                assert field.type == pa.type_for_alias(expected["arrow_type"])
                assert field.nullable == expected["nullable"]
                for key in ("units", "description"):
                    assert field.metadata[key.encode()].decode() == expected[key]
            header_bytes = footer[b"cligen.climate_header"]
            header = json.loads(header_bytes)
            diag = prov["diagnostics"]
            assert diag["climate_header_sha256"] == sha(header_bytes)
            assert header["station_id"] == diag["station_id"]
            assert header["station_id"].strip() == station.read_text().splitlines()[0][:40].strip()
            assert header["observed_years"] == diag["station_observed_years"]
            assert all(header[key] == val for key, val in diag["station_location"].items())
            assert (header["begin_year"], header["simulated_years"]) == case[1:3]
            assert header["command_echo"] == prov["effective_runspec"]["output"]["command_echo"]
            assert prov["artifact"]["content_sha256"] is None
            assert {**prov, "artifact": companion["artifact"]} == companion
            lines = text.splitlines()
            lat, lon, elev, years = map(float, lines[4].split()[:4])
            assert (round(header["latitude_deg"], 2), round(header["longitude_deg"], 2),
                    header["elevation_m"], header["observed_years"]) == (lat, lon, elev, years)
            printed = sum(float(line.split()[3]) > 0 for line in lines[15:15 + case[-1]])
            assert printed == diag["text_wet_days"]
            print(json.dumps(dict(station=station.name, case=case, run_id=prov["effective_runspec_sha256"],
                                  header_sha256=diag["climate_header_sha256"], text_sha256=sha(text),
                                  parquet_sha256=sha(path.read_bytes()), text_wet_days=printed,
                                  warnings=(run.stdout + run.stderr).decode().splitlines())), file=sys.stderr)
        return rows.to_pylist(), text, quality, prov, (run.stdout, run.stderr)


def pressure(temp):
    # Independent test oracle only. Production must use pinned libm.
    return 611 * math.exp(17.3 * temp / (237.3 + temp))


def endpoints(low, high, dew):
    cold, warm, vp = map(pressure, (low, high, dew))
    return (min(100., 100 * vp / warm), min(100., 100 * vp / cold),
            vp > cold, vp > warm)


def check_case(case, control, candidate):
    rows, text, quality, prov, messages = control
    daily = text.split(b"\n", 15)[15]
    family, year, _, burn, count = case
    if candidate:
        other, out_text, report, generated, out_messages = candidate
        assert out_messages == messages
        marker = b" --generation-profile "
        old = marker + b"wepppy-k10-v1" if family == "k10" else b""
        new = marker + generated["generation"]["profile"].replace("_", "-").encode()
        assert new in out_text and out_text.replace(new, old, 1) == text
        for field in ("process", "par_convergence", "interannual", "covariation", "tails"):
            assert report[field] == quality[field], field
        for key in ("rng_scheme", "burn_per_stream", "qc_policy", "mode", "interpolation"):
            assert generated["generation"][key] == prov["generation"][key]
    weather = hashlib.sha256()
    cold = warm = wet = 0
    start = dt.date(year, 1, 1)
    for i, row in enumerate(rows):
        assert row["sim_day_index"] == i + 1
        assert dt.date(row["year"], row["month"], row["day_of_month"]) == start + dt.timedelta(i)
        values = struct.pack("<10d", *(row[k] for k in NAMES[7:17]))
        weather.update(values)
        wet += row["precip_mm"] > 0
        lo, hi, c, w = endpoints(row["tmin_c"], row["tmax_c"], row["tdew_c"])
        cold += c
        warm += w
        if candidate:
            out = other[i]
            assert out["run_id"] == generated["effective_runspec_sha256"]
            assert out["generation_profile"] == ("stochastic_parquet_v1" if family == "continuous"
                                                   else "stochastic_parquet_wepppy_k10_v1")
            assert all(out[k] == row[k] for k in NAMES[2:7])
            assert struct.pack("<10d", *(out[k] for k in NAMES[7:17])) == values
            assert out["source_observed"] is False and out["humidity_method"] == "melodist_h4_v1"
            assert out["vpdmin_pa"] is None and out["vpdmax_pa"] is None
            assert 0 < out["rhmin_pct"] <= out["rhmax_pct"] <= 100
            for actual, expected in ((out["rhmin_pct"], lo), (out["rhmax_pct"], hi)):
                assert abs(actual - expected) <= 1e-10, (i, actual, expected)
    if candidate:
        diag = generated["diagnostics"]
        assert (diag["generated_days"], diag["observed_days"]) == (count, 0)
        assert (diag["saturated_at_tmin"], diag["saturated_at_tmax"]) == (cold, warm)
        assert diag["typed_wet_days"] == wet
    return dict(case=list(case), daily_sha256=sha(daily), weather_sha256=weather.hexdigest(),
                process_sha256=sha(json.dumps(quality["process"], sort_keys=True).encode()),
                wet=wet, saturated_at_tmin=cold, saturated_at_tmax=warm)


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("--candidate", type=Path)
    args = parser.parse_args()
    result = {}
    for donor in DONORS:
        station = ROOT / "fixtures" / donor
        runs = []
        for case in CASES if donor == DONORS[0] else CASES[:1]:
            baseline = generate(args.base.resolve(), station, case, False)
            candidate = generate(args.candidate.resolve(), station, case, True) if args.candidate else None
            runs.append(check_case(case, baseline, candidate))
        result[donor] = dict(station_sha256=sha(station.read_bytes()), runs=runs)
    if args.candidate:
        assert result == json.loads((HERE / "baseline.json").read_bytes())
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
