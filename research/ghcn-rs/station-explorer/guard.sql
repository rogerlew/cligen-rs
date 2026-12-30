-- Check source identity before reading large tables.
SELECT if(version()='v2.0.1' AND (SELECT count(*) FROM g.identity)=1 AND (SELECT count(*) FROM s.identity)=1
 AND (SELECT schema_id='station-climate-v2' AND window_start='1996-01-01' AND window_end='2025-12-31'
 AND hour_basis='fixed offset, interval start' AND inputs_sha256='5f7aaa6d2e220c932ff5448f5d5889ef80b098722714033487887d2950f7e3ac'
 FROM g.identity)
 AND (SELECT schema_id='snotel-climate-v3' AND network='NRCS AWDB' AND parameter_first_year=1996
 AND parameter_last_year=2025 AND calendar='UTC interval starts, local dates on fixed AWDB offsets' FROM s.identity),
 'pass',error('Q0 archive version or calendar mismatch')) AS identity_check;

CREATE TEMP TABLE expected_layout AS FROM read_csv('schema.csv', all_varchar=true);
CREATE TEMP TABLE actual_layout AS
 SELECT database_name AS db,table_name AS relation,sha256(string_agg(column_name||':'||data_type,',' ORDER BY column_index)) AS layout_sha256
 FROM duckdb_columns() WHERE database_name IN ('g','s') AND NOT internal GROUP BY 1,2;
SELECT if(count(*)=0,'pass',error('Q0 missing or incompatible source relation')) AS layout_check
 FROM expected_layout FULL JOIN actual_layout USING(db,relation,layout_sha256)
 WHERE expected_layout.db IS NULL OR actual_layout.db IS NULL;

CREATE TEMP VIEW required_bits AS SELECT field.bit AS bit_value,field.label AS variable
 FROM (SELECT unnest(channels) AS field FROM read_json_auto('fields.json'));
SELECT if((SELECT count(*) FROM g.flags)=6 AND (SELECT count(*) FROM s.flags)=6
 AND (SELECT count(*) FROM (FROM required_bits EXCEPT ALL FROM g.flags))=0
 AND (SELECT count(*) FROM (FROM required_bits EXCEPT ALL FROM s.flags))=0,
 'pass',error('Q0 mask dictionary mismatch')) AS masks_check;
