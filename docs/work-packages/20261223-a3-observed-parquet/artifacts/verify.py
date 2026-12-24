"""Offline independent A3 CLI/readback and hourly reconstruction audit."""
from datetime import date, timedelta
import hashlib
import json
import math
from pathlib import Path
import shutil
import subprocess
import tempfile
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import yaml

here = Path(__file__).resolve().parent
root = here.parents[3]
binary = root / "target/debug/cligen"
donor = root / "fixtures/mt-wilson-ca/ca046006.par"
manifest = json.loads((root / "docs/specifications/cli-parquet-v2.fields.json").read_text())
checks = []


def digest(data):
    return hashlib.sha256(data).hexdigest()


def es(t):
    return 611 * math.exp(17.3 * t / (237.3 + t))


def td(e):
    l = math.log(e / 611)
    return 237.3 * l / (17.3 - l)


def close(actual, expected):
    assert abs(actual - expected) < 5e-11, (actual, expected)


def phase(row, t, water=True):
    if not water:
        return None
    a, b = row["tmin_c"], row["tmax_c"]
    f = .5 if a == b else min(1., max(0., (t-a)/(b-a)))
    if row["humidity_method"] == "melodist_h4_v1":
        maximum = row["rhmax_pct"]
        value = maximum + f * (row["rhmin_pct"] - maximum)
        pressure = es(t) * value / 100
    else:
        minimum = row["vpdmin_pa"]
        value = minimum + f * (row["vpdmax_pa"] - minimum)
        pressure = es(t) - value
    if not math.isfinite(pressure) or pressure <= 0:
        raise ValueError(pressure)
    ratio = min(1., es(td(pressure)) / es(t))
    reference = es(t) if t > 0 else 611.15 * math.exp(22.452*t/(272.55+t))
    return value, pressure, ratio * reference


def read_alone(path):
    with tempfile.TemporaryDirectory() as tmp:
        single = Path(tmp) / "forcing"
        shutil.copyfile(path, single)
        file = pq.ParquetFile(single)
        table = file.read()
        keys = file.metadata.metadata
        assert keys[b"cligen.output_schema_version"] == b"2"
        assert keys[b"cligen.output_schema"] == manifest["output_schema"].encode()
        assert file.metadata.num_row_groups == 1
        for i, field in enumerate(manifest["fields"]):
            f = table.schema.field(i)
            assert f.name == field["name"] and f.nullable == field["nullable"]
            assert f.type == pa.type_for_alias(field["arrow_type"])
            assert f.metadata == {k.encode(): field[k].encode() for k in ("units", "description")}
            assert file.metadata.row_group(0).column(i).compression == "ZSTD"
        header = json.loads(keys[b"cligen.climate_header"])
        prov = json.loads(keys[b"cligen.provenance"])
        assert digest(keys[b"cligen.climate_header"]) == prov["diagnostics"]["climate_header_sha256"]
        assert prov["artifact"]["content_sha256"] is None
        rows = table.to_pylist()
        first = date(header["begin_year"], 1, 1)
        assert first + timedelta(days=len(rows)) == date(first.year+header["simulated_years"], 1, 1)
        assert len(table.schema) == len(manifest["fields"])
        for i, row in enumerate(rows):
            assert date(row["year"], row["month"], row["day_of_month"]) == first+timedelta(days=i)
            assert row["sim_day_index"] == i+1 and row["run_id"] == prov["effective_runspec_sha256"]
            assert row["station_parameter_set_sha256"] == prov["station"]["parameter_set_sha256"]
            assert row["generation_profile"] == "observed_parquet_v1"
            assert row["humidity_method"] == prov["effective_runspec"]["observed"]["humidity_method"]
            rh = row["humidity_method"] == "melodist_h4_v1"
            for key in ("rhmin_pct", "rhmax_pct", "vpdmin_pa", "vpdmax_pa"):
                assert (row[key] is not None) == (rh == key.startswith("rh"))
            for key in ("duration_h", "time_to_peak_fraction", "peak_intensity_ratio"):
                assert row[key] == float(np.float32(row[key]))
        assert sum(r["source_observed"] for r in rows) == prov["diagnostics"]["observed_days"]
        return rows, header, prov


