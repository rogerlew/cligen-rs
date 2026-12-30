// Supplement to strict B0 verification. No numerical tolerance or replacement
// values. Require exact reaggregation from the historical hourly records.
import { execFileSync } from "node:child_process";
import { createReadStream, readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { isDeepStrictEqual as same } from "node:util";
const [report, db, ref, reduced] = process.argv.slice(2);
const read = (name) => JSON.parse(readFileSync(report + "/" + name));
const comparison = read("comparison.json");
const tables = read("snotel.json");
const baseline = JSON.parse(
  readFileSync(
    "docs/work-packages/20261230-cligen-build-b0/artifacts/baseline.json",
  ),
).networks.snotel;
async function sha(path) {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path, { highWaterMark: 4 << 20 }))
    hash.update(chunk);
  return hash.digest("hex");
}
const provenance = JSON.parse(readFileSync(reduced + ".json"));
const recipe = execFileSync("shasum", [
  "-a256",
  "research/cligen-build/snotel/reference.sh",
  "research/ghcn-rs/station-national/publish.sql",
  "research/ghcn-rs/snotel/climate/finish.sql",
]);
assert.equal(
  provenance.recipe_sha256,
  createHash("sha256").update(recipe).digest("hex"),
);
assert.equal(provenance.source_sha256, baseline.artifact.sha256);
assert.equal(await sha(reduced), provenance.output_sha256);
assert.equal(await sha(report + "/snotel.json"), comparison.tables_sha256);
assert.equal(
  await sha(report + "/snotel.csv"),
  comparison.station_signatures.sha256,
);
assert.deepEqual(
  tables.map((t) => t.name),
  baseline.tables.map((t) => t.name),
);
assert.deepEqual(
  comparison.comparison.map((t) => t.table),
  baseline.tables.map((t) => t.name),
);
assert.equal(await sha(db), comparison.candidate_sha256);
assert.equal(await sha(ref), baseline.artifact.sha256);
tables.find((t) => t.name === "hourly").partitions =
  comparison.station_signatures;
for (const [i, t] of tables.entries())
  assert.equal(comparison.comparison[i].exact, same(t, baseline.tables[i]));
const summaries = [
  "daily",
  "daily_controls",
  "monthly",
  "monthly_change",
  "observed_monthly",
  "wind_sectors",
];
const mismatches = comparison.comparison
  .filter((r) => !r.exact)
  .map((r) => r.table);
assert(comparison.controls_match && comparison.differingStations.length === 0);
assert.equal(comparison.comparison.length, 27);
assert(mismatches.every((name) => summaries.includes(name)));
assert.equal(comparison.reference_sha256, baseline.artifact.sha256);
const quote = (path) => "'" + path.replaceAll("'", "''") + "'";
function query(sql) {
  const input =
    "SET threads=4; SET memory_limit='5GB'; SET max_temp_directory_size='0B';" +
    "ATTACH " +
    quote(ref) +
    " AS frozen (READ_ONLY);" +
    "ATTACH " +
    quote(reduced) +
    " AS recomputed (READ_ONLY);" +
    sql;
  return JSON.parse(
    execFileSync("duckdb", ["-readonly", "-bail", "-json", db], {
      input,
      encoding: "utf8",
      maxBuffer: 8 << 20,
    }),
  );
}
const result = [];
for (const name of summaries) {
  const expected = baseline.tables.find((t) => t.name === name);
  const table = tables.find((t) => t.name === name);
  const describe = (t) => ({
    ...t,
    parts: t.parts.map(({ first, last, n }) => ({ first, last, n })),
  });
  assert(
    same(describe(table), describe(expected)),
    "metadata changed for " + name,
  );
  const keys = table.key.join(",");
  assert(keys);
  const tie = table.key.map((k) => "a." + k).join(",");
  const sample = table.key.map((k) => k + ": a." + k).join(",");
  const stats = table.columns
    .filter(([, type]) => type === "DOUBLE")
    .map(
      ([k]) =>
        "countif(a." +
        k +
        " IS DISTINCT FROM b." +
        k +
        ")::BIGINT AS " +
        k +
        "_n," +
        "max(abs(a." +
        k +
        "-b." +
        k +
        ")) AS " +
        k +
        "_max," +
        "arg_max({" +
        sample +
        ",previous:b." +
        k +
        ",rebuilt:a." +
        k +
        "},abs(a." +
        k +
        "-b." +
        k +
        ") ORDER BY " +
        tie +
        ") " +
        "FILTER (a." +
        k +
        " IS DISTINCT FROM b." +
        k +
        ") AS " +
        k +
        "_example",
    );
  const fixed = table.columns.map(([k, type]) =>
    type === "DOUBLE"
      ? "(a." +
        k +
        " IS NULL)<>(b." +
        k +
        " IS NULL) OR (a." +
        k +
        " IS NOT NULL AND NOT isfinite(a." +
        k +
        ")) OR (b." +
        k +
        " IS NOT NULL AND NOT isfinite(b." +
        k +
        "))"
      : "a." + k + " IS DISTINCT FROM b." + k,
  );
  // Every key and every typed value must match the single-thread replay.
  // Compare the historical publication separately, including null locations.
  const [row] = query(
    "SELECT count(*) AS n, countif(a IS DISTINCT FROM c)::BIGINT AS serial_mismatches," +
      "countif(a IS DISTINCT FROM b)::BIGINT AS historical_mismatches," +
      "countif(" +
      fixed.join(" OR ") +
      ")::BIGINT AS structural_mismatches," +
      stats.join(",") +
      " FROM " +
      name +
      " a FULL JOIN frozen." +
      name +
      " b USING(" +
      keys +
      ") FULL JOIN recomputed." +
      name +
      " c USING(" +
      keys +
      ");",
  );
  const fields = {};
  for (const [k, type] of table.columns)
    if (type === "DOUBLE" && row[k + "_n"]) {
      fields[k] = {
        values: row[k + "_n"],
        maximum_absolute_difference: row[k + "_max"],
        example: row[k + "_example"],
      };
    }
  result.push({
    table: name,
    rows: row.n,
    serial_mismatches: row.serial_mismatches,
    historical_mismatches: row.historical_mismatches,
    structural_mismatches: row.structural_mismatches,
    fields,
  });
  console.log(name, row.n, row.serial_mismatches, row.structural_mismatches);
}
const exact = result.every(
  (r) =>
    r.serial_mismatches === 0 &&
    r.structural_mismatches === 0 &&
    r.rows === baseline.tables.find((t) => t.name === r.table).n,
);
const out = {
  provenance,
  candidate_sha256: comparison.candidate_sha256,
  reference_sha256: comparison.reference_sha256,
  comparison_sha256: createHash("sha256")
    .update(readFileSync(report + "/comparison.json"))
    .digest("hex"),
  strict_b0: comparison.strict_b0,
  exact_reaggregation: exact,
  summaries: result,
};
writeFileSync(report + "/reductions.json", JSON.stringify(out, null, 2) + "\n");
if (!exact) process.exitCode = 6;
