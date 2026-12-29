SET threads=4;
CREATE MACRO arm(x,i) AS list_select(x,list_filter(range(1,2049),lambda j: ((j-1)//4)%2=i));
CREATE MACRO trace(x,i) AS list_slice(x,1+i*len(x)//2,(i+1)*len(x)//2);
SELECT IF(count(*)=31818 AND countif(a.level=0
  AND arm(a.summaries,0)=arm(r.summaries,1) AND arm(a.summaries,1)=arm(r.summaries,1)
  AND trace(a.first,0)=trace(r.first,1) AND trace(a.first,1)=trace(r.first,1))=31818,
  'pass',error('local withdrawal')) AS no_local
FROM 'no_local/draws.parquet' a JOIN 'rain.parquet' r USING(key);
SELECT IF(count(*)=31818 AND countif(a.level<2
  AND arm(a.summaries,0)=arm(r.summaries,0) AND arm(a.summaries,1)=arm(r.summaries,0)
  AND trace(a.first,0)=trace(r.first,0) AND trace(a.first,1)=trace(r.first,0))=31818,
  'pass',error('pressure withdrawal')) AS no_pressure
FROM 'no_pressure/draws.parquet' a JOIN 'draws.parquet' r USING(key);
