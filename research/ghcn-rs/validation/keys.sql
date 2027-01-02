-- A scorer-only index derived from original gap metadata. No weather values.
ATTACH '@NATIONAL@/panels.duckdb' AS panel (READ_ONLY);
CREATE TEMP TABLE b AS FROM 'blocks.parquet';
CREATE TEMP TABLE candidates AS SELECT station,unnest(range(i,j))::INTEGER AS idx,w FROM b;
CREATE TEMP TABLE gaps AS SELECT station,
    date_diff('hour',TIMESTAMP '2022-01-02 08:00',first_hour) AS i,n_hours
    FROM panel.gaps WHERE element='temperature' AND station IN (SELECT station FROM b)
    AND last_hour>=TIMESTAMP '2022-01-02 08:00' AND first_hour<TIMESTAMP '2025-01-02 08:00';
CREATE TEMP TABLE expected AS SELECT c.* FROM candidates c ANTI JOIN gaps g ON c.station=g.station AND c.idx>=g.i AND c.idx<g.i+g.n_hours;
SELECT IF(count(*)=69752 AND count(DISTINCT (station,idx))=69752,'ok',error('block membership')) FROM candidates;
COPY (FROM expected ORDER BY station,idx) TO 'expected.parquet' (format parquet,compression zstd);
COPY (SELECT p.*,coalesce(n,0) AS hidden,26304-visible-coalesce(n,0) AS natural
FROM read_csv('preflight.csv') p LEFT JOIN (SELECT station,count(*) AS n FROM expected GROUP BY station) USING(station)
ORDER BY station) TO 'membership.csv' (header);
SELECT count(*),sum(visible),sum(hidden),sum("natural"),min(hidden) FROM 'membership.csv';