def normals(h):
    # Independently replay the donor's REAL*4 pre-format expressions.
    lines = donor.read_text().splitlines()
    def month(i):
        return np.array(lines[i].split()[-12:], dtype=np.float32)
    assert h["station_id"] == lines[0][:41]
    assert h["version"] == float(np.float32(5.323))
    assert [h[k] for k in ("isim", "itemp", "igcode", "observed_years")] == [1, 0, 0, 40]
    for i, key in [(8, "monthly_tmax_c"), (9, "monthly_tmin_c")]:
        assert h[key] == ((month(i)-32)*np.float32(5/9)).tolist()
    assert h["monthly_solar_langley_per_day"] == month(12).tolist()
    days = np.array([31,28,31,30,31,30,31,31,30,31,30,31], dtype=np.float32)
    rain = days*month(7)/(1-month(6)+month(7))*month(3)*np.float32(25.4)
    assert h["monthly_precip_mm"] == rain.tolist()


def run(path, name, spec, log=False):
    config = path / "inp.yaml"
    config.write_text(yaml.safe_dump(spec, sort_keys=False))
    subprocess.run([binary, "run", config], check=True)
    cli = path / spec["output"]["cli"]
    parquet = path / spec["output"]["parquet"]
    rows, h, p = read_alone(parquet)
    normals(h)
    source = path / spec["observed"]["parquet"]
    assert digest(source.read_bytes()) == p["observed_input"]["input_sha256"]
    assert p["station"]["input_sha256"] == digest(donor.read_bytes())
    prov = Path(str(cli)+".provenance.json")
    quality = Path(str(cli)+".quality.json")
    sidecar = json.loads(prov.read_text())
    assert sidecar["artifact"]["content_sha256"] == digest(cli.read_bytes())
    assert dict(p, artifact=sidecar["artifact"]) == sidecar
    checks.append({"provenance-v2":p, "climate-header-v2":h, "runspec":spec})
    if spec["output"].get("quality", True):
        report = json.loads(quality.read_text())
        assert report["identity"]["provenance"] == sidecar
        assert report["process"]["qc_filter"] == spec.get("qc_filter", "faithful")
        assert report["par_convergence"]["observed_passthrough"]
        checks.append({"quality-report-s3-m3":report})
        posthoc = json.loads(subprocess.check_output([binary, "quality", cli, "--par", donor]))
        assert posthoc["quality_report_schema_version"] == 2
        normalized = dict(report, quality_report_schema_version=2, process=None,
                          identity=dict(report["identity"], provenance=None),
                          par_convergence=dict(report["par_convergence"], observed_passthrough=None))
        assert posthoc == normalized
    if log:
        print(name, len(rows), p["diagnostics"]["observed_days"], rows[0]["humidity_method"])
        for product in (cli, parquet, prov, quality):
            print(digest(product.read_bytes()), product.name)
    return rows, h, p


def check_examples(path):
    examples = {}
    for name in ("site", "gridmet", "daymet", "prism", "prism-vpd", "vp"):
        spec = yaml.safe_load((here/(name+".yaml")).read_text())
        rows, h, p = run(path, name, spec, True)
        examples[name] = rows
        assert h["simulated_years"] == 1
        if name == "vp":
            assert h["latitude_deg"] == 39.13545 and h["elevation_m"] == 2057.4
            assert rows[0]["precip_mm"] == .02 and rows[0]["duration_h"] > 0
            assert (p["diagnostics"]["typed_wet_days"],p["diagnostics"]["text_wet_days"]) == (1,0)
            print("First trace projection 2020-01-01", .02, "mm -> 0.0 mm, duration", rows[0]["duration_h"])
        else:
            assert h["latitude_deg"] == float(np.float32(34.23)) and h["elevation_m"] == 1740
        source = pq.read_table(path/spec["observed"]["parquet"]).to_pylist()
        for i, row in enumerate(rows):
            for key, binding in spec["observed"]["columns"].items():
                if key in ("date", "vp_pa"):
                    continue
                column = binding if isinstance(binding, str) else binding["column"]
                value = source[i][column]
                if isinstance(binding, dict):
                    value = {"K":value-273.15,"degF":(value-32)*5/9,"hPa":value*100,
                             "MJ/m2/day":value*(1e6/41840)}[binding["unit"]]
                assert row[key] == value, (name,i,key,value,row[key])
    for left, right in [("gridmet","site"), ("prism","prism-vpd")]:
        for x,y in zip(examples[left],examples[right]):
            for f in manifest["fields"][1:17]:
                assert x[f["name"]] == y[f["name"]]
    grid = examples["gridmet"][0]
    vpd = examples["prism-vpd"][0]
    for temp, expected in [(-1,511.0791266520),(0,549.9),(5,523.8821715488),(10,368.9567213929),(11,394.4671053705)]:
        close(phase(grid,temp)[1],expected)
    close(phase(vpd,5)[0],275)
    close(phase(vpd,5)[1],598.1369525813)
    print("All mapped values and matched storms identical. At 5 C H4 and VPD actual Pa",
          *(f"{phase(r,5)[1]:.10f}" for r in (grid,vpd)))


