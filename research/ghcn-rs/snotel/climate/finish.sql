CREATE VIEW calendar AS SELECT station,first_local,last_local,whole_years_in_span,span_hours FROM stations;
CREATE VIEW daily_controls AS SELECT d.*,c.tmin_c AS reported_tmin_c,c.tmax_c AS reported_tmax_c,c.tmin_grade,c.tmax_grade,c.precip_grade,c.pulse_rejected,c.precip_mm AS reported_precip_mm
 FROM daily d LEFT JOIN controls c USING(station,local_date);
CHECKPOINT;
CREATE TABLE grades AS FROM (VALUES (0,'no accepted reading'),(1,'estimated by agency'),(2,'corrected'),(3,'verified')) g(code,meaning);
CREATE TABLE methods AS FROM (VALUES
 ('air_method',0,'AWDB TOBS'),('air_method',1,'bridge or ERA5 with available peers'),
 ('air_method',2,'PRISM adjustment'),('air_method',3,'daily station adjustment'),
 ('air_method',4,'large disagreement fallback'),('air_method',5,'S8 estimated control changed S7'),
 ('moisture_route',1,'AWDB RHUM'),('moisture_route',2,'AWDB RHUMV'),('moisture_route',3,'from DPTP'),
 ('moisture_route',5,'R5 internal'),('moisture_route',6,'R6 external'),('moisture_route',7,'R6 on flagged air'),
 ('rain_method',0,'AWDB hourly PRCP'),('rain_method',7,'P7 background'),('rain_method',8,'P8 background'),
 ('speed_method',2,'N2'),('speed_method',4,'N4'),('speed_method',5,'AWDB WSPDV'),('speed_method',7,'N7'),
 ('bearing_method',2,'N2 or circular bridge'),('bearing_method',4,'N4'),('bearing_method',5,'AWDB WDIRV'),('bearing_method',7,'N7')
 ) t(field,code,meaning);
CREATE TABLE diagnostics AS FROM (VALUES
 ('rain_flags',1,'constrained by nondecreasing gauge brackets'),('rain_flags',2,'bounded daily outage budget'),
 ('rain_flags',4,'daily control absent or rejected'),('rain_flags',8,'direct observations conflict with proposed total'),
 ('wind_flags',1,'hourly mean at least 30 m/s'),('wind_flags',2,'mean exceeds co-stamped WSPDX by over 5 m/s'),
 ('wind_flags',4,'at least 24 consecutive reported calm hours'),
 ('solar_flags',1,'reported energy exceeds 12 kWh/m2'),('solar_flags',2,'reading above 1350 W/m2'),
 ('solar_flags',4,'reading above 100 W/m2 in darkness'),('solar_flags',8,'all zero with grid envelope over 2.5 kWh/m2'),
 ('thermo_flags',1,'filled air'),('thermo_flags',2,'filled RH'),('thermo_flags',4,'filled dew point'),
 ('thermo_flags',8,'outside DPTP record'),('thermo_flags',16,'derived companion'),
 ('thermo_flags',32,'inconsistent observations'),('thermo_flags',64,'reported zero RH')
 ) t(field,bit_value,meaning);
SELECT if(count(name)=652 AND count(DISTINCT station)=652,'pass',error('station metadata')) AS names FROM stations;
CHECKPOINT;
