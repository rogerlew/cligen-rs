// Private scorer. Executable output is never interpreted as SQL or filenames.
import fs from "node:fs";
import { createHmac, createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { join } from "node:path";
const [base, dir, manifest, request, elapsed] = process.argv.slice(2);
const read = (f) => fs.readFileSync(f, "utf8");
const raw = read(request),
  req = JSON.parse(raw);
const hash = (data) => createHash("sha256").update(data).digest("hex");
const token = fs.readFileSync(0);
const common = { version: 1, request_sha256: hash(raw), method: req.method };
let receipt = { ...common, status: "output_invalid" };
try {
  const ids = JSON.parse(read(manifest));
  assert.equal(ids.length, req.sites);
  const fd = fs.openSync("candidate.csv", "wx");
  fs.writeSync(fd, "panel,id,local_day,p,q\n");
  for (const [code, id] of ids) {
    const file = join(code, "predictions.csv");
    const st = fs.lstatSync(file);
    assert(st.isFile() && st.nlink === 1 && st.size > 0 && st.size < 2e6);
    const lines = read(file).trimEnd().split(/\r?\n/);
    const expected = read(join(base, "data", code, "daily.csv"))
      .trimEnd()
      .split("\n");
    assert.equal(lines[0], "date,p,q");
    assert.equal(lines.length, expected.length);
    const rows = [];
    for (let i = 1; i < lines.length; i++) {
      const values = lines[i].split(",");
      assert.equal(values.length, 3);
      const [day, p, q] = values;
      assert.equal(day, expected[i].split(",")[0]);
      for (const val of [p, q])
        assert(
          val === "" ||
            (/^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(val) &&
              Number.isFinite(+val)),
        );
      rows.push([req.panel, id, day, p, q].join(","));
    }
    fs.writeSync(fd, rows.join("\n") + "\n");
  }
  fs.closeSync(fd);
  const selected = ids.map(([, id]) => "'" + id + "'").join(",");
  const where = " WHERE panel='" + req.panel + "' AND id IN (" + selected + ")";
  const sql =
    `.bail on
SET threads=1;
CREATE TABLE expected AS SELECT panel,id,local_day,x,y FROM '${dir}/visible.parquet' ${where};
CREATE TABLE cases AS SELECT * FROM '${dir}/keys.csv' ${where};
CREATE TABLE answers AS SELECT panel,id,local_day,x::DOUBLE x,y::DOUBLE y FROM '${dir}/truth.csv' ${where};
CREATE TABLE candidate AS FROM read_csv('candidate.csv',header=true,columns={'panel':'VARCHAR','id':'VARCHAR','local_day':'DATE','p':'DOUBLE','q':'DOUBLE'});
` + read(join(import.meta.dirname, "../score.sql"));
  try {
    execFileSync("duckdb", ["-no-agent", "-bail", "-list", ":memory:"], {
      input: sql,
      stdio: ["pipe", "ignore", "pipe"],
      timeout: 90000,
    });
    receipt = {
      ...common,
      status: "ok",
      elapsed_ms: Number(elapsed),
      metrics: JSON.parse(read("aggregate.json")),
    };
  } catch (e) {
    const msg = String(e.stderr);
    receipt.status = msg.includes("Error: input_invalid")
      ? "input_invalid"
      : msg.includes("Error: run_failed")
        ? "run_failed"
        : msg.includes("Error: output_invalid")
          ? "output_invalid"
          : "scoring_failed";
  }
} catch {}
const bytes = JSON.stringify(receipt);
fs.writeFileSync(
  "sealed",
  JSON.stringify([
    bytes,
    createHmac("sha256", token).update(bytes).digest("hex"),
  ]),
  { flag: "wx" },
);
