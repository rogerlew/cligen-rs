// DuckDB 2.0.1 exact table signatures. Sort complete row hashes to retain
// duplicate rows even where the archive declares no primary key.
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
const [db, out] = process.argv.slice(2);
function query(sql) {
  return JSON.parse(
    execFileSync("duckdb", ["-readonly", "-bail", "-json", db], {
      encoding: "utf8",
      input:
        "SET threads=4; SET memory_limit='4GB'; SET max_temp_directory_size='0B';\n" +
        sql,
    }),
  );
}
const keys = {
  hourly: "station,utc_start",
  daily: "station,local_date",
  controls: "station,local_date",
  daily_controls: "station,local_date",
  stations: "station",
  annual: "station,y",
  support: "station,y,m",
  monthly: "station,month",
  observed_monthly: "station,month",
  monthly_change: "station,month",
  i7_monthly: "station,month",
  i7_factors: "station",
  wind_sectors: "station,month,sector_id",
  element_support: "station,element",
  rain_windows: "station,utc_start",
  rain_support: "station,y,m",
  rain_blocks: "station,utc_start,duration",
  rain_fits: "station",
  reviewed: "station,utc_start",
  identity: "schema_id",
  porter_daily: "station,local_date",
  calendar: "station",
};
const tables = query(`SELECT c.table_name AS name,t.table_type AS kind,
  list([column_name,data_type,is_nullable] order by ordinal_position) as columns
  FROM information_schema.columns c join information_schema.tables t using(table_catalog,table_schema,table_name)
  WHERE c.table_schema='main' group by 1,2 order by 1;`);
for (const t of tables) {
  const name = t.name;
  if (
    ![name, ...t.columns.map((c) => c[0])].every((x) => /^[a-z0-9_]+$/.test(x))
  )
    throw Error("identifier");
  const key = keys[name];
  t.key = key?.split(",") ?? [];
  const hourly = name === "hourly";
  const sig = hourly
    ? ""
    : ",sha256(coalesce(string_agg(h,chr(10) order by h),'')) as sha256";
  const unique =
    !key || hourly ? "" : `,count(distinct (${key})) as distinct_keys`;
  const nulls = t.columns.map(([c]) => 'count(*)-count("' + c + '")');
  const parts = [];
  if (["daily", "controls", "daily_controls"].includes(name)) {
    const stations = query(
      'select distinct station from "' + name + '" order by station;',
    );
    for (let i = 0; i < stations.length; i += 64) {
      const first = stations[i].station,
        last = stations.slice(i, i + 64).at(-1).station;
      if (![first, last].every((id) => /^[A-Z0-9:]+$/.test(id)))
        throw Error(name);
      parts.push({
        first,
        last,
        where: " WHERE station BETWEEN '" + first + "' AND '" + last + "'",
      });
    }
  } else parts.push({ where: "" });
  const results = parts.map(({ first, last, where }) => ({
    first,
    last,
    ...query(`select count(*) as n, [${nulls.join(",")}] as nulls ${unique} ${sig}
   from (select r.* ${hourly ? "" : ",sha256(to_json(r)) as h"} from "${name}" r${where});`)[0],
  }));
  for (const rows of results) {
    if (
      rows.distinct_keys !== undefined &&
      (rows.n !== rows.distinct_keys ||
        t.key.some(
          (k) => rows.nulls[t.columns.findIndex((c) => c[0] === k)] !== 0,
        ))
    )
      throw Error(name + " key");
  }
  t.n = results.reduce((s, r) => s + r.n, 0);
  t.nulls = t.columns.map((_, i) =>
    results.reduce((s, r) => s + r.nulls[i], 0),
  );
  if (!hourly)
    t.parts = results.map(({ first, last, n, sha256 }) => ({
      first,
      last,
      n,
      sha256,
    }));
  console.error(name, t.n);
}
writeFileSync(out, JSON.stringify(tables, null, 1) + "\n");
