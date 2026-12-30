.bail on
SET threads=8;
SET memory_limit='8GB';
CREATE TEMP VIEW p AS SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename) FROM read_parquet('precip/*.parquet',filename=true);
CREATE TEMP VIEW c AS SELECT split_part(parse_filename(filename),'.',1)::INT sid,* EXCLUDE(filename) FROM read_parquet('controls/*.parquet',filename=true);
-- Reject a ceiling-valued estimated control only when its entire mass
-- comes and goes in an isolated estimated midnight pulse between identical
-- verified readings. Never treat the annual reset as a pulse.
COPY (WITH g AS (SELECT sid,t//24-1 AS day,gauge,qg,t,lead(gauge) OVER w AS following,lag(gauge) OVER w AS previous,
 lead(qg) OVER w AS qn,lag(qg) OVER w AS ql FROM p WHERE t%24<=1 OR t%24=23 WINDOW w AS (PARTITION BY sid ORDER BY t))
 SELECT id,sid,day,total,previous,gauge,following FROM c JOIN g USING (sid,day) JOIN 'panel.parquet' USING(sid)
 WHERE t%24=0 AND qp=1 AND total=254 AND qg=1 AND g.ql=3 AND qn=3 AND previous=following
 AND abs(gauge-previous-total)<1e-7 AND strftime(date '1980-01-01'+day,'%m-%d')<>'09-30') TO 'pulse.parquet';
SELECT if(count(*)=1 AND min(id)='719:OR:SNTL' AND min(day)=15432,'pass',error('control rejection')) AS pulse FROM 'pulse.parquet';
-- Estimated states include midnight corrections. Use verified or corrected
-- states as constraints and retain every grade in the raw observation fields.
COPY (SELECT sid,t,if(qg>=2,gauge,NULL) AS gauge_mm FROM p ORDER BY sid,t) TO 'rain/hours.parquet';
COPY (SELECT sid,day*24 AS t,if(a.id IS NULL,c.total,NULL) AS daily_mm FROM c LEFT JOIN 'pulse.parquet' a USING(sid,day) ORDER BY sid,day) TO 'rain/days.parquet';
