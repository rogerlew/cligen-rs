// Small negative controls using only the B0 signature files.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const base = join(
  import.meta.dirname,
  "../../../docs/work-packages/20261230-cligen-build-b0/artifacts",
);
const reference = JSON.parse(readFileSync(join(base, "baseline.json"))).networks
  .snotel;
const hours = readFileSync(join(base, "snotel.csv"), "utf8");
const controls = {
  porter_days: 4018,
  controls: 4016,
  prior_conflicts: 997,
  unresolved: 0,
  exact_porter: true,
  dsb: 139,
  fullhart: 513,
  clipped: 1,
  first_local: "2000-10-01 01:00:00",
};
function run(
  t,
  { csv = hours, tables = reference.tables, porter = controls } = {},
) {
  const dir = mkdtempSync(join(tmpdir(), "snotel-audit-"));
  t.after(() => rmSync(dir, { recursive: true }));
  const put = (name, data) => writeFileSync(join(dir, name), data);
  put("fixture.json", JSON.stringify({ candidate: reference.artifact }));
  put("candidate.sha256", reference.artifact.sha256);
  put("snotel.csv", csv);
  put("controls.json", JSON.stringify([porter]));
  put("snotel.json", JSON.stringify(tables));
  const result = spawnSync(process.execPath, [
    join(import.meta.dirname, "compare.mjs"),
    base,
    dir,
    join(dir, "fixture.json"),
  ]);
  const report = () => JSON.parse(readFileSync(join(dir, "comparison.json")));
  return { status: result.status, report };
}
test("original signatures pass", (t) => assert.equal(run(t).status, 0));
test("one changed hour count identifies the station", (t) => {
  const result = run(t, { csv: hours.replace(",184081,", ",184080,") });
  assert.equal(result.status, 6);
  assert.deepEqual(result.report().differingStations, ["1000:OR:SNTL"]);
});
test("a supplemental check cannot excuse an extra relation", (t) => {
  assert.equal(
    run(t, { tables: [...reference.tables, { name: "extra" }] }).status,
    1,
  );
});
test("one unresolved Porter Canyon day fails even with matching signatures", (t) => {
  const result = run(t, { porter: { ...controls, unresolved: 1 } });
  assert.equal(result.status, 6);
  assert.equal(result.report().strict_b0, true);
  assert.equal(result.report().controls_match, false);
});
