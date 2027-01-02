SET threads=1;
COPY (FROM mapped ORDER BY network,station,month,parameter) TO 'out/links.parquet' (COMPRESSION ZSTD);
COPY (FROM registry ORDER BY id) TO 'out/receipts.json' (FORMAT JSON,ARRAY);
COPY (SELECT network,status,count(*) AS cells,countif(len(receipt_ids)>1) AS multiple_receipts
 FROM mapped GROUP BY 1,2 ORDER BY 1,2) TO 'summary.txt' (FORMAT CSV,DELIMITER '|',HEADER);
