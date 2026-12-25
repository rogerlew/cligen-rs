"""Retrieve frozen role-specific inputs, with no site substitution."""

from datetime import datetime, timezone
from pathlib import Path
import requests
import json
from hashlib import sha256

ROOT = Path("target/a4d")
SITES = json.loads(
    (
        Path(__file__).resolve().parents[2]
        / "20261224-a4b-stochastic-calibration/artifacts/pilot.json"
    ).read_bytes()
)["sites"]
IDS = ["USC00106388", "USC00046006", "USC00422852"]


def fetch(name, url, params):
    path = ROOT / name
    if path.is_file():
        return
    response = requests.get(url, params=params, timeout=(10, 150))
    print(
        name,
        response.status_code,
        len(response.content),
        response.text[:110] if len(response.content) < 2000 else "",
        flush=True,
    )
    if not response.ok or len(response.content) < 2000:
        return
    path.write_bytes(response.content)
    path.with_suffix(".meta").write_text(
        json.dumps(
            dict(
                url=response.url,
                retrieved=datetime.now(timezone.utc).isoformat(),
                sha256=sha256(response.content).hexdigest(),
            ),
            indent=2,
        )
    )


if __name__ == "__main__":
    for site in SITES:
        fetch(
            site["id"] + ".json",
            "https://power.larc.nasa.gov/api/temporal/hourly/point",
            dict(
                parameters="T2M,T2MDEW,RH2M,PRECTOTCORR,ALLSKY_SFC_SW_DWN",
                community="AG",
                longitude=site["lon"],
                latitude=site["lat"],
                start=20210101,
                end=20251231,
                format="JSON",
                **{"time-standard": "LST"},
            ),
        )
    for station in IDS:
        fetch(
            station + ".dly",
            f"https://www.ncei.noaa.gov/pub/data/ghcn/daily/all/{station}.dly",
            {},
        )
