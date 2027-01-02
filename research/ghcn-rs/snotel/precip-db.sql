.bail on
SET threads=8;
SET memory_limit='12GB';
ATTACH 'preflight.duckdb' AS ref (READ_ONLY);
CREATE MACRO local_stamp(h) AS TIMESTAMP '1980-01-01' + h * INTERVAL 1 HOUR;
CREATE MACRO role_for(held,yr) AS CASE
 WHEN held AND yr BETWEEN 2019 AND 2021 THEN 'excluded'
 WHEN yr>=2022 THEN if(held,'both','time')
 WHEN held THEN 'station' ELSE 'development' END;
CREATE TABLE stations AS SELECT *,id!='2170:NV:SNTL' AND
 ('0x'||left(sha256('sntl-precip-v1/'||id||'/station'),16))::UBIGINT%5=0 AS reserved_site
 FROM ref.panel ORDER BY id;
CREATE TABLE blocks AS FROM read_csv('blocks/*.csv',header=false,columns={
 block:'INTEGER',id:'VARCHAR',fold:'VARCHAR',kind:'VARCHAR',core_start:'INTEGER',core_end:'INTEGER',
 mask_start:'INTEGER',mask_end:'INTEGER',gauge_start:'INTEGER',gauge_end:'INTEGER',era:'BOOLEAN',strict_site:'BOOLEAN'})
 ORDER BY block;
CREATE TABLE hourly AS FROM read_parquet('hourly/*.parquet');
CREATE TABLE daily AS FROM read_parquet('daily/*.parquet');
CREATE VIEW targets AS
 SELECT b.*,local_stamp(core_start) AS local_start,local_stamp(core_end) AS local_end,
 core_start-s.utc_offset AS utc_start,core_end-s.utc_offset AS utc_end,
 gauge_end-gauge_start AS gauge_gap_h,(core_end-core_start)//24 AS days
 FROM blocks b JOIN stations s USING(id);
-- Convenience training views prevent accidental use of stations/years
-- assigned to provisional evaluation for fitting pooled parameters.
CREATE VIEW training_hourly AS
 SELECT h.* FROM hourly h JOIN stations USING(id)
 WHERE NOT reserved_site AND h.t<date_diff('hour',DATE '1980-01-01',DATE '2022-01-01');
CREATE VIEW training_daily AS
 SELECT d.* FROM daily d JOIN stations USING(id)
 WHERE NOT reserved_site AND d.t<date_diff('hour',DATE '1980-01-01',DATE '2022-01-01');
CREATE VIEW development_blocks AS SELECT * FROM targets WHERE fold='development';
CHECKPOINT;
