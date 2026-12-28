-- Persist gap, block and answer tables. Leave dense vectors in their native Parquet.
SET preserve_insertion_order=false;
SET memory_limit='12GB';
SET enable_progress_bar=false;
CREATE MACRO utc_hour(a) AS timestamp '1980-01-01'+a*interval '1 hour';
CREATE MACRO site(p) AS string_split(replace(p,chr(92),'/'),'/')[-2];
ATTACH 'panels.building' AS obs;
CREATE TABLE obs.processed(station varchar primary key);
INSERT INTO obs.processed SELECT site(file) FROM glob('@SCREEN@/US*/complete');
CREATE TABLE obs.quality AS SELECT station,element,utc_hour(a) AS first_hour,utc_hour(b) AS last_hour,
    span_hours,valid_hours,max_gap,long_gap_hours,eligible
    FROM read_csv('@SCREEN@/US*/quality.csv',header=false,auto_detect=false,columns={'station':'VARCHAR','element':'VARCHAR',
    'a':'INT','b':'INT','span_hours':'INT','valid_hours':'INT','max_gap':'INT','long_gap_hours':'INT','eligible':'BOOLEAN'});
CREATE TABLE obs.gaps AS SELECT site(filename) AS station,
    ['temperature','precipitation','dew_point_temperature','relative_humidity','wind_speed','wind_direction'][k+1] AS element,
    utc_hour(a) AS first_hour,utc_hour(a+n-1) AS last_hour,n AS n_hours
    FROM read_parquet('@SCREEN@/US*/gaps.parquet',filename=true);
CREATE VIEW obs.panels AS SELECT string_split(filename,'/')[-2] AS station,element,
    timestamp '1980-01-01'+a*interval '1 hour' AS first_hour,vals
    FROM read_parquet('@SCREEN@/US*/panels.parquet',filename=true);
USE obs;
CREATE VIEW targets AS SELECT station,max(first_hour) AS first_hour,min(last_hour) AS last_hour
    FROM quality WHERE element IN ('temperature','precipitation') GROUP BY station HAVING
    count(*)=2 AND bool_and(eligible) AND date_diff('hour',max(first_hour),min(last_hour))+1>=87660;
USE memory;
CHECKPOINT obs;
SELECT count(*) AS joint_targets FROM obs.targets;
ATTACH 'masked.building' AS masked;
CREATE TABLE masked.blocks AS SELECT station,utc_hour(a) AS start_hour,hours,role FROM
    read_csv('@MASK@/*/US*/blocks.csv',header=false,auto_detect=false,
    columns={'station':'VARCHAR','a':'INT','hours':'INT','role':'VARCHAR'});
CREATE VIEW masked.inputs AS SELECT string_split(filename,'/')[-2] AS station,element,
    timestamp '1980-01-01'+a*interval '1 hour' AS first_hour,vals,string_split(filename,'/')[-3] AS role
    FROM read_parquet('@MASK@/*/US*/inputs.parquet',filename=true);
CHECKPOINT masked;
SELECT role,count(DISTINCT station) AS sites,count(*) AS series FROM masked.inputs GROUP BY role;
ATTACH 'development.building' AS dev;
CREATE TABLE dev.answers AS SELECT site(filename) AS station,element,utc_hour(t) AS utc,actual
    FROM read_parquet('@MASK@/dev/US*/answers.parquet',filename=true);
CHECKPOINT dev;
ATTACH 'reserved.building' AS reserved;
CREATE TABLE reserved.answers AS SELECT site(filename) AS station,element,utc_hour(t) AS utc,actual
    FROM read_parquet('@MASK@/test/US*/answers.parquet',filename=true);
CHECKPOINT reserved;
