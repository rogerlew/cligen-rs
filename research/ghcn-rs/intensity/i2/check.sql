-- Aggregate assertions only. Do not print reserved event keys or observations.
.bail on
CREATE VIEW hourly AS
SELECT parse_filename(filename,true) AS station, string_split(filename,'/')[-2] AS fold,
       start_hour, depth
FROM read_parquet('hourly/*/*.parquet', filename=true);
CREATE VIEW truth AS
SELECT parse_filename(filename,true) AS station, string_split(filename,'/')[-2] AS fold,
       * EXCLUDE(filename)
FROM read_parquet('reference/*/*.parquet', filename=true);
CREATE TEMP TABLE expected AS
UNPIVOT (SELECT station, dev, temporal, spatial, external FROM 'events.csv')
ON dev, temporal, spatial, external INTO NAME fold VALUE n;
WITH counts AS (
 SELECT station, fold, count(*) AS n1, count(distinct start_hour) AS n2
 FROM hourly GROUP BY ALL
), answers AS (
 SELECT station, fold, count(*) AS n3, count(distinct start_hour) AS n4
 FROM truth GROUP BY ALL
)
SELECT IF(count(*)=736 AND sum(n)=88269 AND bool_and(n IS NOT NULL
          AND n=coalesce(n1,0) AND n=coalesce(n2,0)
          AND n=coalesce(n3,0) AND n=coalesce(n4,0)), 'pass',error('keys')) AS inventory
FROM expected FULL JOIN counts USING(station,fold) FULL JOIN answers USING(station,fold);

-- Check all hours at both resolutions, including every recorded zero.
WITH joined AS (
 SELECT *, IF(fold='external',60,12) AS k, len(depth) AS h
 FROM hourly JOIN truth USING(station,fold,start_hour)
), checked AS (
 SELECT fold, h,
    start_hour>=0 AND start_hour+h<=61368
    AND (fold!='dev' OR start_hour+h<=35016)
    AND (fold!='temporal' OR start_hour>=35112)
    AND (fold='external')=starts_with(station,'DE')
    AND h>=13 AND list_min(depth)>=0 AND depth[7]>0 AND depth[-7]>0
    AND list_sum(depth[:6])=0 AND list_sum(depth[-6:])=0
    AND len(five)=12*h AND len(native)=k*h
    AND list_count(native)=len(native) AND list_count(five)=len(five)
    AND list_count(depth)=h AND list_min(native)>=0 AND list_min(five)>=0
    AND list_transform(range(h), lambda i: list_sum(native[i*k+1:(i+1)*k]))=depth
    AND list_transform(range(h), lambda i: list_sum(five[i*12+1:(i+1)*12]))=depth
    AND (k=60 OR native=five)
    AND p30<=p60 AND p60<=2*p30 AND p60>=list_max(depth)
    AND p30_five<=p30 AND p60_five<=p60 AND p60_five>=list_max(depth)
    AND first30_min>=0 AND last30_min>=first30_min AND last30_min+30<=60*h
    AND list_sum(native[(first30_min*k//60)+1:(first30_min+30)*k//60])=p30
    AND list_sum(native[(last30_min*k//60)+1:(last30_min+30)*k//60])=p30 AS valid
 FROM joined
)
SELECT IF(count(*)=88269 AND countif(valid)=88269,'pass',error('pair mismatch')) AS readback,
       count(*) AS events, sum(h) AS padded_hours FROM checked;
