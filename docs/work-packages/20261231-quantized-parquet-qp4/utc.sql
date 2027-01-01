-- Independent join of four complete site streams on UTC interval start.
-- Constrain both network and original station ID. A local date is not a join key.
CREATE TEMP VIEW single_site AS FROM 'separate.parquet';
CREATE TEMP TABLE common AS
 SELECT a.utc_hour, a.precip_m AS bowie_m, b.precip_m AS hatteras_m,
        c.precip_m AS porter_m, d.precip_m AS rex_m
 FROM (FROM single_site WHERE network='GHCN' AND station='USW00000209') a
 JOIN (FROM single_site WHERE network='GHCN' AND station='USW00093729') b USING(utc_hour)
 JOIN (FROM single_site WHERE network='SNOTEL' AND station='2170:NV:SNTL') c USING(utc_hour)
 JOIN (FROM single_site WHERE network='SNOTEL' AND station='911:WA:SNTL') d USING(utc_hour);
COPY (FROM common ORDER BY utc_hour) TO 'shared-precip.parquet' (COMPRESSION ZSTD);
