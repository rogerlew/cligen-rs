"""Reconcile observed access paths and projections against the frozen sets."""

import json

import boundary as b
from simulate import INDEX


def audit(log, expected, columns):
    digest = b.sha(log.read_bytes())
    events = [json.loads(line) for line in log.read_bytes().splitlines()]
    for action in ("attempt", "verified", "project"):
        pairs = [(path, value) for k, path, value in events if k == action]
        target = columns if action == "project" else expected
        assert len(pairs) == len(target) and dict(pairs) == target
    assert len(events) == 2 * len(expected) + len(columns)
    return digest


def check():
    tables, _, keys, allowed = b.preflight()
    b.authorize(b.HOME / "approval.json", allowed)
    build = json.loads((b.D / "build.json").read_bytes())
    index = json.loads(b.checked(b.HOME / "inputs/index.json", INDEX))
    assert sorted(index["inputs"]) == keys
    shared = {
        "B4-1/archive/identity.json": b.IDENTITY,
        "B4-1/archive/stations.duckdb": build["archive"],
    }
    expected = dict(shared)
    for p in keys:
        digest = tables["stations.csv"][p]["par_sha256"]
        assert digest == index["inputs"][p]["2015"]
        expected["B12-1/us/" + p] = digest
    receipt = {
        "transport_index": INDEX,
        "simulation_log": audit(b.HOME / "inputs/reads.jsonl", expected, {}),
        "legacy": len(keys),
    }
    transfer = b.HOME / "transfer"
    reads = transfer / "reads.jsonl"
    # Use the pinned log after checking the original manifest read. The
    # numerical reader already verifies each object against that manifest.
    b.checked(reads, "dd81765fa65363473e9191ebde6c44934709d8728c7f3094bb2813ffb7fa5108")
    seen = {
        path: digest
        for k, path, digest in map(json.loads, reads.read_bytes().splitlines())
        if k == "verified"
    }
    expected = {**shared, "B12-1/normalized.sha256": b.MANIFEST}
    columns = {}
    for p in allowed:
        for s in (*b.GRIDS, "ghcn"):
            path = "B12-1/" + b.daily_path(allowed, p, s)
            columns[path.removeprefix("B12-1/")] = list(b.projected(s))
            expected[path] = seen[path]
    receipt.update(
        transfer_log=audit(reads, expected, columns),
        point=len(allowed),
        grids=len(columns) - len(allowed),
        calibration=0,
    )
    for file in [
        "matched.csv",
        "masks.json",
        "reads.jsonl",
        "errors.csv",
        "poor.csv",
        "gradient.csv",
        "grade_errors.csv",
        "gates.json",
        "eligibility.csv",
    ]:
        digest = b.sha((transfer / file).read_bytes())
        b.checked(b.HOME / "recheck" / file, digest)
        receipt[file] = digest
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    check()
