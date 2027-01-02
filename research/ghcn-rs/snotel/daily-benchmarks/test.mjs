// Synthetic data only. No benchmark executable or private outputs.
import assert from "node:assert/strict";
import { createHmac, randomBytes } from "node:crypto";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { release } from "./gate.mjs";
const sql = readFileSync(new URL("score.sql", import.meta.url), "utf8");
function score(change = "", only = null) {
  const cwd = mkdtempSync(join(tmpdir(), "d1-"));
  try {
    const input =
      `
CREATE TABLE expected AS SELECT panel,id,date '2020-02-28'+i::INT local_day,
 if(i=1,NULL,1.0) x,if(i=1 OR panel='solar',NULL,if(panel='wind',359.0,2.0)) y
 FROM (VALUES ('wind'),('temperature'),('solar')) t(panel),(VALUES ('A'),('B')) sites(id),range(3) r(i);
CREATE TABLE cases AS SELECT panel,id,local_day,panel<>'solar' second_field FROM expected WHERE x IS NULL;
CREATE TABLE answers AS SELECT panel,id,local_day,2.0 x,if(second_field,if(panel='wind',359.0,4.0),NULL) y FROM cases;
CREATE TABLE candidate AS SELECT panel,id,local_day,coalesce(x,3.0)::DOUBLE p,
 if(panel='solar',NULL,coalesce(y,if(panel='wind',1.0,4.0)))::DOUBLE q FROM expected ORDER BY 1,2,3;
` +
      (only
        ? ["expected", "candidate", "cases", "answers"]
            .map((name) => `DELETE FROM ${name} WHERE panel<>'${only}';`)
            .join("\n") + "\n"
        : "") +
      change +
      sql;
    const result = spawnSync("duckdb", ["-no-agent", "-list", ":memory:"], {
      cwd,
      input,
      encoding: "utf8",
    });
    const dest = join(cwd, "aggregate.json");
    if (change) {
      assert.notEqual(result.status, 0);
      assert(!existsSync(dest));
      return;
    }
    assert.equal(result.status, 0, result.stderr);
    return JSON.parse(readFileSync(dest));
  } finally {
    rmSync(cwd, { recursive: true });
  }
}
const metrics = score();
assert.deepEqual(
  metrics.map((r) => [r.field, r.mae]),
  [
    ["solar_mj", 1],
    ["tmax_c", 0],
    ["tmin_c", 1],
    ["wind_deg", 2],
    ["wind_ms", 1],
  ],
);
for (const mutation of [
  "DELETE FROM candidate WHERE local_day='2020-02-29'",
  "ALTER TABLE candidate ADD COLUMN extra INTEGER",
  "INSERT INTO candidate FROM candidate LIMIT 1",
  "UPDATE candidate SET local_day=local_day+1",
  "UPDATE candidate SET id='B'",
  "UPDATE candidate SET q=NULL WHERE panel='wind' AND local_day='2020-02-29'",
  "UPDATE candidate SET p=NULL WHERE local_day='2020-02-29'",
  "UPDATE candidate SET p='NaN'",
  ...["solar", "temperature", "wind"].flatMap((panel) =>
    (panel === "solar" ? ["p"] : ["p", "q"]).map(
      (field) =>
        `UPDATE candidate SET ${field}=NULL WHERE panel='${panel}' AND id='A' AND local_day<>'2020-02-29'`,
    ),
  ),
  "UPDATE candidate SET p=1.2 WHERE panel='solar'",
  "UPDATE candidate SET q=5 WHERE panel='wind' AND local_day='2020-02-28'",
  "UPDATE expected SET x=3 WHERE x IS NULL",
  "UPDATE candidate SET q=0 WHERE panel='temperature'",
])
  score(mutation + ";\n");
const key = randomBytes(32);
const digest = "a".repeat(64);
const base = { version: 1, method: "MICE", request_sha256: digest };
for (const panel of ["temperature", "wind", "solar"]) {
  const rows = metrics.filter((m) => m.panel === panel);
  assert.deepEqual(score("", panel), rows);
  const request = {
    panel,
    digest,
    method: "MICE",
    sites: 2,
    elapsed_ms: 30,
    counts: Object.fromEntries(rows.map((r) => [r.field, [2, 2]])),
  };
  const ok = { ...base, status: "ok", elapsed_ms: 30, metrics: rows };
  function check(value, wrong = false) {
    const bytes = Buffer.from(
      typeof value === "string" ? value : JSON.stringify(value),
    );
    return release(
      request,
      key,
      bytes,
      createHmac("sha256", wrong ? randomBytes(32) : key)
        .update(bytes)
        .digest(),
    );
  }
  assert.deepEqual(check(ok), ok);
  assert.throws(() => check(ok, true));
  const fail = { ...base, status: "run_failed" };
  assert.deepEqual(check(fail), fail);
  assert.throws(() => check(fail, true));
  for (const bad of [
    JSON.stringify(ok) + "{}",
    JSON.stringify(ok).replace("{", '{"version":1,'),
    { ...ok, method: "PHIGI" },
    { ...ok, request_sha256: "b".repeat(64) },
    { ...ok, elapsed_ms: 0 },
    { ...ok, debug: true },
    { ...fail, metrics: [] },
    { ...ok, metrics: [] },
    ...[
      { sites: 1 },
      { days: 1 },
      { bias: 10 },
      { mae: -1 },
      { rmse: 999 },
      { mae: "1" },
      { bias: null },
      { field: "rh" },
      { notes: "bad" },
    ].map((patch) => ({
      ...ok,
      metrics: [{ ...rows[0], ...patch }, ...rows.slice(1)],
    })),
  ])
    assert.throws(() => check(bad));
}
console.log(
  "Synthetic leap-day scoring, failure cases and three closed receipt shapes passed.",
);
