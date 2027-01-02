.bail on
SET threads=1;
CREATE TEMP VIEW gauges AS SELECT s.station id,g.* FROM stations g JOIN 'sites.csv' s
 ON g.station='USW000'||right(s.station,5) AND abs(g.latitude-s.lat)<.01 AND abs(g.longitude-s.lon)<.01 AND s.state=g.state;
SELECT IF(count(*)=142 AND count(distinct id)=142 AND countif(mx30_method='Fullhart')=142,1,error('crosswalk')) FROM gauges;
COPY (SELECT s.station,s.cohort,s.state,s.gauge,g.station ghcn,g.latitude,g.longitude,g.mx30_method FROM 'sites.csv' s LEFT JOIN gauges g ON g.id=s.station ORDER BY s.station) TO 'crosswalk.csv' (HEADER);
COPY (SELECT id,month,latitude,wet_mm/25.4,wet_sd_mm/25.4,wet_skew,wet_after_wet,wet_after_dry,
 tmax_c*1.8+32,tmin_c*1.8+32,tmax_sd_c*1.8,tmin_sd_c*1.8,solar_mj_m2/.04184,solar_sd_mj_m2/.04184,
 dew_c*1.8+32,mx30_mm_h/50.8 FROM monthly JOIN gauges USING(station) ORDER BY id,month) TO 'weather.csv' (HEADER false);
-- At one singleton sector SD is zero so skew cannot affect speed.
COPY (SELECT id,month,sector_id,frequency*100,mean_ms,sd_ms,if(samples=1 AND sd_ms=0,0,skew)
 FROM wind_sectors JOIN gauges USING(station) WHERE sector_id>=0 ORDER BY id,month,sector_id) TO 'wind.csv' (HEADER false);
COPY (SELECT station,strict::int FROM 'donors.parquet' ORDER BY station,y,m,dom) TO 'training.csv' (HEADER false);
COPY (SELECT q.station,q.y,q.m,q.dom,q.depth,m.wi,h.wi,u."offset" FROM 'queries.parquet' q
 JOIN 'mx.parquet' m USING(station,m,depth) JOIN 'adjusted.parquet' h USING(station,m,depth)
 JOIN 'us.csv' u USING(station) ORDER BY station,y,m,dom) TO 'paired.csv' (HEADER false);
