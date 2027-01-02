.bail on
SET threads=1;
CREATE TEMP TABLE roster AS SELECT stationTriplet AS id, name, stateCode AS state, latitude AS lat,longitude AS lon,
 elevation*0.3048 AS elevation_m,dataTimeZone::INT AS utc_offset,beginDate::TIMESTAMP AS first_stamp,endDate::TIMESTAMP AS last_stamp
 FROM read_json_auto('catalog/all.json');
CREATE TEMP TABLE sensors AS SELECT id,s.elementCode AS code,s.durationName AS freq,s.storedUnitCode AS units,
 s.heightDepth::INTEGER AS height_in,s.ordinal::INTEGER AS ordinal,s.dataPrecision AS decimals,s.derivedData AS derived,
 s.beginDate::TIMESTAMP AS first_stamp,s.endDate::TIMESTAMP AS last_stamp,
 concat(code,':',coalesce(s.heightDepth::VARCHAR,''),':',ordinal) AS element
 FROM (SELECT stationTriplet AS id,unnest(stationElements) AS s FROM read_json_auto('catalog/full/*.json',union_by_name=true))
 JOIN roster USING(id);
SELECT if(count(*)=934 AND count(distinct id)=934 AND countif(utc_offset NOT IN (-9,-8))=0,'pass',error('station coverage')) AS inventory FROM roster;
SELECT if(count(DISTINCT id)=934 AND count(*)=count(distinct(id,freq,element)) AND
 countif(first_stamp IS NULL OR last_stamp IS NULL OR last_stamp<first_stamp)=0,'pass',error('station element coverage')) AS catalog FROM sensors;
COPY (FROM roster ORDER BY id) TO 'roster.parquet' (FORMAT parquet);
COPY (FROM sensors ORDER BY id,freq,element) TO 'sensors.parquet' (FORMAT parquet);
-- Keep each request below the AWDB 500,000-value limit, including leap years.
-- Put the three-year development window first, with full record coverage after it.
CREATE TEMP TABLE jobs AS
WITH eligible AS (
 SELECT id,freq,element,year(first_stamp) AS a,least(2026,year(last_stamp)) AS b,
 CASE WHEN freq='HOURLY' THEN 54 WHEN freq='DAILY' THEN 1300 ELSE 18000 END AS budget,
 freq='HOURLY' AND ordinal=1 AND height_in IS NULL AND
 code IN ('TOBS','PREC','PRCP','TAVG','RHUM','RHUMV','DPTP','WDIRV','WDIR','WSPDV','WSPD','WTEQ','SNWD','SRADV','SWINV','SRAD') AS climate
 FROM sensors WHERE year(first_stamp)<=2026),
bands AS (
 SELECT *,row_number() OVER(PARTITION BY id,freq,climate ORDER BY element) AS n,
 (n-1)//least(budget,48) AS block_id FROM eligible),
limits AS (SELECT id,freq,climate,block_id,min(a) AS lo,max(b) AS hi,min(budget)//count(*) AS span
 FROM bands GROUP BY ALL),
epochs AS (
 SELECT limits.*,greatest(lo,start_year) AS first_year,least(hi,end_year) AS last_year
 FROM limits CROSS JOIN (VALUES (1,2018),(2019,2021),(2022,2026)) w(start_year,end_year)
 WHERE climate AND first_year<=last_year
 UNION ALL SELECT *,lo,hi FROM limits WHERE NOT climate),
windows AS (
 SELECT *,unnest(range(first_year,last_year+1,span)) AS y,least(last_year,y+span-1) AS z FROM epochs)
SELECT id,freq,climate,block_id,y,z,string_agg(element,',' ORDER BY element) AS codes,count(*) AS elements
 FROM windows JOIN bands USING(id,freq,climate,block_id)
 WHERE a<=z AND b>=y GROUP BY ALL;
COPY (SELECT concat(replace(id,':','_'),'_',freq,'_',climate::int,'_',block_id,'_',y,'_',z) AS key,
 id,freq,y,z,codes FROM jobs
 ORDER BY CASE WHEN climate AND y=2019 AND z=2021 THEN 0 WHEN freq='DAILY' THEN 1
 WHEN climate THEN 2 WHEN freq='HOURLY' THEN 4 ELSE 3 END,if(climate AND y=2019 AND z=2021,elements,0) DESC,z DESC,hash(id),key)
 TO 'queue' (HEADER false,DELIMITER ' ',QUOTE '');
SELECT freq,count(*) AS requests,sum(elements*(z-y+1)) AS element_years,max(elements*(z-y+1)) AS largest FROM jobs GROUP BY 1;
COPY (SELECT freq,code,units,count(DISTINCT id) AS stations,count(*) AS series,min(first_stamp) AS first_stamp
 FROM sensors GROUP BY ALL ORDER BY freq,code,units) TO 'inventory.csv' (HEADER);
