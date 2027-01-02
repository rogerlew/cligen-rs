// Strict B0 reporting. A matching scientific signature is separate from lineage.
import { readFileSync, writeFileSync } from "node:fs";
import { isDeepStrictEqual as same } from "node:util";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const [b0, out] = process.argv.slice(2);
const read = (dir, file) => readFileSync(dir + "/" + file, "utf8");
const hash = (text) => createHash("sha256").update(text).digest("hex");
const original = JSON.parse(read(b0, "baseline.json")).networks.ghcn.tables;
const tables = JSON.parse(read(out, "ghcn.json"));
const base = read(b0, "ghcn.csv");
const fresh = read(out, "ghcn.csv");
const expected = original.find((t) => t.name === "hourly").partitions;
assert.equal(hash(base), expected.sha256);
const actual = {file:"ghcn.csv", sha256:hash(fresh), count:fresh.trimEnd().split("\n").length-1};
tables.find((t) => t.name === "hourly").partitions = actual;
assert.deepEqual(tables.map((t) => t.name), original.map((t) => t.name));
// The adjunct can explain physical digest changes only. B0 still governs
// every metadata column, key, row count, null count and partition boundary.
function descriptor(t) {
  return { ...t, parts: t.parts.map(({first,last,n})=>({first,last,n})) };
}
for (const name of ["identity","sources"]) {
  const index=original.findIndex(t=>t.name===name);
  assert.deepEqual(descriptor(tables[index]),descriptor(original[index]));
}
const comparison = tables.map((t,i)=>({table:t.name, rows:t.n, exact:same(t,original[i])}));
const differences = comparison.filter((t)=>!t.exact).map(t=>t.table);
const expectedHours = base.trimEnd().split("\n");
const observedHours = fresh.trimEnd().split("\n");
const differingStations = expectedHours.filter((line,i)=>line!==observedHours[i]).map(line=>line.split(",")[0]);
const categories = {};
const rows = read(out,"provenance.csv").trimEnd().split("\n").slice(1);
for (const row of rows) {
  const [source, station, oldStation, current, previous] = row.split(",");
  const category = source.startsWith("vectors/") ? "wind vectors" : source;
  categories[category] = (categories[category] || 0) + 1;
  assert.equal(station,oldStation);
  assert.match(current,/^[a-f0-9]{64}$/);
  assert.match(previous,/^[a-f0-9]{64}$/);
}
const result = {
  candidate_sha256:read(out,"candidate.sha256").trim(),
  strict_b0:differences.length===0, differences,
  station_signatures:actual, differingStations,
  provenance_changes:rows.length, categories,
  provenance_report_sha256:hash(read(out,"provenance.csv")),
  identities:read(out,"identities.csv").trimEnd().split("\n").slice(1),
  comparison
};
writeFileSync(out+"/comparison.json",JSON.stringify(result,null,2)+"\n");
if (differences.length) {
  console.error("Strict B0 differences",differences);
  process.exitCode=6;
}
