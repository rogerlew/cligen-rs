from datetime import date

import numpy as np
import pytest

from .archive import calendar_axis, decode, gap_runs, support


def line(ym, values):
    return (
        "USC00226009"
        + ym
        + "PRCP"
        + "".join(f"{v:5d}{flags}" for v, flags in values)
        + "-9999   " * (31 - len(values))
    ).encode()


def test_leap_boundaries():
    assert len(calendar_axis(1980, 2025)) == 16802
    assert len(calendar_axis(2000, 2000)) == 366
    assert len(calendar_axis(1900, 1900)) == 365
    days = calendar_axis(1980, 2025)
    assert str(days[0]) == "1980-01-01" and str(days[-1]) == "2025-12-31"
    v = decode([line("200002", [(0, "   ")] * 28 + [(1, "   ")])])
    assert v[0, 28] == 1
    with pytest.raises(ValueError):
        decode([line("200102", [(0, "   ")] * 29)])


def test_quality_and_internal_gaps():
    v = decode(
        [
            line(
                "198001",
                [
                    (-9999, "   "),
                    (0, "T  "),
                    (4, " X "),
                    (0, "P  "),
                    (11, "   "),
                    (-9999, "   "),
                ],
            )
        ]
    )[0]
    assert np.flatnonzero(v != -9999).tolist() == [1, 4]
    assert support(v) == (1, 4)
    assert gap_runs(v).tolist() == [[2, 4]]
    assert support(v[5:]) is None
    assert gap_runs(v[5:]).size == 0


def test_replay_tar(tmp_path):
    import io
    import tarfile

    import duckdb

    from .archive import build
    from .source import acquire

    root = tmp_path
    pin = root / "pin.json"
    (root / "ghcnd-stations.txt").write_text(
        "USC00226009  33.4517  -90.5097   35.7 MS MOORHEAD\n"
    )
    data = b"".join(
        line(ym, [(10, "   "), (11, " X ")]) + b"\n"
        for ym in ("197912", "198001", "198003", "202601")
    )
    with tarfile.open(root / "ghcnd_all.tar.gz", "w:gz") as tar:
        for name, b in [
            ("ghcnd_all/USC00226009.dly", data),
            ("ghcnd-version.txt", b"test"),
        ]:
            item = tarfile.TarInfo(name)
            item.size = len(b)
            tar.addfile(item, io.BytesIO(b))
    build(root, pin, new_snapshot=True)
    with duckdb.connect(str(root / "us-1980-2025.duckdb"), read_only=True) as db:
        assert db.execute(
            "select count(*),count(value),sum(value),min(obs_date),max(obs_date) from daily"
        ).fetchone() == (61, 2, 2.0, date(1980, 1, 1), date(1980, 3, 1))
        assert db.execute("select n from gaps").fetchall() == [(59,)]
        assert db.execute(
            "select count(*) from monthly where line like '% X %'"
        ).fetchone() == (2,)
        assert db.execute("select count(*) from targets").fetchone() == (0,)
    (root / "ghcnd-stations.txt").write_text("changed")
    with pytest.raises(ValueError, match="checksum"):
        acquire(root, pin)
