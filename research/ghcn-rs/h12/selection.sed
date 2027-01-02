/^AND ((role=/i\
AND (outside OR station NOT IN (SELECT station FROM '@P@/20261228-humidity-validation/artifacts/sites.csv' UNION SELECT station FROM '@P@/20261228-h11/artifacts/sites.csv'))
s|ORDER BY sha256(station)|ORDER BY station IN (SELECT station FROM '@P@/20261228-humidity-validation/artifacts/sites.csv' UNION SELECT station FROM '@P@/20261228-h11/artifacts/sites.csv'),sha256(station)|
