.bail on
SET threads=2;
SET memory_limit='1450MB';
CREATE TEMP TABLE limits AS SELECT split_part(parse_filename(filename),'.',1)::INT AS sid,
 min(t) AS first_t,max(t)+1 AS stop_t FROM read_parquet('thermal/masked/*.parquet',filename=true)
 WHERE temp IS NOT NULL GROUP BY 1;
CREATE TEMP TABLE active AS FROM 'active.parquet';
CREATE TEMP TABLE roster AS SELECT s.*,l.first_t,l.stop_t,a.donor,h.rh_first
 FROM 'stations.parquet' s JOIN limits l USING(sid) LEFT JOIN active a USING(sid)
 LEFT JOIN (SELECT sid::INT AS sid,min(t) AS rh_first FROM 'source/*/*.parquet' WHERE rh IS NOT NULL GROUP BY 1) h USING(sid);
SELECT if(count(*)=693 AND count(rh_first)=82 AND countif(donor)=47 AND countif(donor AND reserved_site)=0
 AND countif(first_t<lo OR stop_t>stop)=0,'pass',error('humidity panel')) AS panel FROM roster;
SELECT if(count(*)=0,'pass',error('source outside air support')) AS clipped FROM 'source/*/*.parquet'
 JOIN limits USING(sid) WHERE t<first_t OR t>=stop_t;
COPY (FROM roster ORDER BY sid) TO 'panel.parquet';
COPY (SELECT sid FROM active ORDER BY sid) TO 'active-sites' (HEADER false);
WITH ranked AS (SELECT id,lat,lon,d,file_row_number+1 AS pos FROM read_parquet('prism/dew.parquet',file_row_number=true)),
ordered AS (SELECT *,row_number() OVER(ORDER BY id) AS site FROM active WHERE state<>'AK')
SELECT if(count(*)=70*10958 AND countif(pos<>(site-1)*10958+1+(d-DATE '1996-01-01'))=0,
 'pass',error('PRISM moisture order')) AS prism FROM ranked JOIN ordered USING(id,lat,lon);
SELECT if(count(*)=56*9498 AND countif(a.td<>b.td)=0,'pass',error('PRISM overlap')) AS seam
 FROM 'history/prism/dew.parquet' a JOIN 'prism/dew.parquet' b USING(id,d,lat,lon);
