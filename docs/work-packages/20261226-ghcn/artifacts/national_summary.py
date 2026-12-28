"""Validate the national panels and summarize gaps, without opening answer files."""

from collections import defaultdict
from pathlib import Path

import duckdb
import numpy as np
import pandas as pd

from research.ghcn.hourly_source import ROOT

REPORTS = {
    "screening": """select element,count(*) as series,
        countif(valid_hours<87660) as too_short,
        countif(valid_hours<0.9*span_hours) as low_coverage,
        countif(max_gap>2160) as gap_over_90_days,
        countif(long_gap_hours>0.05*span_hours) as long_gap_burden,
        countif(eligible) as eligible,sum(span_hours) filter(eligible) as eligible_span,
        sum(valid_hours) filter(eligible) as eligible_observations
        from quality group by 1 order by 1""",
    "gaps": """select element,eligible,case when n_hours=1 then '1h'
        when n_hours<24 then '2-23h' when n_hours<168 then '1d to <7d'
        when n_hours<720 then '7d to <30d' else '30d+' end as duration,
        count(*) as gaps,sum(n_hours) as missing_hours from gaps join quality using(station,element)
        group by 1,2,3 order by 1,2,min(n_hours)""",
    "outage-starts": """select element,year(g.first_hour) as start_year,month(g.first_hour) as start_month,
        count(*) as gaps,sum(n_hours) as missing_hours,countif(n_hours>=720) as long_gaps
        from gaps g join quality q using(station,element) where eligible
        group by 1,2,3 order by 1,2,3""",
    "holdout": """select role,hours,count(distinct station) as stations,count(*) as blocks,
        sum(hours) as station_hours from masked.blocks group by 1,2 order by 1,2""",
    "inputs": """select role,element,count(*) as stations,sum(span_hours) as span,
        sum(valid_hours) as valid,sum(visible) as visible,sum(valid_hours-visible) as hidden
        from masks join quality using(station,element) group by 1,2 order by 1,2""",
}


def check(db, query):
    if db.execute(query).fetchone():
        raise ValueError(query)


def validate_masks(db):
    """Check every hidden interval in the predictor database, even at partial overlaps."""
    blocks = defaultdict(list)
    for sid, start, span in db.execute(
        "select station,start_hour,hours from masked.blocks"
    ).fetchall():
        blocks[sid].append((start, span))
    rows = []
    batches = db.sql(
        "select station,element,first_hour,vals,role from masked.inputs"
    ).to_arrow_reader(4)
    for batch in batches:
        for sid, key, start, vec, role in zip(*batch.columns):
            first = start.as_py()
            values = vec.values.to_numpy(zero_copy_only=False)
            present = np.isfinite(values)
            if not present[0] or not present[-1] or np.isinf(values).any():
                raise ValueError("invalid endpoint or value")
            # Count available observations with a prefix sum. A hidden interval
            # must contain none, including when the element's record is shorter.
            counts = np.empty(len(values) + 1, dtype=np.int32)
            counts[0] = 0
            np.cumsum(present, out=counts[1:])
            for t, duration in blocks[sid.as_py()]:
                a = int((t - first).total_seconds() // 3600)
                b = a + duration
                if (
                    a < len(values)
                    and b > 0
                    and counts[min(b, len(values))] != counts[max(0, a)]
                ):
                    raise ValueError("unmasked station outage")
            rows.append(
                (
                    sid.as_py(),
                    key.as_py(),
                    role.as_py(),
                    first,
                    len(values),
                    int(counts[-1]),
                )
            )
    masks_df = pd.DataFrame(  # noqa: F841 - DuckDB replacement scan
        rows, columns=["station", "element", "role", "first_hour", "span", "visible"]
    )
    db.execute("create temp table masks as from masks_df")


def summarize(folder, out):
    # Read panel metadata and masked inputs only. The sealed answers are unnecessary.
    with duckdb.connect(str(folder / "panels.duckdb"), read_only=True) as db:
        db.execute("set threads=3;set memory_limit='2500MB'")
        db.execute(
            "attach '"
            + str(folder / "masked.duckdb").replace("'", "''")
            + "' as masked (read_only)"
        )
        validate_masks(db)
        check(db, "select station,element from quality group by all having count(*)<>1")
        check(db, "select station,element from masks group by all having count(*)<>1")
        check(
            db,
            """select station from quality q full outer join masks m using (station,element)
            where q.eligible is distinct from (m.role is not null)
            or q.first_hour<>m.first_hour or span_hours<>span
            or valid_hours<visible or q.first_hour<timestamp '1980-01-01'
            or q.last_hour>=timestamp '2026-01-01'
            or date_diff('hour',q.first_hour,q.last_hour)+1<>span_hours""",
        )
        check(
            db,
            """select station,element from quality q full join (
            select station,element,min(first_hour) as a,max(last_hour) as b,
            sum(n_hours) as total,max(n_hours) as longest,
            sum(n_hours) filter (n_hours>=720) as long_total,
            bool_and(n_hours>0 and date_diff('hour',first_hour,last_hour)+1=n_hours) as valid
            from gaps group by 1,2) g using(station,element)
            where q.span_hours is null or not g.valid or q.first_hour>=a or q.last_hour<=b
            or coalesce(total,0)<>span_hours-valid_hours or coalesce(longest,0)<>max_gap
            or coalesce(long_total,0)<>long_gap_hours""",
        )
        check(
            db,
            """select station from masks group by station having count(distinct role)<>1""",
        )
        check(
            db,
            """select station from masked.blocks anti join masks using(station,role)""",
        )
        check(
            db,
            """select station from (select station,start_hour,hours,
              lag(start_hour+hours*interval '1 hour') over(partition by station order by start_hour) as prev_end
              from masked.blocks) where prev_end>=start_hour or hours not in (1,6,24,168,720)""",
        )
        for name, sql in REPORTS.items():
            path = out / ("national-" + name + ".csv")
            db.execute(f"copy ({sql}) to ? (header,format csv)", [str(path)])
        print(
            "processed, observed, eligible, joint",
            db.execute("""select
            (select count(*) from processed),count(distinct station),
            count(distinct station) filter(eligible),(select count(*) from targets) from quality""").fetchone(),
        )


if __name__ == "__main__":
    summarize(ROOT / "national", Path(__file__).resolve().parent)
