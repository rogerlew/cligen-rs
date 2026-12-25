"""Pinned locations. Invoke from the integration root with private X set."""

import json
import os
from hashlib import sha256
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
WP = HERE.parents[1]
ROOT = WP.parents[1]
B = WP / "20261224-a4b-stochastic-calibration/artifacts"
D = WP / "20261224-a4d-stochastic-evaluation/artifacts"
H = WP / "20261225-us-2027-handoff/artifacts"
R = Path.home() / ".local/share/cligen-rs"
X = Path(os.environ["X"]).resolve()
L = X / "legacy/target"
KERNEL = L / "study/kernel"
STAGE = R / "B310-1/dew-selection/stage/2027.b6.7"
KEYS = ["id106388.par", "ca046006.par", "ut422852.par", "ca048758.par"]
if not __debug__ or ROOT != Path.cwd() or not X.is_relative_to(R):
    raise RuntimeError("Use repo root, private X and assertions")


def sha(data):
    return sha256(data).hexdigest()


def digest(file):
    return sha(file.read_bytes())


def read(path):
    return json.loads(path.read_bytes())


def save(path, obj):
    path.write_text(json.dumps(obj, sort_keys=True, indent=2, allow_nan=False) + "\n")


def station(i):
    lines = (STAGE / KEYS[i]).read_text().splitlines()

    def field(j):
        return np.array([float(lines[j][k : k + 6]) for k in range(8, 80, 6)])

    low, high, dew = [(field(j) - 32) * 5 / 9 for j in (9, 8, 15)]
    return np.column_stack([low, high, high - low, field(12) * 0.04184, dew])
