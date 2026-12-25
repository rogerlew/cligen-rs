"""Verify all pinned selections after switching to B3.8."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "us2027_b6"))
import project


def run(packages, out):
    out.mkdir()
    key = "id106388.par"
    pins = {
        v: project.create(packages, out / v, v, key, 30, 0) for v in project.RELEASES
    }
    assert len(set(pins.values())) == len(project.RELEASES)
    results = {}
    for version, pin in reversed(pins.items()):
        path = out / version
        result = project.replay(path, pin)
        assert "version=" + version in result["link"]
        spec = (
            (path / "run.yaml")
            .read_bytes()
            .replace(b"par: id106388.par", b"document: id106388.station.json")
        )
        doc = "id106388.station.json"
        other = project.execute(
            (path / "cligen").read_bytes(), doc, (path / doc).read_bytes(), spec
        )
        assert (
            other["run.cli"].replace(
                b"--station-document=id106388.station.json", b"-iid106388.par", 1
            )
            == (path / "run.cli").read_bytes()
        )
        results[version] = {
            "project": pin,
            "cli": result["outputs"]["run.cli"],
            "link": result["link"],
        }
    # New Meadows retained its original inputs until the native-series revision.
    assert results["2027.b6.3"]["cli"] == results["2027.b6.4"]["cli"]
    assert results["2027.b6.4"]["cli"] == results["2027.b6.5"]["cli"]
    assert results["2027.b6.5"]["cli"] != results["2027.b6.6"]["cli"]
    assert results["2027.b6.6"]["cli"] != results["2027.b6.7"]["cli"]
    assert len({r["cli"] for r in results.values()}) == 6
    for station in ("ca048351.par", "ca049035.par", "ca045123.par"):
        outputs = []
        for version in ("2027.b6.3", "2027.b6.4"):
            folder = out / (version + "-" + station)
            pin = project.create(packages, folder, version, station, 30, 0)
            digest = project.replay(folder, pin)["outputs"]["run.cli"]
            results[version][station] = digest
            outputs.append(digest)
        assert len(set(outputs)) == 2
    print(json.dumps(results, indent=2, sort_keys=True))


if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
