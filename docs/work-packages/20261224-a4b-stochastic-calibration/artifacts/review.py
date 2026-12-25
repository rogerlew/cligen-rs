"""Independent review of normalized partition masks before scientific work."""

import sys
import json
from datetime import date, timedelta
from hashlib import sha256
from acquire import BASE, PILOT, select, HERE
from contract import check_binding, digest
from preflight import check


def load(phase, role, folder=HERE):
    sites, window = select(phase, role)
    receipts = json.loads(
        (folder / (phase + "-" + window["role"] + ".json")).read_bytes()
    )
    check_binding(
        set(receipts), {s["id"] + "-" + p for s in sites for p in PILOT["sources"]}
    )
    result = {}
    for k, r in receipts.items():
        site = next(s for s in sites if s["id"] == r["site"]["id"])
        check_binding(
            (k, r["site"], r["window"], r["source"]),
            (
                site["id"] + "-" + r["product"],
                site,
                window,
                PILOT["sources"][r["product"]],
            ),
        )
        check(
            sha256(open(site["station"], "rb").read()).hexdigest() == site["sha256"],
            "station drift",
        )
        check(
            r["producer_sha256"]
            == sha256((HERE / "prepare.py").read_bytes()).hexdigest(),
            "producer drift",
        )
        blob = (BASE / "normalized" / window["role"] / (k + ".jsonl")).read_bytes()
        check(sha256(blob).hexdigest() == r["normalized_sha256"], "payload drift")
        days = {}
        mask = []
        start = date.fromisoformat(window["start"])
        for i, line in enumerate(blob.splitlines()):
            d, source, available, x = json.loads(line)
            day = start + timedelta(days=i)
            check(
                d == day.isoformat()
                and type(source) is bool
                and available == [True] * 7,
                "date/availability",
            )
            check(
                source == (d not in r["rejected"]) == (x is not None), "exclusion drift"
            )
            mask.append(source)
            if source:
                check(len(x) == 7, "vector")
                days[day] = x
        pairs = sum(d - timedelta(days=1) in days for d in days)
        check(
            len(mask) == r["axis"] == window["axis"]
            and digest(mask) == r["mask_sha256"],
            "mask drift",
        )
        check(
            len(days) == r["joint"] == r["source_eligible"] and pairs == r["pairs"],
            "eligible count",
        )
        check(
            r["complete_months"]
            == 12 * (day.year - start.year + 1) - len({d[:7] for d in r["rejected"]}),
            "month count",
        )
        check(
            r["complete_years"]
            == day.year - start.year + 1 - len({d[:4] for d in r["rejected"]}),
            "year count",
        )
        print(
            k,
            r["S0"],
            len(days),
            pairs,
            r["complete_months"],
            r["complete_years"],
            r["lineage"].get("td_check_max_c"),
        )
        result[k] = (r, days)
    return result


if __name__ == "__main__":
    load(*sys.argv[1:], folder=BASE)
