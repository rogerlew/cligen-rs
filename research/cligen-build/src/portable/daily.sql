-- Apply the original station-climate/daily.sql control rule to both sources.
CREATE TEMP MACRO controls(relation_name) AS TABLE
 WITH months AS (
  SELECT station,month_start,line,first_day,last_day
  FROM query_table(relation_name) JOIN sites USING(station)
  WHERE element='PRCP' AND month_start<=last_day AND last_day(month_start)>=first_day
 ), cells AS (
  SELECT station,month_start+i::INT AS dt,substring(line,22+8*i,8) AS cell
  FROM months CROSS JOIN range(31) t(i)
  WHERE dt>=first_day AND dt<=last_day AND dt<=last_day(month_start)
 )
 SELECT station,dt,trim(cell[6]) AS mflag,cell[8] AS source,cell[:5]::INT AS tenths
 FROM cells WHERE cell[:5]::INT>=0 AND cell[6] IN (' ','T') AND cell[7]=' '
 AND cell[8] NOT IN (' ','S','2','M');
CREATE TEMP TABLE before_controls AS FROM controls('original.monthly');
CREATE TEMP TABLE after_controls AS FROM controls('packed');
