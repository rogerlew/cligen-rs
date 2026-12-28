INSERT INTO errors
WITH values_checked AS (
 SELECT task,station,basin_fold,gap,speed,bearing,p90,check_speed(@A@_s) s,
 check_angle(@A@_d,@A@_r,@A@_s) d
 FROM test WHERE '@A@'<>'TIME' OR task='G'
), residuals AS (
 SELECT *,least(abs(d-bearing),360-abs(d-bearing)) angle_error FROM values_checked
)
SELECT task,station,basin_fold,'@A@',if(grouping(gap)=1,-1,gap),count(*),
 avg(abs(s-speed)),avg(s-speed),
 avg(if(d IS NULL,speed*speed,greatest(0,s*s+speed*speed-2*s*speed*cos(radians(angle_error))))),
 avg(angle_error) FILTER (speed>=2),count(d) FILTER(speed>=2)/nullif(countif(speed>=2),0),
 avg(s-speed) FILTER(speed>=p90),avg((s<0.5)::INT),avg((speed=0)::INT)
FROM residuals GROUP BY GROUPING SETS ((task,station,basin_fold),(task,station,basin_fold,gap));
