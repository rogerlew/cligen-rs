-- Compare native DuckDB types and per-day payloads independently of Rust.
.bail on
SET threads=3;
CREATE MACRO octets(x) AS list_transform(range(octet_length(x)),lambda i: ('0x'||substr(hex(x),1+i*2,2))::UTINYINT);
CREATE MACRO positive(x) AS list_filter(x,lambda v: v>0);
CREATE MACRO weight(x) AS list_transform(positive(x),lambda v: greatest(1,floor(255*v/list_max(x)+0.5))::UTINYINT);
CREATE TEMP TABLE physical AS
 SELECT 'list' layout,name,type,type_length,converted_type FROM parquet_schema('run/list/GHCN-USW00000209.parquet') WHERE name='item'
 UNION ALL SELECT 'fixed',name,type,type_length,converted_type FROM parquet_schema('run/fixed/GHCN-USW00000209.parquet') WHERE name='temp_c'
 UNION ALL SELECT 'binary',name,type,type_length,converted_type FROM parquet_schema('run/binary/GHCN-USW00000209.parquet') WHERE name='temp_c';
SELECT if(countif(type='INT32' AND converted_type='UINT_8')=7 AND countif(type='FIXED_LEN_BYTE_ARRAY' AND type_length='24')=1
 AND countif(type='BYTE_ARRAY')=1,'pass',error('physical types')) AS types_ok FROM physical;
COPY (SELECT DISTINCT * FROM physical ORDER BY layout) TO 'types.csv' (HEADER);
CREATE TEMP TABLE comparisons AS
SELECT a.network,a.station,count(*) AS dates,countif(a.valid_hours<>16777215) partial_days,
 countif(month(a.date)=2 AND day(a.date)=29) leap_days,
 countif(
  a.temp_c<>octets(b.temp_c) OR a.temp_c<>octets(c.temp_c) OR
  a.dew_c<>octets(b.dew_c) OR a.dew_c<>octets(c.dew_c) OR
  a.rh_pct<>octets(b.rh_pct) OR a.rh_pct<>octets(c.rh_pct) OR
  a.wind_ms<>octets(b.wind_ms) OR a.wind_ms<>octets(c.wind_ms) OR
  a.wind_deg<>octets(b.wind_deg) OR a.wind_deg<>octets(c.wind_deg) OR
  a.precip_mm<>positive(octets(b.precip_mm)) OR a.precip_mm<>octets(c.precip_mm) OR
  a.solar_j_m2<>positive(octets(b.solar_j_m2)) OR a.solar_j_m2<>octets(c.solar_j_m2) OR
  a.precip_mm<>weight(d.precip_mm) OR a.solar_j_m2<>weight(d.solar_j_m2) OR
  bit_count(a.wet_hours)<>len(a.precip_mm) OR bit_count(a.lit_hours)<>len(a.solar_j_m2) OR
  a.fill_mask<>d.fill_mask OR a.review_mask<>d.review_mask OR a.outside_mask<>d.outside_mask
 ) AS bad
FROM read_parquet(['run/list/GHCN-USW00000209.parquet','run/list/SNOTEL-2170-NV-SNTL.parquet']) a
 JOIN read_parquet(['run/fixed/GHCN-USW00000209.parquet','run/fixed/SNOTEL-2170-NV-SNTL.parquet']) b USING(network,station,date)
 JOIN read_parquet(['run/binary/GHCN-USW00000209.parquet','run/binary/SNOTEL-2170-NV-SNTL.parquet']) c USING(network,station,date)
 JOIN read_parquet(['run/exact/GHCN-USW00000209.parquet','run/exact/SNOTEL-2170-NV-SNTL.parquet']) d USING(network,station,date)
GROUP BY 1,2;
SELECT if(count(*)=2 AND sum(dates)=8161 AND sum(partial_days)=2 AND sum(leap_days)=6 AND sum(bad)=0,'pass',error('cross-reader mismatch')) AS interop FROM comparisons;
COPY (FROM comparisons ORDER BY network) TO 'interop.csv' (HEADER);
