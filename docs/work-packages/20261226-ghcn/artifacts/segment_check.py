"""Sensitivity only. Split at outages over 90 days without modifying any fixture."""

from pathlib import Path

import duckdb

from research.ghcn.hourly_source import ROOT


def segments(db):
    # Each cut denotes the last missing hour before a new span of observations.
    db.execute("""
        create temp table cuts as
          select station,element,first_hour - interval '1 hour' as stop,0 as lost
          from quality where element in ('temperature','precipitation') and valid_hours>=87660
          union all
          select station,element,g.last_hour,g.n_hours from gaps g join quality q using(station,element)
          where element in ('temperature','precipitation') and q.valid_hours>=87660 and g.n_hours>2160;
        create temp table windows_to_check as
          with bounds as (
           select station,element,stop+interval '1 hour' as a,
             lead(stop-lost*interval '1 hour',1,q.last_hour)
             over(partition by station,element order by stop) as b
           from cuts join quality q using(station,element))
          select *,date_diff('hour',a,b)+1 as span from bounds where span>=87660;
        create temp table retained as
          select w.station,w.element,a,b,span,span-coalesce(sum(g.n_hours),0) as valid,
          coalesce(sum(g.n_hours) filter(g.n_hours>=720),0) as long_hours
          from windows_to_check w left join gaps g
          on w.station=g.station and w.element=g.element and g.first_hour between a and b
          group by 1,2,3,4,5 having valid>=87660 and valid>=.9::double*span
          and long_hours<=.05::double*span and coalesce(max(g.n_hours),0)<=2160;
        create temp table sensitivity as
          select distinct station,element from retained
          union all
          select distinct t.station,'joint' from retained t join retained r using(station)
          where t.element='temperature' and r.element='precipitation'
          and date_diff('hour',greatest(t.a,r.a),least(t.b,r.b))+1>=87660;
        create temp table original as
          select station,element from quality where eligible and element in ('temperature','precipitation')
          union all select station,'joint' from targets
    """)
    if db.execute("from original except from sensitivity").fetchone():
        raise ValueError("split changed previously accepted histories")
    return db.execute("""select element,count(o.station) as full_record,
               count(*) as allowing_segments,countif(o.station is null)::bigint as additional
               from sensitivity s left join original o using(station,element)
               group by 1 order by 1""").fetchdf()


if __name__ == "__main__":
    with duckdb.connect(str(ROOT / "national/panels.duckdb"), read_only=True) as db:
        db.execute("set threads=2;set memory_limit='2200MB'")
        result = segments(db)
        print(result.to_string(index=False))
        result.to_csv(Path(__file__).with_name("national-segments.csv"), index=False)
