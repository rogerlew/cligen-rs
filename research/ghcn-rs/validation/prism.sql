-- Working directory contains raw PRISM explorer tables and the fixed 48-site roster.
SET threads=1;
CREATE TEMP TABLE points AS FROM read_csv('sites.txt', delim=' ', header=false, columns={'id':'VARCHAR','lat':'DOUBLE','lon':'DOUBLE'});
CREATE TEMP TABLE lows AS SELECT name AS station, longitude AS lon, latitude AS lat, date::DATE AS d, "tmin (degrees C)"::DOUBLE AS tmin FROM read_csv('tmin-*.part',skip=10,header=true);
CREATE TEMP TABLE highs AS SELECT name AS station, longitude AS lon, latitude AS lat, date::DATE AS d, "tmax (degrees C)"::DOUBLE AS tmax FROM read_csv('tmax-*.part',skip=10,header=true);
CREATE TEMP TABLE valid AS SELECT station, datediff('day',DATE '2022-01-02',d)::INTEGER AS idx,tmin,tmax
FROM lows JOIN highs USING(station,lon,lat,d)
JOIN points p ON station=p.id AND lows.lat=p.lat AND lows.lon=p.lon
WHERE d BETWEEN DATE '2022-01-02' AND DATE '2025-01-02' AND tmin BETWEEN -100 AND tmax AND tmax<=65;
SELECT IF(count(*)=52656 AND count(DISTINCT (station,idx))=52656 AND (SELECT count(*) FROM lows)=52656 AND (SELECT count(*) FROM highs)=52656,'ok',error('PRISM coverage')) AS prism FROM valid;
COPY (FROM valid ORDER BY station,idx) TO 'prism.parquet' (FORMAT parquet,compression zstd);
