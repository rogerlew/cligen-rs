"""Retry only the unavailable 2025 tile field. Preserve HTTP outcomes."""

import json
from urllib.parse import urlencode

import requests
from acquire import BASE, OUT, PROOF, fetch
from calendar_window import preflight


def run():
    assert preflight() == json.loads((PROOF / "preflight.json").read_bytes())
    folder = OUT / "solar"
    folder.mkdir(exist_ok=True)
    report = {}
    for r in fetch.catalog():
        key = f"{r['latitude']}_{r['longitude']}.csv"
        if r["par"].startswith("pi"):
            continue
        with (BASE / "day" / key).open("rb") as f:
            if b"Tile: 11392" not in f.read(160):
                continue
        path = folder / key
        receipt = path.with_suffix(".json")
        if not receipt.exists():
            params = {
                "lat": r["latitude"],
                "lon": r["longitude"],
                "vars": "srad",
                "years": "2025",
            }
            response = requests.get(
                "https://daymet.ornl.gov/single-pixel/api/data?" + urlencode(params),
                timeout=45,
            )
            if response.status_code != 500:
                response.raise_for_status()
            path.write_bytes(response.content)
            receipt.write_text(
                json.dumps(
                    {
                        "status": response.status_code,
                        "date": response.headers.get("date"),
                        "sha256": fetch.digest(path),
                    }
                )
            )
        report[key] = json.loads(receipt.read_bytes())
        assert report[key]["sha256"] == fetch.digest(path)
        print(key, report[key]["status"], flush=True)
    assert len(report) == 15
    (OUT / "solar.json").write_text(json.dumps(report, sort_keys=True, indent=2) + "\n")


if __name__ == "__main__":
    run()
