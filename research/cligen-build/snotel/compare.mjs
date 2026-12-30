// Keep B0 schema, ordering, multiplicity and all station masks strict.
import { readFileSync, writeFileSync } from "node:fs";
import { isDeepStrictEqual as same } from "node:util";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const [base, dir, receipt] = process.argv.slice(2);
const json = (name) => JSON.parse(readFileSync(name, "utf8"));
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
const expected = json(base + "/baseline.json").networks.snotel;
const build = json(receipt);
const tables = json(dir + "/snotel.json");
const candidate = readFileSync(dir + "/candidate.sha256", "utf8").trim();
assert.equal(candidate, build.candidate.sha256);
assert.deepEqual(
  tables.map((t) => t.name),
  expected.tables.map((t) => t.name),
);
const original = readFileSync(base + "/snotel.csv", "utf8");
const current = readFileSync(dir + "/snotel.csv", "utf8");
const previous = expected.tables.find((t) => t.name === "hourly").partitions;
assert.equal(hash(original), previous.sha256);
const lines = current.trimEnd().split("\n");
const stations = {
  file: "snotel.csv",
  sha256: hash(current),
  count: lines.length - 1,
};
tables.find((t) => t.name === "hourly").partitions = stations;
const differingStations = original
  .trimEnd()
  .split("\n")
  .filter((line, i) => line !== lines[i])
  .map((line) => line.split(",")[0]);
const comparison = expected.tables.map((t, i) => ({
  table: t.name,
  rows: tables[i]?.n,
  exact: same(t, tables[i]),
}));
const controls = json(dir + "/controls.json");
const controlsMatch = same(controls, [
  {
    porter_days: 4018,
    controls: 4016,
    prior_conflicts: 997,
    unresolved: 0,
    exact_porter: true,
    dsb: 139,
    fullhart: 513,
    clipped: 1,
    first_local: "2000-10-01 01:00:00",
  },
]);
const strict =
  same(expected.tables, tables) &&
  tables.length === 27 &&
  current === original &&
  stations.count === 652;
const result = {
  strict_b0: strict,
  controls_match: controlsMatch,
  candidate_sha256: candidate,
  reference_sha256: expected.artifact.sha256,
  snapshot_id: build.snapshot_id,
  tables_sha256: hash(readFileSync(dir + "/snotel.json")),
  station_signatures: stations,
  differingStations,
  controls,
  comparison,
};
writeFileSync(dir + "/comparison.json", JSON.stringify(result, null, 2) + "\n");
if (!strict || !controlsMatch) {
  console.error(
    "B4 mismatch",
    comparison.filter((r) => !r.exact),
    controls,
  );
  process.exitCode = 6;
}
