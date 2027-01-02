-- Run once per source year from the national directory to bound footer memory.
SELECT getvariable('yr') AS year,
       CASE WHEN precipitation_source_code='382' AND precipitation_measurement_code='Z'
            THEN '382_assumed_zero'
            WHEN precipitation_source_code='382' THEN '382_other'
            WHEN precipitation_source_code='345' THEN '345'
            WHEN precipitation_report_type IN ('FM15','FM16','SA','SAO') THEN 'airport'
            ELSE 'other' END AS report_group,
       count(DISTINCT filename) AS files_with_reports, count(*) AS reports,
       countif(precipitation=0) AS zero, countif(precipitation>0) AS positive,
       countif(precipitation<0) AS negative, round(max(precipitation),3) AS peak_mm
FROM read_parquet('../parquet/' || getvariable('yr') || '/*.parquet', filename=true)
WHERE precipitation IS NOT NULL
GROUP BY 2 ORDER BY 2;
