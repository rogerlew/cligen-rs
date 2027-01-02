// Run from scratch, after prepare.sh and build.py. No external comparator.
import fs from "node:fs";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { join, resolve } from "node:path";

const root = process.cwd(),
  src = resolve(import.meta.dirname, "..");
const docs = resolve(src, "../../docs/work-packages");
const read = (path) => fs.readFileSync(path, "utf8");
const sha = (file) =>
  createHash("sha256").update(fs.readFileSync(file)).digest("hex");
const records = (file) =>
  read(file)
    .trimEnd()
    .split("\n")
    .slice(1)
    .map((line) => line.split(","));
const run = (file, args, options = {}) =>
  execFileSync(file, args, { encoding: "utf8", ...options });
const machine = run("sysctl", ["-n", "machdep.cpu.brand_string"]).trim();
const bin = (name) => join(root, "bin", name);
const native = (name) => join(docs, "20261228-" + name, "raw");
const daily = read(join(import.meta.dirname, "daily.sql"));
const id = "parse_filename(filename,true) AS code,";
const meanWind =
  "avg(a) x,if(paired AND countif(a>0 AND b IS NULL)=0, (degrees(atan2(avg(if(a=0,0,a*sin(radians(b)))),avg(if(a=0,0,a*cos(radians(b))))))+360)%360,NULL) y,NULL z";
const energy = "sum(a)*0.0036 x,NULL y,NULL z";
const extremes = "min(a) x,max(a) y,";
const ghcnWind = [id + "hr tick,W5G_s a,W5G_d b", meanWind];
const panels = {
  air: [
    18,
    615,
    10,
    id + "hour tick,t a,td b",
    extremes + "if(count(b)=24,avg(b),NULL) z",
  ],
  sun: [7, 239, 7, id + "hour tick,S2 a", energy],
  dense: [11, 546, 10, ...ghcnWind],
  sparse: [40, 1485, 10, ...ghcnWind],
  temperature: [
    156,
    21324,
    4,
    "sid::VARCHAR AS code,t tick,s8 a",
    extremes + "NULL z",
    "temperature/suppressed",
  ],
  solar: [
    24,
    3232,
    4,
    "sid::VARCHAR AS code,t tick,l3 a",
    energy,
    "solar/shift",
  ],
  wind: [
    77,
    11410,
    4,
    "sid::VARCHAR AS code,t tick,s2 a,d2 b",
    meanWind,
    "wind",
  ],
};
const refs = records("reference.csv");
function number(s) {
  if (s === "") return null;
  assert(s && Number.isFinite(+s));
  return +s;
}
function check(cwd, config) {
  const { batch, expected, targets, output } = config;
  assert.deepEqual(
    fs
      .readdirSync(join(cwd, output))
      .filter((f) => f.endsWith(".parquet"))
      .map((f) => f.slice(0, -8))
      .sort(),
    targets,
  );
  const file = join(cwd, "daily.csv");
  const rows = records(file);
  assert.equal(rows.length, expected.length);
  let maxDelta = 0;
  for (let i = 0; i < rows.length; i++) {
    const [id, date, ...values] = rows[i],
      [station, day, ...ref] = expected[i];
    assert.deepEqual([id, date], [station, day]);
    assert.equal(values.length, 3);
    for (const [col, s] of values.entries()) {
      const got = number(s),
        want = number(ref[col]);
      if (want === null) {
        assert.equal(got, null);
        continue;
      }
      assert.notEqual(got, null);
      let delta = Math.abs(got - want);
      if (col === 1 && ["wind", "dense", "sparse"].includes(batch)) {
        assert(got >= 0 && got <= 360);
        delta = Math.min(delta, 360 - delta);
      }
      assert(
        delta <= 1e-9,
        batch + " " + day + " field " + col + " difference " + delta,
      );
      maxDelta = Math.max(delta, maxDelta);
    }
  }
  return { sha256: sha(file), max_delta: maxDelta };
}

