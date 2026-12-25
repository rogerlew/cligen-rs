"""Exercise the printed files through the pinned generator in isolated runs."""

import hashlib
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(path):
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        (tmp / "input.par").write_bytes(path.read_bytes())
        (tmp / "run.yaml").write_text("""cligen_runspec: 1
station: {par: input.par}
mode: continuous
simulation: {begin_year: 1, years: 10, interpolation: none}
rng: {burn: 0}
generation_profile: faithful_5_32_3
qc_filter: faithful
output: {cli: run.cli, quality: true}
""")
        subprocess.run(
            [binary, "run", "run.yaml"],
            cwd=tmp,
            check=True,
            stdout=subprocess.DEVNULL,
            timeout=60,
        )
        cli = tmp / "run.cli"
        days = [
            x
            for line in cli.read_text().splitlines()
            if len(x := line.split()) == 13 and x[0].isdigit()
        ]
        assert len(days) == 3652 and all(float(x[3]) >= 0 for x in days)
        audit = json.loads((tmp / "run.cli.quality.json").read_bytes())
        content = audit["identity"]["content"]
        assert content["station_source_sha256"] == sha(path)
        assert content["cli_sha256"] == sha(cli)
        return path.name, content["cli_sha256"], len(audit["process"]["cap_give_ups"])


if __name__ == "__main__":
    binary = Path("target/release/cligen").resolve()
    release = json.loads(Path(__file__).with_name("releases.json").read_bytes())[
        "2027.b6.6"
    ]
    assert sha(binary) == release["binary"]
    version = sys.argv[2]
    assert version in ("2027.b6.5", "2027.b6.6")
    files = sorted((Path(sys.argv[1]) / version).glob("*.par"))
    assert len(files) == 2673
    with ThreadPoolExecutor(6) as pool:
        rows = list(pool.map(run, files))
    print(
        json.dumps(
            {
                "version": version,
                "stations_with_retry_caps": sum(r[2] > 0 for r in rows),
                "runs": len(rows),
                "daily_records": 3652 * len(rows),
                "cap_give_ups": sum(r[2] for r in rows),
                "ordered_results_sha256": hashlib.sha256(
                    json.dumps(rows).encode()
                ).hexdigest(),
            },
            indent=2,
        )
    )
