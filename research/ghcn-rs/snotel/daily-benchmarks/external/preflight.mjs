// No external software is launched. Only a closed pass/failure code leaves.
// The one-use synthetic agent seals its own public CLI invocation.
import fs from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const [job, method, panel] = process.argv.slice(2);
const dir = job + "/";
const path = dir + "status";
assert(/^job-[a-zA-Z0-9]{6}$/.test(job));
const read = (name) => fs.readFileSync(dir + name, "utf8").trimEnd();
const digest = (name) =>
  createHash("sha256")
    .update(fs.readFileSync(dir + name))
    .digest("hex");
const status = read("status");
const record = {
  method,
  panel,
  inputs: digest("identity"),
  status: "output_invalid",
};
assert.equal(read("request"), method + " " + panel + " seed 20261228");
if (
  [
    "entrypoint_unavailable",
    "input_invalid",
    "run_failed",
    "output_invalid",
  ].includes(status)
)
  record.status = status;
else
  try {
    assert.equal(status, "ready");
    const data = read("daily.csv").split(/\r?\n/),
      out = read("predictions.csv").split(/\r?\n/);
    assert.equal(data.length, 1097);
    assert.equal(out.length, data.length);
    assert.equal(out[0], "date,p,q");
    const idx = { temperature: [1, 2], wind: [6, 7], solar: [5] }[panel];
    let hidden = 0;
    const good = idx.map(() => 0);
    for (let i = 1; i < data.length; i++) {
      const row = data[i].split(","),
        values = out[i].split(",");
      assert.equal(values.length, 3);
      assert.equal(values[0], row[0]);
      if (panel === "solar") assert.equal(values[2], "");
      if (!row[idx[0]]) hidden++;
      idx.forEach((col, j) => {
        const raw = values[j + 1];
        assert(
          /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(raw) &&
            Number.isFinite(+raw),
        );
        if (row[col]) {
          let diff = Math.abs(+raw - Number(row[col]));
          if (col === 7) diff = Math.min(diff, Math.abs(diff - 360));
          if (diff <= (col === 7 ? 1 : col < 3 ? 0.3 : 0.1)) good[j]++;
        }
      });
    }
    assert(hidden > 0 && good.every((n) => n >= 0.98 * (1096 - hidden)));
    const name = method + "-" + panel + ".sealed";
    fs.copyFileSync(dir + "invoke", name, fs.constants.COPYFILE_EXCL);
    fs.chmodSync(name, 0o500);
    record.invocation = digest("invoke");
    record.status = "ok";
  } catch {}
console.log(JSON.stringify(record));
