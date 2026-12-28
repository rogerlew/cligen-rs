INSERT INTO blocks
WITH candidates AS (
 SELECT station,base,first_hr,last_hr,stop,
 (base+8+idx*(@W@+16)+(md5_number_lower('@SALT@phase/'||station||'/'||base||'/@W@')%(@W@+16))::INT)::INT AS begin_hr
 FROM sites CROSS JOIN years CROSS JOIN range(0,8784//(@W@+16)+1) r(idx)
)
SELECT c.station,@W@,c.begin_hr,true FROM candidates c ANTI JOIN blocks b
 ON c.station=b.station AND c.begin_hr<b.begin_hr+b.width+8 AND c.begin_hr+@W@+8>b.begin_hr
WHERE c.begin_hr>first_hr AND c.begin_hr+@W@<=last_hr AND c.begin_hr+@W@+8<=stop
QUALIFY row_number() OVER (PARTITION BY c.station,base ORDER BY
 md5_number_lower('@SALT@wind45/'||c.station||'/'||c.begin_hr||'/@W@'),c.begin_hr)<=@N@;
