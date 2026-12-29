.bail on
SET threads=1;
CREATE TABLE pairs AS FROM 'pairs.parquet';
CREATE TABLE requested AS
SELECT key,id,links.km,(left_hour+j) AS hr,j
 FROM pairs JOIN 'links.parquet' USING(station),range(-1,3) AS r(j);
CREATE TABLE windows AS
WITH obs AS (SELECT id,element,first_hour+generate_subscripts(data,1)-1 AS hr,unnest(data) AS value
 FROM 'series.parquet')
SELECT key,id,km,j,
 max(value) FILTER(element='precipitation') AS mm,
 max(value) FILTER(element='wind_speed') AS speed,
 max(value) FILTER(element='wind_direction') AS direction
 FROM requested JOIN obs USING(id,hr) WHERE isfinite(value) GROUP BY ALL;

-- Rain covers [L-1,L+3). Wind reports are instantaneous near L,L+1,L+2.
CREATE TABLE rain AS
WITH total AS (
 SELECT key,id,km,sum(mm) AS volume,sum(mm*j) AS moment,
 max(mm) FILTER(j=-1) AS before_mm,max(mm) FILTER(j=2) AS after_mm,
 max(mm) FILTER(j=0) AS left_mm,max(mm) FILTER(j=1) AS right_mm
 FROM windows GROUP BY ALL HAVING count(mm)=4 AND min(mm)>=0)
SELECT key,count(*) AS gauges,countif(volume>0) AS wet_gauges,min(km) rain_km,
 avg((volume>0)::INT) AS wet_fraction,avg(volume) AS mean_volume,
 avg(before_mm/volume) FILTER(volume>0) AS lead_share,
 avg(after_mm/volume) FILTER(volume>0) AS lag_share,
 avg((right_mm-left_mm)/volume) FILTER(volume>0) AS shift_share,
 CASE WHEN countif(volume>0)>=2 THEN stddev_pop(moment/volume) FILTER(volume>0) END AS spread
 FROM total GROUP BY key;
CREATE TABLE wind AS
WITH vectors AS (
 SELECT *,if(speed>0 AND direction>0 AND direction<=360,radians(direction),NULL) AS theta
 FROM windows WHERE j>=0 AND speed>=0),
 steps AS (
 SELECT key,id,km,list(speed ORDER BY j) s,list(theta ORDER BY j) t,count(theta) AS valid
 FROM vectors GROUP BY ALL HAVING count(*)=3)
SELECT key,arg_min(km,(km,id)) AS speed_km,
 arg_min(s[2]-s[1],(km,id)) AS speed1,arg_min(s[3]-s[2],(km,id)) AS speed2,
 min(km) FILTER(valid=3) AS turn_km,
 arg_min(1-cos(t[2]-t[1]),(km,id)) FILTER(valid=3) AS turn1,
 arg_min(1-cos(t[3]-t[2]),(km,id)) FILTER(valid=3) AS turn2
 FROM steps GROUP BY key;
CREATE TABLE inputs AS
WITH src AS (
 SELECT *,left_hour-start_hour+1 AS idx,least(h,greatest(l,r))/h AS ratio,
 ln(h/100.) AS scale_h FROM pairs)
SELECT key,station,state,lat,lon,start_hour,(start_hour+len(depth))::INT AS stop_hour,
 left_hour,h,scale_h,ratio,ratio^2 AS ratio2,(l>=r)::DOUBLE AS side,
 depth[idx-1]/h AS outer1,depth[idx+2]/h AS outer2,
 (h+greatest(l,r))/list_sum(depth) AS pair_share,
 ln(len(list_filter(depth,lambda v:v>0))) AS wet,ln(len(depth)-12) AS span,
 ln(list_sum(depth)/100.) AS amount,ratio*scale_h AS interaction,
 peak_t,next_t,peak_td,next_td,peak_vpd,next_vpd,
 peak_p,next_p,speed1,speed2,turn1,turn2,
 wet_fraction,ln(1+100*mean_volume/h) AS relative_rain,lead_share,lag_share,shift_share,spread,
 km AS pressure_km,speed_km,turn_km,rain_km,coalesce(gauges,0) AS gauges,coalesce(wet_gauges,0) AS wet_gauges
 FROM src LEFT JOIN wind USING(key) LEFT JOIN rain USING(key);
SELECT IF(count(*)=2761 AND count(DISTINCT key)=2761 AND countif(ratio<=0 OR ratio>1
 OR (turn1 IS NOT NULL AND speed1 IS NULL) OR gauges<wet_gauges)=0,'pass',error('feature keys')) AS support FROM inputs;
COPY (SELECT * FROM inputs ORDER BY key) TO 'inputs.parquet' (FORMAT PARQUET);
COPY (SELECT station,state,count(*) AS events,count(peak_t) AS thermodynamic,count(peak_p) AS pressure,
 count(speed1) AS speed,count(turn1) AS direction,countif(gauges>=1) AS neighbor_rain,
 countif(gauges>=2) AS two_neighbors,countif(wet_gauges>=1) AS wet_neighbor,
 countif(wet_gauges>=2) AS two_wet,round(median(speed_km),2) AS speed_km,round(median(turn_km),2) AS turn_km,
 round(median(rain_km),2) AS rain_km FROM inputs GROUP BY station,state ORDER BY station)
 TO 'inventory.csv' (HEADER);
