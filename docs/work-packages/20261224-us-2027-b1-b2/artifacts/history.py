"""Bind historical COOP numbers to dated NOAA station history, including WBAN aliases."""

from collections import defaultdict
from zipfile import ZipFile

from fetch import ROOT


def identities(history_rows):
    return sorted({h["ghcn"] for h in history_rows if h["ghcn"]})


def in_period(h):
    return h["begin"] < "20210101" and h["end"] > "19910101"


def parse(b, via):
    def field(i, j):
        return b[i - 1 : j].decode("latin1").strip()

    elev = field(990, 1029)
    assert not elev or field(1031, 1050) == "FEET"
    return {
        "via": via,
        "coop_at_time": field(198, 217),
        "mms": field(1, 20),
        "begin": field(33, 40),
        "end": field(42, 49),
        "icao": field(93, 112),
        "wban": field(114, 133),
        "ghcn": field(240, 259),
        "name": field(261, 360),
        "ground_ft": elev,
        "lat": field(1300, 1319),
        "lon": field(1321, 1340),
        "precision": field(1342, 1351),
        "datum": field(1602, 1631),
    }


def history(rows):
    codes = {r["par"][2:8].encode() for r in rows}
    matches = defaultdict(list)
    with ZipFile(ROOT / "mshr_enhanced.txt.zip") as archive:
        (member,) = archive.namelist()
        with archive.open(member) as f:
            for b in f:
                code = b[197:217].strip()
                if code in codes and b[21:31].strip() == b"MMS":
                    matches[code.decode()].append(parse(b, "coop"))
        assert len(matches) == len(codes)
        # Follow the selected identifiers back through COOP changes. Do not
        # expand transitively through other identifiers at these locations.
        owner = {}
        for code, group in matches.items():
            for key in identities(filter(in_period, group)) or identities(group):
                assert key.encode() not in owner
                owner[key.encode()] = code
        with archive.open(member) as f:
            for b in f:
                code = owner.get(b[239:259].strip())
                if (
                    code
                    and b[21:31].strip() == b"MMS"
                    and b[197:217].strip() != code.encode()
                ):
                    h = parse(b, "ghcn")
                    if in_period(h):
                        matches[code].append(h)
    return matches
