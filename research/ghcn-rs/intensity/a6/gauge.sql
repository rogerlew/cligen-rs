.bail on
SET threads=6;
SET memory_limit='4GB';
COPY (SELECT count(*) positive_states,countif(abs(obs_gauge_mm/2.54-round(obs_gauge_mm/2.54))<0.0001) on_grid
 FROM hourly WHERE gauge_grade>=2 AND obs_gauge_mm>0) TO 'precision.csv' (HEADER);
CREATE TEMP TABLE potential(sid INT,dt DATE,p DOUBLE,complete BOOLEAN,monotone BOOLEAN,agree BOOLEAN);
