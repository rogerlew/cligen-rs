// Split canonical DuckDB export. Only daily and site are station inputs.
import fs from "node:fs";
import { createInterface } from "node:readline";
import assert from "node:assert/strict";
import { join } from "node:path";
const dest = process.argv[2];
fs.mkdirSync(dest);
const read = (name) => fs.readFileSync(name, "utf8").trimEnd().split("\n");
const sites = read("sites.csv");
const hdr = sites.shift();
const inventory = new Map(
  read("inventory.csv")
    .slice(1)
    .map((row) => {
      const [panel, id, code, group, n] = row.split(",");
      return [code, { id, panel, group, n: Number(n) }];
    }),
);
assert.equal(inventory.size, 257);
for (const site of sites) {
  const code = site.split(",")[0];
  assert(/^SN\d{9}$/.test(code) && inventory.has(code));
  fs.mkdirSync(join(dest, code));
  fs.writeFileSync(join(dest, code, "site.csv"), hdr + "\n" + site + "\n");
}
const rows = createInterface({ input: fs.createReadStream("weather.csv") });
let header,
  prior,
  group = [];
function finish() {
  if (!prior) return;
  assert.equal(group.length, inventory.get(prior).n);
  fs.writeFileSync(
    join(dest, prior, "daily.csv"),
    [header, ...group, ""].join("\n"),
    { flag: "wx" },
  );
  group = [];
}
for await (const line of rows) {
  if (!header) {
    header = line.slice(8);
    assert.equal(
      header,
      "date,tmin_c,tmax_c,td_c,rh_pct,solar_mj,wind_ms,wind_deg,rain_mm",
    );
    continue;
  }
  const i = line.indexOf(","),
    code = line.slice(0, i);
  assert(inventory.has(code));
  if (code !== prior) {
    finish();
    prior = code;
  }
  group.push(line.slice(i + 1));
}
finish();
