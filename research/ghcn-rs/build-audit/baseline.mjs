// Package exact references separately from construction inputs.
import fs from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const [raw, out] = process.argv.slice(2);
const read = (f) => fs.readFileSync(f, "utf8");
const hash = (s) => createHash("sha256").update(s).digest("hex");
const inventory = JSON.parse(read(out + "/dependencies.json"));
const baseline = {
  version: 1,
  snapshot_id: inventory.snapshot_id,
  policy_revision: inventory.revision,
  engine: "DuckDB v2.0.1 8d78114e90",
  columns: ["name", "data_type", "is_nullable"],
  comparison:
    "exact typed DuckDB to_json(row), no tolerances or excluded columns",
  unordered:
    "SHA256 of sorted SHA256 row hex strings separated by LF, preserving duplicates, UTF-8, no final LF",
  hourly:
    "SHA256 of LF-joined localYear:yearDigest in year order per station. yearDigest is SHA256 of LF-joined row JSON in UTC start order. No final LF.",
  networks: {},
};
for (const [network, schema, stations, hours] of [
  ["ghcn", "station-climate-v4", 1077, 213529709],
  ["snotel", "snotel-climate-v3", 652, 111898266],
]) {
  const tables = JSON.parse(read(raw + "/" + network + ".json"));
  const hourly = tables.find((t) => t.name === "hourly");
  const signed = read(raw + "/" + network + ".csv");
  const data = signed
    .trimEnd()
    .split("\n")
    .slice(1)
    .map((r) => r.split(","));
  assert.equal(data.length, stations);
  assert.equal(new Set(data.map((row) => row[0])).size, stations);
  assert.equal(
    data.reduce((a, r) => a + Number(r[3]), 0),
    hours,
  );
  assert.equal(hourly.n, hours);
  for (const t of tables) {
    assert.equal(t.columns.length, t.nulls.length);
    if (t !== hourly)
      assert.equal(
        t.n,
        t.parts.reduce((a, r) => a + r.n, 0),
      );
  }
  for (const name of hourly.key)
    assert.equal(
      hourly.nulls[hourly.columns.findIndex((c) => c[0] === name)],
      0,
    );
  const ref = inventory.dependencies.find(
    (d) => d.id === network + ".reference",
  );
  const file = read(raw + "/index.tsv")
    .split("\n")
    .find((line) => line.startsWith(ref.id + "\t"));
  const [, , size, sha256] = file.split("\t");
  assert.equal(+size, ref.bytes);
  hourly.partitions = {
    file: network + ".csv",
    sha256: hash(signed),
    count: stations,
  };
  baseline.networks[network] = {
    schema,
    artifact: { bytes: +size, sha256 },
    tables,
  };
  fs.writeFileSync(out + "/" + network + ".csv", signed);
}
fs.writeFileSync(
  out + "/baseline.json",
  JSON.stringify(baseline, null, 1) + "\n",
);
