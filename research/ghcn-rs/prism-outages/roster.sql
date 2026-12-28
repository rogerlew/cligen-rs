SET threads=1;
COPY (SELECT station, role='test' AS continental,
station IN (SELECT station FROM '@P@/20261228-humidity-validation/artifacts/sites.csv'
 UNION SELECT station FROM '@P@/20261228-h11/artifacts/sites.csv' UNION SELECT station FROM '@P@/20261228-h12/artifacts/sites.csv' UNION SELECT station FROM '@P@/20261228-h13/artifacts/sites.csv') AS returning_site,
station IN (SELECT donor FROM '@P@/20261228-humidity-validation/artifacts/edges.csv'
 UNION SELECT donor FROM '@P@/20261228-h11/artifacts/edges.csv'
 UNION SELECT donor FROM '@P@/20261228-h12/artifacts/edges.csv'
 UNION SELECT donor FROM '@P@/20261228-h13/artifacts/edges.csv'
 UNION SELECT donor FROM '@P@/20261228-humidity/artifacts/edges.csv'
 UNION SELECT donor FROM '@P@/20261228-temperature-validation/artifacts/edges.csv') AS prior_donor
FROM 'sites.csv' ORDER BY station) TO 'cohorts.csv' (header);