function trial(config) {
  const { batch, workers, output, sql, folder } = config;
  const cwd = fs.mkdtempSync(join(root, "trial-"));
  try {
    const env = {
      ...process.env,
      POLARS_MAX_THREADS: "1",
      RAYON_NUM_THREADS: String(workers),
      WIND_PANEL: batch,
    };
    const cmd = (file, args) => run(file, args, { cwd, env });
    const invoke = (name, fixture, out, scope) =>
      cmd(join(src, "predict-macos.sh"), [
        bin(name),
        fixture,
        join(cwd, out),
        scope,
      ]);
    fs.copyFileSync("lists/" + batch + ".csv", join(cwd, "cases.csv"));
    if (folder) {
      for (const f of [
        "stations.parquet",
        "grid",
        "masked",
        ...(batch === "temperature" ? ["prism", "controls"] : ["blocks"]),
      ])
        fs.symlinkSync(join(root, "sn", folder, f), join(cwd, f));
    } else if (batch === "air") {
      const inputs = join(cwd, "dew", "inputs");
      fs.mkdirSync(inputs, { recursive: true });
      // The launcher must deny reads of this sentinel outside the input tree.
      fs.mkdirSync(join(cwd, "dew", "private"));
      fs.writeFileSync(
        join(cwd, "dew", "private", "manifest.csv"),
        "sandbox probe\n",
      );
      for (const name of ["channels", "era", "prism"])
        for (const ext of ["json", "parquet"]) {
          const f = name + "." + ext;
          fs.copyFileSync(
            join(native("humidity"), "fixture", "inputs", f),
            join(inputs, f),
            fs.constants.COPYFILE_FICLONE,
          );
        }
    }
    const start = performance.now();
    if (batch === "air") {
      invoke(
        "ghcn-temperature",
        join(native("ghcnh-imputation"), "final"),
        "dew/inputs/air",
        "T14",
      );
      invoke("ghcn-humidity", join(cwd, "dew"), output, "D");
    } else if (batch === "sun") {
      invoke("ghcn-solar", join(native("solar"), "fixture"), output, "all");
    } else if (!folder) {
      invoke(
        "ghcn-wind",
        join(native("wind-hybrid"), "guard", "fixture"),
        output,
        "hybrid-guard",
      );
    } else if (batch === "temperature") {
      cmd(bin("ghcn-snotel"), ["temperature-predict"]);
      cmd(bin("s8"), ["predict"]);
    } else cmd(bin(batch), ["predict"]);
    run("duckdb", ["-no-agent", "-bail", "-list", ":memory:"], {
      cwd,
      env,
      input: sql,
    });
    const elapsed_ms = +(performance.now() - start).toFixed(3);
    const result = check(cwd, config);
    return { elapsed_ms, ...result };
  } finally {
    fs.rmSync(cwd, { recursive: true, force: true });
  }
}
const all = [];
const checkOnly = process.argv.includes("--check");
for (const [
  batch,
  [sites, days, workers, columns, measures, folder],
] of Object.entries(panels)) {
  const targets = read("lists/" + batch)
    .trim()
    .split("\n")
    .sort();
  const expected = refs.filter((r) => r[0] === batch).map((r) => r.slice(1));
  const cases = records("lists/" + batch + ".csv");
  assert.equal(expected.length, days);
  assert.equal(new Set(expected.map((r) => r[0])).size, sites);
  assert.equal(targets.length, sites);
  assert.equal(cases.length, days);
  assert.deepEqual(
    cases.map((r) => [r[1], r[3]]),
    expected.map((r) => r.slice(0, 2)),
  );
  for (const [i, r] of cases.entries()) {
    assert.equal(r[5], String(expected[i][3] !== ""));
    assert.equal(expected[i][4] !== "", batch === "air");
  }
  const output = batch === "temperature" ? "s8" : "pred";
  const sql = daily
    .replace("@output@", output)
    .replace("@columns@", columns)
    .replace("@measures@", measures);
  const config = { batch, workers, output, sql, folder, targets, expected };
  const warm = trial(config);
  console.error(batch, "verified warm-up", warm.elapsed_ms, warm.max_delta);
  const trials = [];
  if (checkOnly) continue;
  for (let i = 0; i < 5; i++) {
    const result = trial(config);
    assert.equal(result.sha256, warm.sha256);
    trials.push(result.elapsed_ms);
  }
  all.push({
    batch,
    sites,
    days,
    workers,
    keys_sha256: sha("lists/" + batch + ".csv"),
    daily_sha256: warm.sha256,
    max_delta: warm.max_delta,
    warmup_ms: warm.elapsed_ms,
    trials_ms: trials,
    median_ms: trials.toSorted((a, b) => a - b)[2],
  });
}
console.log(
  JSON.stringify(
    { machine, polars_threads: 1, duckdb_threads: 1, batches: all },
    null,
    2,
  ),
);
