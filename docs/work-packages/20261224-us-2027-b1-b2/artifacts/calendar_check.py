"""Prospective tests for B2, run from the repository root."""

import itertools
import json
from datetime import date, timedelta
from pathlib import Path

if not __debug__:
    raise RuntimeError(
        "B1/B2 evidence requires assertions. Disable Python optimization."
    )

START, END = date(1991, 1, 1), date(2021, 1, 1)
DATES = [START + timedelta(days=i) for i in range((END - START).days)]
DAYMET = [d.timetuple().tm_yday <= 365 for d in DATES]


def check():
    profile = json.loads(
        Path("docs/specifications/a10-daymet-calendar-profile-v1.json").read_bytes()
    )
    assert profile["profile_id"] == "daymet_official_365_v1"
    assert profile["source_calendar"]["leap_year_december_31"] == "absent"
    assert profile["source_calendar"]["leap_year_february_29"] == "observed"
    gaps = [d.isoformat() for d, ok in zip(DATES, DAYMET) if not ok]
    assert gaps == [f"{y}-12-31" for y in range(1992, 2021, 4)]
    assert len(DATES) == 10958 and sum(DAYMET) == 10950
    assert DAYMET[DATES.index(date(2000, 2, 29))]
    assert not DAYMET[DATES.index(date(2000, 12, 31))]
    assert DAYMET[DATES.index(date(2001, 1, 1))]
    edges = [
        date.fromisoformat(x)
        for x in ("1990-12-31", "1991-01-01", "2020-12-31", "2021-01-01")
    ]
    assert [d for d in edges if START <= d < END] == [DATES[0], DATES[-1]]
    assert sum(a and b for a, b in itertools.pairwise(DAYMET)) == 10942
    return {
        "axis": "proleptic_gregorian",
        "start": str(START),
        "end_exclusive": str(END),
        "native_label_identity_v1": 10958,
        "daymet_official_365_v1": 10950,
        "daymet_missing": gaps,
        "daymet_pairs": 10942,
        "tests": "pass",
        "eligibility": "all expected source dates valid per field or joint P/Tmin/Tmax in each month or year",
    }


if __name__ == "__main__":
    print(json.dumps(check(), indent=2))
