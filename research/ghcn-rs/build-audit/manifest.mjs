// Summarize Rust file receipts and cross-check acquisition metadata.
import fs from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
const [raw, out] = process.argv.slice(2);
const read = (f) => fs.readFileSync(f, "utf8");
const hash = (s) => createHash("sha256").update(s).digest("hex");
const lines = (f) => read(f).trimEnd().split("\n");
const files = new Map(),
  groups = new Map();
for (const line of lines(raw + "/index.tsv").slice(1)) {
  const [id, path, size, digest] = line.split("\t");
  assert.match(digest, /^[a-f0-9]{64}$/);
  assert(!files.has(path), path);
  const entry = { path, bytes: Number(size), digest };
  files.set(path, entry);
  if (!groups.has(id)) groups.set(id, []);
  groups.get(id).push(entry);
}
const pk = "docs/work-packages/",
  daily = pk + "20261226-ghcn/raw/",
  hourly = daily + "hourly/";
const byId = (id) => groups.get(id);
const get = (path) => {
  assert(files.has(path), path);
  return files.get(path);
};
const policy = lines(
  process.argv[1].replace("manifest.mjs", "policy.tsv"),
).slice(1);
const data = policy.map((row) => {
  const [id, role, producer, consumers, retention] = row.split("\t");
  const records = byId(id);
  assert(records?.length && retention, id);
  const root = hash(
    records.map((r) => [r.path, r.bytes, r.digest].join("\t") + "\n").join(""),
  );
  return {
    id,
    role,
    producer,
    consumers,
    retention,
    files: records.length,
    bytes: records.reduce((a, r) => a + r.bytes, 0),
    sha256: root,
  };
});
assert.deepEqual(data.map((e) => e.id).sort(), [...groups.keys()].sort());
const checks = {};
const receiptRows = lines(hourly + "receipts.csv").slice(1);
const stationYears = new Set();
for (const row of receiptRows) {
  const [y, s, size, digest] = row.split(",");
  const path = hourly + "parquet/" + y + "/GHCNh_" + s + "_" + y + ".parquet";
  const r = get(path);
  assert.equal(r.bytes, Number(size));
  assert.equal(r.digest, digest, path);
  stationYears.add(s + y);
}
assert.equal(stationYears.size, byId("ghcn.hourly").length);
assert.equal(stationYears.size, 166575);
for (const row of lines(hourly + "manifest.csv").slice(1)) {
  const [y, s, size, , key] = row.split(",");
  assert(stationYears.delete(s + y));
  assert.equal(
    get(hourly + "parquet/" + y + "/" + key.split("/").at(-1)).bytes,
    Number(size),
  );
}
assert.equal(stationYears.size, 0);
checks.station_years = receiptRows.length;
const terrain = daily + "ned1/2024/";
const tiles = lines(terrain + "SHA256SUMS");
for (const line of tiles) {
  const [digest, p] = line.split("  ");
  assert.equal(get(terrain + p).digest, digest, p);
}
checks.terrain_tiles = tiles.length;
const pairs = {};
for (const id of [
  "ghcn.era",
  "ghcn.prism",
  "ghcn.obstime",
  "ghcn.factors",
  "snotel.thermal",
  "snotel.forcing",
  "snotel.precip",
  "snotel.primary",
  "snotel.supplement",
]) {
  let count = 0;
  for (const r of byId(id)) {
    if (!r.path.endsWith(".parquet")) continue;
    const side = r.path.replace(/\.parquet$/, ".json");
    get(side);
    const meta = JSON.parse(read(side));
    assert.equal(r.digest, meta.parquet_sha256 ?? meta.sha256, r.path);
    count++;
  }
  pairs[id] = count;
}
checks.pairs = pairs;
const locked = pk + "20261229-hourly-peaks-i6/raw/locked/stage/";
const panel = pk + "20261229-hourly-peaks-i2/artifacts/";
assert.equal(
  get(locked + "events.csv").digest,
  get(panel + "events.csv").digest,
);
const donors = new Map();
for (const row of lines(panel + "paired.sha256")) {
  const m = row.match(
    /^([0-9a-f]{64})  (hourly|reference)\/dev\/(US\d+)\.parquet$/,
  );
  if (!m) continue;
  const [, digest, kind, id] = m;
  assert.equal(get(locked + kind + "/" + id + ".parquet").digest, digest);
  if (!donors.has(id)) donors.set(id, {});
  assert(!donors.get(id)[kind]);
  donors.get(id)[kind] = digest;
}
assert.equal(donors.size, 118);
assert.equal(byId("common.i7").length, 237);
const panelRows = [...donors].sort().map(([id, d]) => {
  assert(d.hourly && d.reference);
  return [id, d.hourly, d.reference].join(",");
});
fs.writeFileSync(
  out + "/i7.csv",
  "donor,hourly_sha256,reference_sha256\n" + panelRows.join("\n") + "\n",
);
checks.i7_pairs = donors.size;
const snapshot = data
  .filter((d) => ["input", "decision"].includes(d.role))
  .map((d) => [d.id, d.sha256])
  .sort();
const snapshot_id = hash(JSON.stringify(snapshot));
const revision = execFileSync("git", ["rev-parse", "2c520e0e^{commit}"], {
  encoding: "utf8",
}).trim();
const report = {
  version: 1,
  snapshot_id,
  revision,
  checks,
  dependencies: data,
};
fs.writeFileSync(
  out + "/dependencies.json",
  JSON.stringify(report, null, 2) + "\n",
);
console.log(checks);
