-- Attach the GHCN and SNOTEL archives as g and s, respectively, read-only.
CREATE TEMP VIEW q0_stations AS
 SELECT 'GHCN' AS network,station,name,state,latitude,longitude,elevation_m,climate_class,
 offset_hours,first_local,last_local,whole_years_in_span,span_hours,
 air_model,moisture_model,rain_model,wind_model,solar_model,prism,
 fullhart_factor AS mx30_factor,'Fullhart' AS mx30_method FROM g.stations
 UNION ALL
 SELECT 'SNOTEL',station,name,state,latitude,longitude,elevation_m,climate_class,
 offset_hours,first_local,last_local,whole_years_in_span,span_hours,
 air_model,moisture_model,rain_model,wind_model,solar_model,prism,
 mx30_factor,mx30_method FROM s.stations;

CREATE TEMP VIEW q0_support AS
 SELECT 'GHCN' AS network,* FROM g.support UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.support;
CREATE TEMP VIEW q0_monthly AS
 WITH peaks AS (SELECT station,m AS month,avg(month_peak_mm ORDER BY y) AS mx1_mm_h
 FROM g.support GROUP BY station,m)
 SELECT 'GHCN' AS network,b.*,p.mx1_mm_h FROM g.monthly b LEFT JOIN peaks p USING(station,month)
 UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.monthly;
CREATE TEMP VIEW q0_observed_monthly AS
 SELECT 'GHCN' AS network,* FROM g.observed_monthly
 UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.observed_monthly;
CREATE TEMP VIEW q0_annual AS
 SELECT 'GHCN' AS network,* FROM g.annual UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.annual;
CREATE TEMP VIEW q0_daily AS
 SELECT 'GHCN' AS network,* FROM g.daily UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.daily_controls;
CREATE TEMP VIEW q0_hourly AS
 SELECT 'GHCN' AS network,* FROM g.hourly UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.hourly;
CREATE TEMP VIEW q0_wind_sectors AS
 SELECT 'GHCN' AS network,* FROM g.wind_sectors UNION ALL BY NAME SELECT 'SNOTEL' AS network,* FROM s.wind_sectors;
