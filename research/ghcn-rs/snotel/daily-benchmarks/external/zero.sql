.bail on
SET threads=1;
-- Post-run check of a published aggregate using development truth only.
-- Never used in registration, model selection, scoring or acceptance.
COPY (SELECT panel, count(DISTINCT id) AS sites, count(*) AS days,
 count(*) FILTER(x=0) AS zero_days, -avg(x) AS bias,avg(abs(x)) AS mae,
 sqrt(avg(x*x)) AS rmse FROM 'truth.csv'
 WHERE panel IN ('solar','wind') GROUP BY panel ORDER BY panel)
 TO 'zero.json' (FORMAT json, ARRAY true);
