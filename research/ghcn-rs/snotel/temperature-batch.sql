.bail on
SET threads=2;
SET memory_limit='1GB';
CREATE TEMP TABLE pairs AS FROM read_csv(getvariable('dir')||'/pairs.tmp',header=false,auto_detect=false,
 columns={'name':'VARCHAR','lon':'DOUBLE','lat':'DOUBLE','z':'INTEGER','d':'DATE','tmin':'DOUBLE',
 'site':'VARCHAR','x':'DOUBLE','y':'DOUBLE','elev':'INTEGER','stamp':'DATE','tmax':'DOUBLE'});
SELECT if(count(*)>0 AND countif((name,lat,lon,z,d) IS DISTINCT FROM (site,y,x,elev,stamp))=0,
 'pass',error('mismatched min/max labels')) AS pairing FROM pairs;
COPY (SELECT name,lat,lon,d,tmin,tmax FROM pairs) TO (getvariable('dir')||'/data.parquet') (FORMAT parquet);
