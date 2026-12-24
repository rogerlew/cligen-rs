"""Supplemental row-group and upper saturation check, outside the seven controls."""
from pathlib import Path
import argparse
import json
import shutil
import subprocess
import tempfile

import pyarrow.parquet as pq

from check import DONORS, HERE, NAMES, ROOT, endpoints


def read(binary, profile):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copyfile(ROOT / "fixtures" / DONORS[0], work / "station.par")
        spec = (HERE / "continuous.yaml").read_text()
        spec = spec.replace("stochastic_parquet_v1", profile).replace("years: 31", "years: 200")
        spec = spec.replace("quality: true", "quality: false") + "qc_filter: off\n"
        (work / "inp.yaml").write_text(spec)
        subprocess.run([binary, "run", work / "inp.yaml"], check=True)
        assert not (work / "weather.cli.quality.json").exists()
        with pq.ParquetFile(work / "weather.cli.parquet") as file:
            assert [file.metadata.row_group(i).num_rows for i in range(file.num_row_groups)] == [
                65536, 7512
            ]
            provenance = json.loads(file.metadata.metadata[b"cligen.provenance"])
            return file.read(), (work / "weather.cli").read_bytes(), provenance


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("control", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    control, text, _ = read(args.control, "faithful_5_32_3")
    rows, candidate, prov = read(args.candidate, "stochastic_parquet_v1")
    assert candidate.replace(b" --generation-profile stochastic-parquet-v1", b"", 1) == text
    for name in NAMES[2:17]:
        assert control[name].equals(rows[name]), name
    warm_days = []
    cold_count = 0
    for index, row in enumerate(rows.to_pylist(), 1):
        assert row["sim_day_index"] == index
        low, high, cold, warm = endpoints(row["tmin_c"], row["tmax_c"], row["tdew_c"])
        assert abs(row["rhmin_pct"] - low) <= 1e-10
        assert abs(row["rhmax_pct"] - high) <= 1e-10
        cold_count += cold
        if warm:
            warm_days.append({k: row[k] for k in NAMES[3:7] + ["tmin_c", "tmax_c", "tdew_c"]})
    d = prov["diagnostics"]
    assert d["generated_days"] == rows.num_rows == 73048
    assert d["saturated_at_tmin"] == cold_count == 62946
    assert d["saturated_at_tmax"] == len(warm_days) == 1
    print(json.dumps(dict(diagnostics=d, warm_days=warm_days), indent=2))


if __name__ == "__main__":
    main()
