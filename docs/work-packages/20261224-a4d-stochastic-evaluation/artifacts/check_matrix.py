"""Independent A4c selection audit with per-site bindings and two-run controls."""

from concurrent.futures import ProcessPoolExecutor
import json
from unittest.mock import patch

from inputs import TMP, check, companion, solar, sha
from matrix import MATRIX, parent
import audit


def inspect(record):
    j = record["index"]
    case = MATRIX[j - 100]
    check(list(case) == record["scenario"], "scenario")
    folder = TMP / "first" / str(j)
    if "parent_failure" in record:
        check(
            (folder / "messages").read_bytes()
            == (TMP / "second" / str(j) / "messages").read_bytes(),
            "failure drift",
        )
        check(
            not (folder / "joint.study.parquet").exists()
            and not (TMP / "second" / str(j) / "joint.study.parquet").exists(),
            "invalid output",
        )
        return dict(index=j, days=0, parent_failure=record["parent_failure"])
    s = record["seal"]
    for name in (
        "weather.cli",
        "weather.cli.parquet",
        "weather.cli.quality.json",
        "joint.study.parquet",
        "messages",
    ):
        raw = (folder / name).read_bytes()
        check(raw == (TMP / "second" / str(j) / name).read_bytes(), "repeat bytes")
        if name == "weather.cli.parquet":
            check(sha(raw) == s["parent_sha256"], "parent hash")
    with (
        patch.object(audit, "read", lambda path, index: parent(path, case)),
        patch.object(audit, "solar", lambda: solar(case[0])),
    ):
        r = audit.audit(folder, j, s, *companion(case[0]))
    check(r["protected_sha256"] == s["protected_sha256"], "protected")
    return dict(index=j, **r)


if __name__ == "__main__":
    data = (TMP / "first/manifest.json").read_bytes()
    check(data == (TMP / "second/manifest.json").read_bytes(), "manifest")
    records = json.loads(data)
    check([r["index"] for r in records] == list(range(100, 136)), "cases")
    with ProcessPoolExecutor(max_workers=10) as pool:
        audits = list(pool.map(inspect, records))
    print(
        json.dumps(
            dict(
                manifest_sha256=sha(data),
                days=sum(a["days"] for a in audits),
                audits=audits,
            ),
            indent=2,
        )
    )
