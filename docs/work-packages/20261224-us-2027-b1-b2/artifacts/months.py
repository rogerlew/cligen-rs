"""Report support by calendar month for each spatial role. Do not score weather."""

import numpy as np
from stations import write
from verify import ROLES, bits, read


def main():
    role = {r["par"]: r["role"] for r in read("stations.csv")}
    samples = []
    for source in ("prism", "gridmet", "daymet", "ghcn", "common"):
        name = "common.csv" if source == "common" else source + "_coverage.csv"
        groups = {}
        for row in read(name):
            use = role[row["par"]]
            if use not in ROLES:
                continue
            key = row.get("scope", source), use, row["field"]
            mask = bits(row["month_bits"], 360).reshape(30, 12)
            groups.setdefault(key, []).append(mask.sum(axis=0))
        for (scope, use, field), counts in sorted(groups.items()):
            data = np.array(counts)
            for i, column in enumerate(data.T, 1):
                samples.append(
                    {
                        "source": scope,
                        "role": use,
                        "field": field,
                        "month": i,
                        "candidates": len(column),
                        "station_months": int(column.sum()),
                        "any_year": int((column > 0).sum()),
                        "at_least_24": int((column >= 24).sum()),
                        "all_30": int((column == 30).sum()),
                    }
                )
    write("months.csv", samples)


if __name__ == "__main__":
    main()
