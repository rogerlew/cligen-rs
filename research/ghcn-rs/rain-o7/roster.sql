-- Candidate definitions from the prior rain confirmation precede this query.
CREATE TABLE fresh AS SELECT a.*, a.y IN (SELECT y FROM previous b WHERE a.x=b.x) AS previous_cell
 FROM candidates a ANTI JOIN 'combined/sites.csv' USING(station)
 ANTI JOIN 'combined/prior/sites.csv' USING(station)
 WHERE left(station,3) IN ('USC','USW');
COPY (SELECT station FROM fresh ORDER BY station) TO 'selected.csv' (HEADER);
COPY (FROM fresh ORDER BY station) TO 'fresh.csv' (HEADER);
SELECT count(*),countif(previous_cell) FROM fresh;
