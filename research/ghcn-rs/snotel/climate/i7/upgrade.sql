.bail on
BEGIN TRANSACTION;
CREATE TABLE i7_factors AS SELECT * FROM 'parallel/factors.csv' ORDER BY station;
CREATE TABLE i7_monthly AS SELECT * FROM 'parallel/months.csv' ORDER BY station,month;
ALTER TABLE stations ADD COLUMN mx30_factor DOUBLE;
ALTER TABLE stations ADD COLUMN mx30_method VARCHAR;
UPDATE stations SET mx30_factor=fullhart_factor,mx30_method='Fullhart' WHERE fullhart_factor IS NOT NULL;
UPDATE stations s SET mx30_factor=i.factor,mx30_method='I7' FROM i7_factors i
 WHERE s.station=i.station AND s.climate_class='Dsb' AND s.fullhart_factor IS NULL;
UPDATE monthly m SET mx30_mm_h=m.mx1_mm_h*s.mx30_factor FROM stations s
 WHERE m.station=s.station AND s.mx30_method='I7' AND m.mx30_mm_h IS NULL;
UPDATE identity SET schema_id='snotel-climate-v2' WHERE schema_id='snotel-climate-v1';
COMMIT;
CHECKPOINT;
