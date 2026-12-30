CREATE VIEW calendar AS SELECT station,first_local,last_local,whole_years_in_span,span_hours FROM stations;
CREATE VIEW daily_controls AS SELECT d.*,c.tmin_c AS reported_tmin_c,c.tmax_c AS reported_tmax_c,c.tmin_grade,c.tmax_grade,c.precip_grade,c.pulse_rejected,c.precip_mm AS reported_precip_mm
 FROM daily d LEFT JOIN controls c USING(station,local_date);
CHECKPOINT;
