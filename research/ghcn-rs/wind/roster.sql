WITH channels AS MATERIALIZED (
 SELECT split_part(filename,'/',-2) station,element,greatest(a,341888) AS first_hour,
 list_slice(vals,greatest(1,341889-a),368192-a) AS visible
 FROM read_parquet('@DEV@/*/inputs.parquet',filename=true)
 WHERE element IN ('wind_speed','wind_direction') AND a<368192 AND a+len(vals)>341888
), paired AS (
 SELECT s.station, greatest(s.first_hour,d.first_hour) + generate_subscripts(list_slice(s.visible,greatest(1,d.first_hour-s.first_hour+1),-1),1)-1 AS hr,
 unnest(list_slice(s.visible,greatest(1,d.first_hour-s.first_hour+1),-1)) AS speed,
 unnest(list_slice(d.visible,greatest(1,s.first_hour-d.first_hour+1),-1)) AS direction
 FROM channels s JOIN channels d USING(station)
 WHERE s.element='wind_speed' AND d.element='wind_direction'
)
SELECT station,count(*) n,countif(hr>=352056 AND hr<352080) leap_hours,
 countif(speed=0) calm,countif(speed>0 AND direction=0) zero_direction
FROM paired WHERE speed IS NOT NULL AND direction IS NOT NULL GROUP BY station ORDER BY station;
