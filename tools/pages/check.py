"""Check the complete site file allowlist, immutable links, index and database parity."""

import json
from urllib.parse import parse_qsl, urlsplit

from agreement import B4, COLLECTION, FIELDS, PASSES, VERSION, encode, sha
from build import ASSETS, STATIC, args, comparison_files, shell, summary
from notebook import notebook


def check_local(out, folder, data):
    import orjson
    from verify_archive import connect

    db, manifest = connect(folder)
    assert data["identity"] == manifest
    assert db.execute("select count(*) from history_fields").fetchone() == (79,)
    assert db.execute("select count(*) from fields").fetchone() == (14,)
    report = json.loads((B4 / "verification.json").read_bytes())
    assert all(manifest[k] == report[k] for k in ("documents_sha256", "sources_sha256"))
    keys = db.execute("""select s.par,s.latitude,s.longitude,s.reported_m,s.location,
                       g.first_grade,g.first_d,g.first_n,g.first_e,g.first_u,
                       g.final_grade,g.final_d,g.final_n,g.final_e,g.final_u,g.change
                       from stations s join station_grades g using(par) order by s.par""").fetchall()
    assert len(keys) == len(data["stations"])
    for item, (key, lat, lon, height, warning, *grade) in zip(data["stations"], keys):
        assert [item[k] for k in ("key", "lat", "lon", "height", "warning")] == [
            key,
            float(lat),
            float(lon),
            float(height),
            warning,
        ]
        assert grade == [
            item["first"]["grade"],
            *item["first"]["counts"],
            item["final"]["grade"],
            *item["final"]["counts"],
            item["change"],
        ]
    docs = db.cursor().execute(
        "select par,parameter_sha256,payload from station_documents order by par"
    )
    q = db.cursor().execute(
        "select * exclude(par) from primary_slots order by par,record,month"
    )
    columns = [c[0] for c in q.description]
    for i, s in enumerate(data["stations"]):
        par, h, payload = docs.fetchone()
        assert s["id"] == i and s["key"] == par and s["sha"] == h == sha(payload)
        assert (out / "private" / f"{i}.json").read_bytes() == payload
        record = orjson.loads(payload)
        assert record["par"] == par and record["columns"] == columns
        assert len(record["history"]) == 79 and len(record["slots"]) == 144
        for key, value in record["identity"].items():
            assert manifest[key] == value
        for j, (slot, dbrow) in enumerate(
            zip(record["slots"], q.fetchmany(144), strict=True)
        ):
            assert tuple(slot) == dbrow
            assert slot[columns.index("grids")] == (
                int("prism" in s["grids"])
                if slot[columns.index("field")] == "dew"
                else len(s["grids"])
            )
            assert (
                slot[columns.index("field")] == list(FIELDS)[j // 12]
                and slot[columns.index("month")] == j % 12 + 1
            )
            for v in PASSES:
                assert slot[columns.index(v + "_flag")] == s[v]["flags"][j]
                assert slot[columns.index(v + "_grade")] == s[v]["cells"][j]
    assert q.fetchone() is None and docs.fetchone() is None
    db.close()


def check(out, folder, packages=None, review=None, disagreement=None):
    extra = notebook(sha((out / "catalog.json").read_bytes()), packages)
    for name, content in extra.items():
        assert (out / name).read_bytes() == content
    expected = (
        set(ASSETS)
        | set(extra)
        | {
            "index.html",
            "stations/index.html",
            "catalog.json",
            ".nojekyll",
        }
    )
    if folder:
        expected |= {f"private/{i}.json" for i in range(2765)}
    public = summary(packages)
    if review:
        for name, content in comparison_files(public, review, disagreement):
            assert (out / name).read_bytes() == content
            expected.add(name)
    files = set()
    for p in out.rglob("*"):
        assert not p.is_symlink()
        if p.is_file():
            files.add(p.relative_to(out).as_posix())
    assert expected == files
    for name in ASSETS:
        assert (out / name).read_bytes() == (STATIC / name).read_bytes()
    assert not (out / ".nojekyll").read_bytes()
    raw = (out / "catalog.json").read_bytes()
    for base, path in (("./", out), ("../", out / "stations")):
        assert (path / "index.html").read_text() == shell(sha(raw), base)
    data = json.loads(raw)
    assert len(data["stations"]) == 2765 and data["full"] == bool(folder)
    for station in data["stations"]:
        url = urlsplit(station["url"])
        assert (url.scheme, url.netloc, url.path, url.fragment) == (
            "",
            "",
            "stations/",
            "",
        )
        assert parse_qsl(url.query, strict_parsing=True) == [
            ("collection", COLLECTION),
            ("version", VERSION),
            ("station", station["key"]),
        ]
        assert data["primary"] == "2027.b6.7"
        for window in (
            station["current"],
            station["native"],
            station["baseline"],
            station.get("reviewed", station["prior"]),
            station["prior"],
            station.get("archive", station["prior"]),
        ):
            if packages and window["normals"] is not None:
                assert all(
                    (value is None) == (flag in "EU")
                    for value, flag in zip(
                        window["estimates"], window["flags"], strict=True
                    )
                )
            else:
                assert "estimates" not in window
            if window["normals"] is not None:
                assert len(window["normals"]) == 12
                for i, month in enumerate(window["normals"]):
                    assert len(month) == 4
                    for value, slot in zip(month, [0, 0, 60, 72], strict=True):
                        assert (value is None) == (window["flags"][slot + i] == "E")
        for v in (*PASSES, "revision", "baseline", "current", "native"):
            s = station[v]
            assert len(s["cells"]) == len(s["flags"]) == 144
            if v in ("current", "native"):
                eligible = [
                    f
                    for f, c in zip(s["flags"], s["cells"], strict=True)
                    if c in "ABCDF"
                ]
                assert s["counts"][:2] == [eligible.count("D"), len(eligible)]
                for flag, cell, n in zip(
                    s["flags"], s["cells"], s["direct"], strict=True
                ):
                    if flag in "EU":
                        assert cell == flag and n == "0"
                    elif n in "01":
                        assert cell == "-S"[int(n)]
                    else:
                        assert n in "23" and cell in "ABCDF"
                continue
            assert set(s["cells"]) <= set("ABCDFEU-")
            assert all(
                y == x if x in "EU" else y in "ABCDF"
                for x, y in zip(s["flags"], s["cells"], strict=True)
            )
    if folder:
        check_local(out, folder, data)
        for row in data["stations"]:
            del row["sha"], row["id"]
        del data["identity"]
        data["full"] = False
    else:
        assert raw == encode(public)
    assert encode(data) == encode(public)
    print(
        "checked",
        len(files),
        "assets and 2765 routes",
        "with private monthly charts"
        if review
        else "with 398160 private comparisons"
        if folder
        else "without private payloads",
    )


if __name__ == "__main__":
    opt = args()
    check(opt.out, opt.local, opt.packages, opt.review, opt.disagreement)