def synthetic(path):
    spec = yaml.safe_load((here/"site.yaml").read_text())
    spec.pop("simulation")
    spec["output"].update(overwrite=True, quality=False)
    spec.update(qc_filter="off", rng={"burn":17})
    obs = spec["observed"]
    obs["source"] = "arbitrary"
    obs["parquet"] = "daily.parquet"
    binding = obs["columns"]
    data = pq.read_table(path/"site.prn.parquet").to_pydict()
    data["day"] = [v.strftime("%Y-%m-%d") for v in data["day"]]
    data["rain_and_snow"] = [.123456789] + [0.]*365
    data["humidity_low"] = [0.5]*366
    data["humidity_high"] = [0.5]*366
    data["radiation"] = [8368000]*366
    data["speed"] = pa.array([1.25]*366, type=pa.float32())
    data["supplement"] = [None]*366
    for key in ["rhmin_pct", "rhmax_pct"]:
        binding[key] = dict(column=binding[key], unit="fraction")
    binding["solar_langley_day"] = dict(column="radiation",unit="J/m2/day")

    def emit():
        pq.write_table(pa.table(data),path/"daily.parquet",compression=None,row_group_size=99)
        return run(path,"synthetic",spec)

    rows, _, p = emit()
    for t,liquid,actual in [(-.01,305.2773516011,305.3233692410),(0,305.5,305.575),
                            (.01,305.7227919985,305.7227919985),(-10,142.7137836547,129.9362373140)]:
        result = phase(rows[0],t)
        close(result[1],liquid)
        close(result[2],actual)
    data["dew"] = [-12.3456789]*366
    swapped, _, _ = emit()
    assert rows[0]["precip_mm"] == .123456789 and rows[0]["solar_langley_day"] == 200.
    assert swapped[0]["tdew_c"] == -12.3456789 and phase(rows[0],5) == phase(swapped[0],5)
    prior_input = digest((path/"daily.parquet").read_bytes())
    data["speed"] = [1.87654321]*366
    wind, _, changed = emit()
    assert wind[0]["wind_velocity_m_s"] == 1.87654321
    assert changed["observed_input"]["input_sha256"] != prior_input
    assert wind[0]["run_id"] != swapped[0]["run_id"]
    binding.pop("tdew_c")
    midpoint, _, _ = emit()
    close(midpoint[0]["tdew_c"],td(es(5)*.5))
    binding["tdew_c"] = "dew"
    binding.pop("rhmin_pct")
    binding.pop("rhmax_pct")
    obs["humidity"] = "daily_tdew_v1"
    data["dew"] = [-5,2,12,-50]+[-5]*362
    data["high"][3] = data["low"][3] = -4
    daily, _, p = emit()
    for i, pair in enumerate([(34.2351079776,68.9103829567),(57.4091313056,100.),(100.,100.)]):
        close(daily[i]["rhmin_pct"],pair[0])
        close(daily[i]["rhmax_pct"],pair[1])
    assert daily[3]["rhmin_pct"] == daily[3]["rhmax_pct"] > 0
    assert [p["diagnostics"][k] for k in ("saturated_at_tmin","saturated_at_tmax")] == [2,1]
    binding.pop("tdew_c")
    obs["humidity"] = "daily_vp_v1"
    binding["vp_pa"] = "vapor"
    data["vapor"] = [500.]*366
    vapor, _, _ = emit()
    close(vapor[0]["rhmin_pct"],40.6551747950)
    close(vapor[0]["rhmax_pct"],81.8330605565)
    binding.pop("vp_pa")
    obs["humidity"] = "linear_vpd_v1"
    binding.update(vpdmin_pa="minimum",vpdmax_pa="maximum")
    data["high"] = [30.,30.,0.]+[10.]*363
    data["low"] = [0.]*366
    data["minimum"] = [150.,111.]+[150.]*364
    data["maximum"] = [400.,es(30)-500.]+[400.]*364
    dry, _, _ = emit()
    close(es(dry[1]["tdew_c"]),500.)
    assert phase(dry[1],15,water=False) is None
    try:
        phase(dry[1],15)
        raise AssertionError("negative pressure accepted")
    except ValueError as exc:
        close(exc.args[0],-225.9348111493)
    close(phase(dry[2],0)[1],336.)
    binding["tdew_c"] = "dew"
    spec["output"]["quality"] = True
    alternate, _, _ = emit()
    assert alternate[1]["tdew_c"] == 2 and phase(alternate[1],0) == phase(dry[1],0)
    print("Independent liquid/ice vectors, scalar isolation, saturation 2/1, dry midpoint and equal T passed")
    print("Uncompressed UTF8 dates, fraction, J/m2/day, Float32 wind, inline wind identity and QC off passed")
    spec["output"]["quality"] = False
    before = {f.name:digest(f.read_bytes()) for f in path.glob("site.cli*")}
    for key, bad in [("low",31.),("minimum",-1.),("maximum",0.),("speed",-1.),("bearing",361.),
                     ("radiation",-1.),("rain_and_snow",-1.),("dew",None),("day","2020-1-01")]:
        copy = {**data, key:[bad]+data[key][1:]}
        pq.write_table(pa.table(copy),path/"daily.parquet")
        cmd = subprocess.run([binary,"run",path/"inp.yaml"],capture_output=True)
        assert cmd.returncode and b"panicked" not in cmd.stderr, (key,cmd.stderr)
        assert before == {f.name:digest(f.read_bytes()) for f in path.glob("site.cli*")}
    print("Nine invalid data replacements preserved existing artifacts")



