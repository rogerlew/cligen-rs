// Drive bounded, read-only DuckDB queries. Only small summaries leave DuckDB.
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
const [db, out] = process.argv.slice(2);
function query(sql) {
  return execFileSync(
    "duckdb",
    ["-readonly", "-bail", "-noheader", "-csv", db],
    {
      input:
        "SET threads=4; SET memory_limit='6GB'; SET max_temp_directory_size='0B';\n" +
        sql,
      encoding: "utf8",
      maxBuffer: 16 << 20,
    },
  );
}
const ids = query("select station from stations order by 1;")
  .trim()
  .split("\n");
if (ids.some((id) => !/^[A-Z0-9:]+$/.test(id))) throw Error("station encoding");
const fields = [
  "temp_c",
  "rh_pct",
  "dew_c",
  "precip_mm",
  "wind_ms",
  "wind_deg",
  "solar_j_m2",
];
const masks = fields.map((f) => "count(obs_" + f + ") as obs_" + f);
for (const [i, v] of ["temp", "rh", "dew", "rain", "wind", "solar"].entries()) {
  for (const f of ["fill", "outside", "review"])
    masks.push(
      "countif((" + f + "_mask & " + (1 << i) + ")<>0) as " + f + "_" + v,
    );
}
const sums = masks.map((s) => "sum(" + s.split(" as ")[1] + ")");
const names = [
  "station",
  "first_utc",
  "last_utc",
  "hours",
  "years",
  "sha256",
  ...masks.map((s) => s.split(" as ")[1]),
];
let result = names.join(",") + "\n";
for (let i = 0; i < ids.length; i += 2) {
  const range = ids.slice(i, i + 2);
  const rows = query(`
    WITH years AS (
      SELECT station, year(local_date) y, min(utc_start) a, max(utc_start) b,
      count(*) n, count(distinct utc_start) u,
      sha256(string_agg(to_json(h),chr(10) ORDER BY utc_start)) sig,
      ${masks.join(",")}
      FROM hourly h WHERE station BETWEEN '${range[0]}' AND '${range.at(-1)}'
      GROUP BY 1,2
    ), checked AS (SELECT *, lag(b) over(partition by station order by y) prev FROM years)
    SELECT station, min(a), max(b),
      if(bool_and(u=n AND datediff('hour',a,b)+1=n AND
         (prev is null OR a=prev+interval 1 hour)),sum(n),error('hour axis')),
      count(*),sha256(string_agg(y::varchar||':'||sig,chr(10) ORDER BY y)),
      ${sums.join(",")}
    FROM checked GROUP BY 1 ORDER BY 1;
  `);
  if (
    rows
      .trim()
      .split("\n")
      .map((r) => r.split(",")[0])
      .join() !== range.join()
  )
    throw Error("station axis");
  result += rows;
  if (i % 100 === 0) console.error(out, i, ids.length);
}
writeFileSync(out, result);
