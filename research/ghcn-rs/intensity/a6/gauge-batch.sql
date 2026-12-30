INSERT INTO potential
 WITH h AS (SELECT sid,t,local_date,precip_mm,temp_c,if(gauge_grade>=2 AND
 abs(obs_gauge_mm/2.54-round(obs_gauge_mm/2.54))<0.0001,round(obs_gauge_mm/2.54),NULL) tick
 FROM hourly WHERE sid BETWEEN getvariable('lo') AND getvariable('lo')+63),
 steps AS (SELECT *,if(lead(t) OVER w=t+1,lead(tick) OVER w-tick,NULL) delta
 FROM h WINDOW w AS (PARTITION BY sid ORDER BY t)),
 daily AS (SELECT sid,local_date,sum(precip_mm) p,count(delta)=24 AS all_ticks,count(delta)=24 AND min(delta)>=0 AS ok,
 abs(2.54*sum(delta)-sum(precip_mm))<0.001 AS same_total FROM steps GROUP BY sid,local_date
 HAVING count(*)=24 AND min(temp_c) FILTER(precip_mm>0)>3)
 SELECT sid,local_date,p,all_ticks,ok AND strftime(local_date,'%m-%d')<>'09-30',
 ok AND same_total AND strftime(local_date,'%m-%d')<>'09-30' FROM daily;
