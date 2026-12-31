// Reuse the exact executable, inputs and worker counts from replay.sh.
// Stage symlinks and verify every output outside the timed interval.
import {
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
} from "node:fs";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";

const bin = resolve(import.meta.dirname, "../../../../target/ghcn-rs/release");
const env = { ...process.env, RAYON_NUM_THREADS: "4", POLARS_MAX_THREADS: "1" };
const hash = (dir, folders) => {
  const h = createHash("sha256");
  for (const f of folders)
    for (const name of readdirSync(join(dir, f)).sort())
      h.update(f + "/" + name + "\n").update(
        createHash("sha256")
          .update(readFileSync(join(dir, f, name)))
          .digest(),
      );
  return h.digest("hex");
};

const batches = [];
for (const [panel, sub, stations, commands, outputs] of [
  [
    "temperature",
    "temperature/suppressed",
    534,
    [
      ["ghcn-snotel", "temperature-predict"],
      ["examples/s8", "predict"],
    ],
    ["pred", "s8"],
  ],
  ["wind", "wind", 83, [["examples/wind", "predict"]], ["pred"]],
  [
    "solar",
    "solar/shift",
    36,
    [["examples/solar", "predict"]],
    ["pred", "external"],
  ],
]) {
  const src = resolve(sub);
  const expected = hash(src, outputs);
  const trials = [];
  for (let i = 0; i <= 5; i++) {
    const cwd = mkdtempSync(resolve("trial-"));
    try {
      const inputs = [
        "stations.parquet",
        "grid",
        "masked",
        ...(panel === "temperature" ? ["prism", "controls"] : ["blocks"]),
      ];
      for (const file of inputs) symlinkSync(join(src, file), join(cwd, file));
      const start = performance.now();
      for (const [name, command] of commands)
        execFileSync(join(bin, name), [command], { cwd, env });
      const elapsed = Math.round(performance.now() - start);
      assert.equal(hash(cwd, outputs), expected);
      if (i) trials.push(elapsed);
    } finally {
      rmSync(cwd, { recursive: true });
    }
  }
  batches.push({
    panel,
    stations,
    prediction_sha256: expected,
    trials_ms: trials,
    median_ms: trials.toSorted((a, b) => a - b)[2],
  });
}
console.log(
  JSON.stringify(
    {
      machine: execFileSync("sysctl", ["-n", "machdep.cpu.brand_string"], {
        encoding: "utf8",
      }).trim(),
      rayon: 4,
      polars: 1,
      warmups: 1,
      batches,
    },
    null,
    2,
  ),
);
