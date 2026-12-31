// Exercise process separation, normalized handoff and gate with synthetic fixtures.
import fs from "node:fs";
import { join } from "node:path";
import { randomBytes, createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import assert from "node:assert/strict";
import { release } from "../gate.mjs";
const code = "SN000000001";
for (const panel of ["temperature", "wind", "solar"]) {
  const dir = fs.mkdtempSync(join(tmpdir(), "test-"));
  try {
    const station = join(dir, code),
      data = join(dir, "data", code);
    fs.mkdirSync(data, { recursive: true });
    fs.mkdirSync(station);
    const write = (name, text) => fs.writeFileSync(join(dir, name), text);
    const fields = {
      wind: ["wind_ms", "wind_deg"],
      temperature: ["tmin_c", "tmax_c"],
      solar: ["solar_mj"],
    }[panel];
    const second = fields.length === 2;
    const req = {
      panel,
      sites: 1,
      elapsed_ms: 1000,
      method: "MICE",
      counts: Object.fromEntries(fields.map((f) => [f, [1, 1]])),
    };
    write("request", JSON.stringify(req));
    write("ids", JSON.stringify([[code, "ABC"]]));
    const prefix = panel + ",ABC,2020-02-";
    write(
      "keys.csv",
      "panel,id,local_day,second_field\n" + prefix + "29," + second + "\n",
    );
    write(
      "truth.csv",
      "panel,id,local_day,x,y\n" + prefix + "29,1," + (second ? 3 : "") + "\n",
    );
    execFileSync(
      "duckdb",
      [
        "-no-agent",
        ":memory:",
        `copy (select '${panel}' panel,'ABC' id,date '2020-02-28'+i::int local_day,if(i=0,1.0,NULL) x,if(i=0 and ${second},3.0,NULL) y from range(2) x(i)) to 'visible.parquet'`,
      ],
      { cwd: dir },
    );
    write(
      "data/" + code + "/daily.csv",
      "date,value\n2020-02-28,1\n2020-02-29,\n",
    );
    for (const wrong of [false, true]) {
      const key = randomBytes(32);
      write(
        code + "/predictions.csv",
        "date,p,q\n2020-02-28,1," +
          (second ? "3" : "") +
          "\n2020-02-" +
          (wrong ? "28" : "29") +
          ",2," +
          (second ? "3" : "") +
          "\n",
      );
      execFileSync(
        process.execPath,
        [
          join(import.meta.dirname, "private.mjs"),
          dir,
          dir,
          "ids",
          "request",
          "1000",
        ],
        { cwd: dir, input: key },
      );
      const [text, tag] = JSON.parse(fs.readFileSync(join(dir, "sealed")));
      const result = release(
        {
          ...req,
          digest: createHash("sha256")
            .update(JSON.stringify(req))
            .digest("hex"),
        },
        key,
        Buffer.from(text),
        Buffer.from(tag, "hex"),
      );
      assert.equal(result.status, wrong ? "output_invalid" : "ok");
      for (const file of ["aggregate.json", "candidate.csv", "sealed"])
        fs.rmSync(join(dir, file), { force: true });
    }
  } finally {
    fs.rmSync(dir, { recursive: true });
  }
}
console.log("Closed process handoffs passed");
