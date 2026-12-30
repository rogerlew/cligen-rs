.bail on
-- Beck 1/12 degree present-day grid with original AWDB coordinate precision.
COPY (WITH grid AS (SELECT hex(content) AS h FROM read_blob('kg.bin')),
 points AS (SELECT id,round((90-lat)*100000)::BIGINT*12//100000*4320+
 round((lon+180)*100000)::BIGINT*12//100000 AS pixel FROM 'panel.parquet'),
 codes AS (SELECT id,('0x'||substr(h,pixel*2+1,2))::INT AS code FROM points CROSS JOIN grid),
 names AS (SELECT id,['water','Af','Am','Aw','BWh','BWk','BSh','BSk','Csa','Csb','Csc','Cwa','Cwb',
 'Cwc','Cfa','Cfb','Cfc','Dsa','Dsb','Dsc','Dsd','Dwa','Dwb','Dwc','Dwd','Dfa','Dfb','Dfc','Dfd','ET','EF'][code+1] AS class FROM codes)
SELECT id,class,gauges,factor FROM names LEFT JOIN 'factors.csv' USING(class) ORDER BY id) TO 'factors.parquet';
