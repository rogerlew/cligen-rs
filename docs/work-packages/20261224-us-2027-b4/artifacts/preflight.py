"""Verify the committed handoff before reading any private monthly bytes."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
B3 = HERE.parents[1] / "20261224-us-2027-b3a-b3b/artifacts"
SPEC = Path("docs/specifications")
PINS = {
    B3
    / "coverage.json": "a036a4ed1de01e4ea9d827adb75769eb702c9d42dc258e2745321b55757abcca",
    B3
    / "flags.csv": "8d9001ff1f524a34226650e3a7abf4de8700e5a3803119051fed2eec1e8b8c8d",
    B3
    / "decision.json": "4acae919e15d6d24b93c8071b3f32ffd6bfef05aef6650211591b07c928315b3",
    B3
    / "stations.csv": "f20267fe9c52fdfb75bb16f7f466426cf582a95fe5fa84f87203d24cecadc0df",
    SPEC
    / "us-2027-agreement-v1.csv": "efbbb493159bfd53cdd8078be402a40ebbbf324515a5ceeefa12d6442607992e",
}


def check():
    if not __debug__:
        raise RuntimeError("Enable assertions")
    for path, sha in PINS.items():
        assert hashlib.sha256(path.read_bytes()).hexdigest() == sha, path.name
    result = subprocess.check_output([sys.executable, "-B", str(B3 / "preflight.py")])
    assert result == (B3 / "preflight.json").read_bytes()
    return {
        "calendar": json.loads(result),
        "selectors": {k.name: v for k, v in PINS.items()},
    }


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
