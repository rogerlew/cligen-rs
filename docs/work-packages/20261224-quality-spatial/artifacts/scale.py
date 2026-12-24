"""One storage stress run, 1,000 separately launched continuous series."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import shutil
import sys

from bench import digest, execute, stage, verify
from storage import measure


def main(binary):
    with TemporaryDirectory(dir="target") as tmp:
        root = Path(tmp) / "work"
        attempts = root / "attempts"
        attempts.mkdir(parents=True)
        burns = range(1, 251)

        def series(case):
            job = stage(attempts / str(case), case, "candidate", binary, burns)
            execute(job)
            # No omitted-burn fixture in this run. Use one-based indices.
            expected = {}
            verify(job, case + 1, "candidate", expected)
            active = root / f"{case}.cli"
            shutil.copyfile(job[0] / "weather.cli", active)
            assert digest(active.read_bytes()) == expected[("", case + 1)]
            return expected[("weather", case + 1)]

        with ThreadPoolExecutor(12) as pool:
            bodies = list(pool.map(series, range(1000)))
        print(json.dumps(dict(series=len(bodies), distinct_daily_bodies=len(set(bodies)),
                              ordered_digest=digest("".join(bodies).encode()))), flush=True)
        measure(root, "native-1000-plus-active-copies")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
