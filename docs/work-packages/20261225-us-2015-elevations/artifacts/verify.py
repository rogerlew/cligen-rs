"""Verify both downloaded us-2015 archives against the reviewed station table."""

import csv
import hashlib
import sqlite3
import sys
import tarfile
import tempfile
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = "f3bf68bb39e65378c1eefc9a956b514fc7cf0fb8e3377e868852f7b3f7b25ab9"
NEW = "9de995df0fad23eb90cba02119147c7e4fd716155d41128d460bc7820c377d59"


def unpack(path, digest, dest):
    assert hashlib.sha256(path.read_bytes()).hexdigest() == digest
    dest.mkdir()
    with tarfile.open(path) as tar:
        tar.extractall(dest, filter="data")
    with sqlite3.connect(dest / "2015_stations.db") as db:
        assert db.execute("pragma integrity_check").fetchall() == [("ok",)]
        db.row_factory = sqlite3.Row
        rows = db.execute("select * from stations").fetchall()
    by_key = {r["par"]: dict(r) for r in rows}
    assert len(rows) == len(by_key) == 2765
    assert set(by_key) == {p.name for p in dest.glob("*.par")}
    return by_key


def compare(root, original, revised):
    before = unpack(original, OLD, root / "old")
    after = unpack(revised, NEW, root / "new")
    with (HERE / "offset-review.csv").open() as handle:
        audit = {r["par"]: r for r in csv.DictReader(handle)}
    assert len(audit) == len({r["ghcn"] for r in audit.values()}) == 79
    assert audit.keys() <= before.keys() == after.keys()
    changed = heights = moved = 0
    for key, row in before.items():
        raw = (root / "old" / key).read_bytes()
        new = (root / "new" / key).read_bytes()
        lines = raw.splitlines(keepends=True)
        if key in audit:
            item = audit[key]
            ft = round(Decimal(item["ghcn_m"]) / Decimal("0.3048"))
            assert ft == int(item["new_ft"])
            if ft != row["elevation"]:
                heights += 1
                row["elevation"] = ft
                lines[2] = lines[2][:12] + f"{ft:5d}.".encode() + lines[2][18:]
            if item["offset"] == "1":
                lat, lon = (
                    Decimal(item[k]).quantize(Decimal(".01"), rounding=ROUND_HALF_UP)
                    for k in ("ghcn_lat", "ghcn_lon")
                )
                assert (float(lat), float(lon)) != (row["latitude"], row["longitude"])
                moved += 1
                row.update(latitude=float(lat), longitude=float(lon))
                geo = lines[1]
                lines[1] = (
                    geo[:6]
                    + f"{lat:7.2f}".encode()
                    + geo[13:19]
                    + f"{lon:7.2f}".encode()
                    + geo[26:]
                )
        assert row == after[key] and b"".join(lines) == new, key
        changed += raw != new
    assert (changed, heights, moved) == (78, 68, 65)
    print("Verified 2,765 rows and files. 78 changed, 68 heights, 65 coordinate pairs.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable Python assertions")
    with tempfile.TemporaryDirectory() as folder:
        compare(Path(folder), *map(Path, sys.argv[1:]))
