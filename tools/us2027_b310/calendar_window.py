"""1996–2025 calendar and shared native-day fixtures, before climate reads."""

import json
from datetime import date, timedelta
from itertools import pairwise
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
START, STOP = date(1996, 1, 1), date(2026, 1, 1)
DATES = [START + timedelta(days=i) for i in range((STOP - START).days)]
DAYMET = [d.timetuple().tm_yday <= 365 for d in DATES]


def preflight():
    if not __debug__:
        raise RuntimeError("Enable assertions")
    profile = json.loads(
        (ROOT / "docs/specifications/a10-daymet-calendar-profile-v1.json").read_bytes()
    )
    assert profile["profile_id"] == "daymet_official_365_v1"
    assert profile["source_calendar"]["leap_year_december_31"] == "absent"
    assert profile["source_calendar"]["leap_year_february_29"] == "observed"
    assert len(DATES) == 10958 and sum(DAYMET) == 10950
    gaps = [str(d) for d, valid in zip(DATES, DAYMET) if not valid]
    assert gaps == [f"{year}-12-31" for year in range(1996, 2026, 4)]
    assert [
        str(d)
        for d in map(
            date.fromisoformat, ("1995-12-31", "1996-01-01", "2025-12-31", "2026-01-01")
        )
        if d in DATES
    ] == ["1996-01-01", "2025-12-31"]
    assert all(
        DAYMET[DATES.index(date.fromisoformat(d))]
        for d in ("1996-02-29", "2000-02-29", "2024-02-29", "2025-01-01")
    )
    assert sum(a and b for a, b in pairwise(DAYMET)) == 10941

    def eligible(month, missing):
        return all(
            not ok or d not in missing
            for d, ok in zip(DATES, DAYMET)
            if month in ((d.year, d.month), (d.year,))
        )

    assert eligible((2024, 12), {date(2024, 12, 31)})
    assert not eligible((2024,), {date(2024, 2, 29)})
    assert not eligible((2025, 12), {date(2025, 12, 31)})
    return {
        "axis": "proleptic_gregorian",
        "start": str(START),
        "end_exclusive": str(STOP),
        "native_label_identity_v1": len(DATES),
        "daymet_official_365_v1": sum(DAYMET),
        "gaps": gaps,
        "adjacent_daymet_pairs": 10941,
        "eligibility": "Every expected source date valid within each field-month or year before intersection. No pairs across gaps.",
    }


if __name__ == "__main__":
    print(json.dumps(preflight(), indent=2))
