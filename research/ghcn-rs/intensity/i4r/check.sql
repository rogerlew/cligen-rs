-- Independent hour selection and checks against the pinned prestorm record.
.bail on
SET threads=1;
WITH anchors AS (
  SELECT (CAST(substr(parse_filename(filename,true),3) AS BIGINT)<<32)+start_hour AS key,
    start_hour+list_position(depth,list_max(depth))-1 AS p,
    start_hour+len(depth)-6 AS d
  FROM read_parquet('hourly/*.parquet',filename=true)
)
SELECT IF(count(*)=31818 AND count(DISTINCT key)=31818 AND countif(
  r.peak_hour=p AND r.dry_hour=d AND p<d AND d<35016
  AND (r.peak_t IS NULL)=(r.t IS NULL)
  AND (r.peak_p IS NULL)=(r.dp1 IS NULL)
  AND (r.t IS NULL OR (r.t=a.t AND r.td=a.td AND r.vpd=a.vpd AND r.dt1=a.dt1 AND r.dt3=a.dt3
    AND r.dtd1=a.dtd1 AND r.dtd3=a.dtd3 AND r.dvpd1=a.dvpd1 AND r.dvpd3=a.dvpd3))
  AND (r.dp1 IS NULL OR (r.pressure_wban=a.pressure_wban AND r.km=a.km AND r.dp1=a.dp1 AND r.dp3=a.dp3))
  )=31818,'pass',error('weather or anchor mismatch')) AS anchors
FROM anchors JOIN 'weather.parquet' r USING(key) JOIN 'pre.parquet' a USING(key);
