"""Verify the six private deliveries, QA and copied decks against Git receipts."""

import json
import sys
from hashlib import file_digest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def verify(path, expected):
    with path.open("rb") as f:
        if file_digest(f, "sha256").hexdigest() != expected:
            raise ValueError(f"digest mismatch {path}")


def run(root):
    for rel, expected in json.loads((HERE / "checks.json").read_bytes()).items():
        verify(root / rel, expected)
    for row in json.loads((HERE / "delivery.json").read_bytes()):
        folder = root / "forest" / str(row["index"]) / row["arm"]
        for filename, key in [
            ("tahoe.cli", "cli"),
            (
                "tahoe.cli.parquet"
                if row["arm"] == "control"
                else "joint.study.parquet",
                "full_precision",
            ),
            ("quality.json", "quality"),
            ("QUALITY.md", "readme"),
        ]:
            verify(folder / filename, row[key])
        for mode, expected in row["decks"].items():
            path = folder / mode / "deck.json"
            verify(path, expected)
            for filename, checksum in json.loads(path.read_bytes()).items():
                verify(path.parent / filename, checksum)
        print(row["index"], row["profile"], row["cli"], "verified")


if __name__ == "__main__":
    run(Path(sys.argv[1]))
