// Minimal consumer of the validated v1 profile. Output uses local standard time.
const fs = require("node:fs");
const readline = require("node:readline");
const {decode} = require("../../20261231-quantized-parquet-qp1/interop.cjs");
const lines = readline.createInterface({input:fs.createReadStream("days.jsonl")});
lines.on("line", line => {
  const row = JSON.parse(line);
  const {x,tag} = decode(row);
  for (let h=0; h<24; ++h) {
    if (!(row.valid_hours & (1<<h))) continue;
    const [temp_c,rh_pct,dew_c,precip_mm,wind_ms,solar_j_m2,wind_deg] = x.map(col=>col[h]);
    console.log(JSON.stringify({station:row.station, date:row.date, local_hour:h,
      temp_c,rh_pct,dew_c,precip_mm,wind_ms,solar_j_m2,wind_deg,exact_mask:tag}));
  }
});