def long_span(path):
    spec = yaml.safe_load((here/"vp.yaml").read_text())
    spec["output"].update(overwrite=True, quality=False)
    spec["qc_filter"] = "off"
    start = date(1900, 1, 1)
    n = (date(2080, 1, 1)-start).days
    assert n == 65744
    data = {k: [v[0]]*n for k,v in pq.read_table(path/"vp.parquet").to_pydict().items()}
    data["day"] = [start+timedelta(days=i) for i in range(n)]
    data["rain"] = [0.]*n
    assert sum(data["measured"]) == n
    assert date(1900, 2, 28)+timedelta(days=1) == data["day"][59] == date(1900,3,1)
    assert date(2000,2,29) in data["day"]
    pq.write_table(pa.table(data),path/"vp.parquet",row_group_size=366)
    (path/"inp.yaml").write_text(yaml.safe_dump(spec))
    subprocess.run([binary,"run",path/"inp.yaml"],check=True)
    f = pq.ParquetFile(path/"vp.cli.parquet")
    assert [f.metadata.row_group(i).num_rows for i in range(f.num_row_groups)] == [65536,208]
    assert json.loads(f.metadata.metadata[b"cligen.climate_header"])["simulated_years"] == 180
    print("Gregorian [1900,2080) 65744/65744/0, output groups 65536 + 208, no PRN year cap")


with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)
    shutil.copyfile(donor,path/"station.par")
    for source in (here/"inputs").glob("*.parquet"):
        shutil.copyfile(source,path/source.name)
    check_examples(path)
    synthetic(path)
    long_span(path)
    subprocess.run(["python","-B",here/"verify_schemas.py"],input=json.dumps(checks).encode(),check=True)
    print("Envelope 3 metrics match post-hoc envelope 2 after removing run-only observations")
    print("Local Draft 2020-12 schema graph passed")
