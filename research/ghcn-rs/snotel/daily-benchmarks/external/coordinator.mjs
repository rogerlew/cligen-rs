// One opaque launch capability per request. No comparator streams inherited.
import fs from "node:fs";
import { createServer } from "node:http";
import { spawn, spawnSync, execFileSync } from "node:child_process";
import { createHash, createHmac, randomBytes, randomUUID } from "node:crypto";
import { join } from "node:path";
import assert from "node:assert/strict";
import { release } from "../gate.mjs";
process.umask(0o077);
const [method, panel, group, dir, publicDir] = process.argv.slice(2);
const root = process.cwd(),
  src = import.meta.dirname;
const read = (f) => fs.readFileSync(f);
const digest = (x) => createHash("sha256").update(x).digest("hex");
const hash = (f) => digest(read(f));
const write = (name, json) =>
  fs.writeFileSync(name, JSON.stringify(json), { flag: "wx" });
const now = () => Math.round(performance.now());
assert(
  ["temperature", "wind", "solar"].includes(panel) &&
    ["MICE", "PHIGI"].includes(method) &&
    /^[0-8]$/.test(group),
);
const id = randomUUID(),
  run = join(root, id),
  pub = join(publicDir, id);
fs.mkdirSync(run);
const invoke = method + "-" + panel + ".sealed";
const ids = read(dir + "/groups.csv")
  .toString()
  .trimEnd()
  .split("\n")
  .slice(1)
  .map((l) => l.split(","))
  .filter(([p, , , g]) => p === panel && (group === "0" || group === g))
  .map(([, s, c]) => [c, s])
  .sort((a, b) => (a[1] < b[1] ? -1 : 1));
assert(
  ids.length > 0 &&
    ids.every(([c, s]) => /^SN\d{9}$/.test(c) && /^\d+:[A-Z]{2}:SNTL$/.test(s)),
);
const file = join(run, "ids.json");
write(file, ids);
const tree = (base) => {
  const h = createHash("sha256");
  for (const f of fs.readdirSync(base, { recursive: true }).sort()) {
    const name = join(base, f),
      st = fs.lstatSync(name);
    if (st.isDirectory()) continue;
    h.update(
      JSON.stringify([
        f,
        st.mode,
        st.isSymbolicLink() ? fs.readlinkSync(name) : hash(name),
      ]),
    );
  }
  return h.digest("hex");
};
const fields = {
  temperature: ["tmin_c", "tmax_c"],
  wind: ["wind_ms", "wind_deg"],
  solar: ["solar_mj"],
}[panel];
const counts = {};
const rows = JSON.parse(
  execFileSync(
    "duckdb",
    [
      "-no-agent",
      "-json",
      ":memory:",
      `SELECT count(*) n,count(distinct id) sites,count(*) FILTER(second_field) n2,count(distinct id) filter(second_field) sites2 FROM 'keys.csv' WHERE panel='${panel}' AND id IN (${ids.map(([, s]) => "'" + s + "'").join(",")})`,
    ],
    { cwd: dir },
  ),
)[0];
assert.equal(rows.sites, ids.length);
counts[fields[0]] = [rows.sites, rows.n];
if (fields[1]) counts[fields[1]] = [rows.sites2, rows.n2];
for (const pair of Object.values(counts))
  assert(pair.every((n) => Number.isSafeInteger(n) && n > 0));
const transport =
  invoke + ".transport";
function identity() {
  return {
    runtime: tree("runtime"),
    invocation: hash(invoke),
    transport: transport ? tree(transport) : null,
    launcher: hash("enter"),
    profile: hash("blackbox.sb"),
    selection: hash(file),
    inputs: digest(
      JSON.stringify(ids.map(([code]) => [code, tree("data/" + code)])),
    ),
    scorer: digest(
      JSON.stringify(
        ["coordinator.mjs", "private.mjs", "../score.sql", "../gate.mjs"].map(
          (f) => hash(join(src, f)),
        ),
      ),
    ),
    keys: hash(dir + "/keys.csv"),
    truth: hash(dir + "/truth.csv"),
    masked: hash(dir + "/visible.parquet"),
    native: hash(dir + "/native.csv"),
  };
}
const req = {
  id,
  method,
  panel,
  cohort: Number(group),
  base: "8c1a12be5c05041af98bb3702dc3e77e2d4c29c0",
  revision: "a82362114d495c7d41c1ff1f18c5853e905b9970",
  version: "2.1.1",
  access: "system",
  seed: 20261228,
  clock: "D2 fixed local standard, calendar years containing station spans, 1996-2021",
  fields,
  counts,
  sites: ids.length,
  days: rows.n,
  predictors: [
    "station metadata",
    "masked daily " + fields.join(" "),
    "ERA5 " +
      ["tmin_c", "tmax_c", "td_c", "solar_mj", "wind_ms", "wind_deg", "rain_mm"]
        .filter((f) => !fields.includes(f))
        .join(" "),
  ],
  workers: 10,
  timeout_ms: 300000,
  ...identity(),
};
const registration = pub + ".request.json";
write(registration, req);
const sha = hash(registration);
const token = randomBytes(24).toString("hex"),
  socket = join(root, id + ".sock");
let used = false;
const runOne = (job) =>
  new Promise((resolve) => {
    const t = now();
    const child = spawn(join(root, "enter"), ["./invoke", method, panel], {
      cwd: job,
      detached: true,
      stdio: "ignore",
      env: { PATH: "/usr/bin:/bin", HOME: job, TMPDIR: job },
    });
    let expired = false;
    const timer = setTimeout(() => {
      expired = true;
      try {
        process.kill(-child.pid, "SIGKILL");
      } catch {}
    }, req.timeout_ms);
    child.on("error", () => {
      clearTimeout(timer);
      resolve({ ok: false, ms: now() - t });
    });
    child.on("exit", (code) => {
      clearTimeout(timer);
      resolve({ ok: code === 0 && !expired, ms: now() - t });
    });
  });
const server = createServer(async (request, response) => {
  if (
    used ||
    request.method !== "POST" ||
    request.url !== "/" + token + "/" + sha
  ) {
    response.writeHead(403).end();
    return;
  }
  used = true;
  server.close();
  const key = randomBytes(32);
  let code = "identity_mismatch",
    timing,
    receipt;
  const jobs = ids.map(([c]) => join(root, "job-" + id + "-" + c));
  const accept = (bytes, tag) =>
    release(
      { ...req, digest: sha, elapsed_ms: timing?.elapsed_ms },
      key,
      bytes,
      tag,
    );
  try {
    assert.equal(hash(registration), sha);
    const same = identity();
    for (const k in same) assert.equal(req[k], same[k]);
    code = "input_invalid";
    for (const [i, [station]] of ids.entries()) {
      const job = jobs[i];
      fs.mkdirSync(job);
      if (transport) {
        fs.cpSync(transport, job, { recursive: true });
        assert.equal(tree(job), req.transport);
      }
      fs.cpSync("runtime/priors", join(job, "priors"), { recursive: true });
      for (const f of ["site.csv", "daily.csv", "invoke"]) {
        const from = f === "invoke" ? invoke : join("data", station, f);
        assert(fs.lstatSync(from).isFile());
        fs.copyFileSync(from, join(job, f));
        assert.equal(hash(from), hash(join(job, f)));
      }
    }
    code = "run_failed";
    let next = 0;
    const results = [];
    const start = now();
    await Promise.all(
      Array.from({ length: 10 }, async () => {
        while (next < jobs.length) {
          const i = next++;
          results[i] = await runOne(jobs[i]);
        }
      }),
    );
    const elapsed = now() - start;
    const times = results.map((t) => t.ms).sort((a, b) => a - b);
    const n = times.length;
    assert(
      n === req.sites &&
        times[0] > 0 &&
        times.at(-1) <= elapsed + 1 &&
        elapsed <= Math.ceil(n / 10) * 300000 + 30000,
    );
    timing = {
      run: id,
      machine: "Apple M4",
      workers: 10,
      stations: n,
      elapsed_ms: elapsed,
      station_median_ms:
        (times[Math.floor((n - 1) / 2)] + times[Math.floor(n / 2)]) / 2,
      station_p95_ms: times[Math.ceil(0.95 * n) - 1],
      score_attempt_ms: null,
    };
    assert(results.every((r) => r.ok));
    code = "output_invalid";
    for (const [i, [station]] of ids.entries()) {
      const pred = join(jobs[i], "predictions.csv"),
        st = fs.lstatSync(pred);
      assert(st.isFile() && st.nlink === 1 && st.size > 0 && st.size < 2000000);
      fs.mkdirSync(join(run, station));
      fs.copyFileSync(pred, join(run, station, "predictions.csv"));
    }
    code = "scoring_failed";
    for (const [f, k] of [
      ["visible.parquet", "masked"],
      ["truth.csv", "truth"],
      ["keys.csv", "keys"],
    ])
      assert.equal(hash(join(dir, f)), req[k]);
    assert.equal(hash(registration), sha);
    assert.equal(hash(file), req.selection);
    const t = now();
    const scorer = spawnSync(
      process.execPath,
      [
        join(src, "private.mjs"),
        root,
        dir,
        file,
        registration,
        String(elapsed),
      ],
      {
        cwd: run,
        input: key,
        stdio: ["pipe", "ignore", "ignore"],
        timeout: 120000,
      },
    );
    timing.score_attempt_ms = now() - t;
    assert(
      scorer.status === 0 &&
        timing.score_attempt_ms > 0 &&
        timing.score_attempt_ms <= 120000,
    );
    const [bytes, tag] = JSON.parse(read(join(run, "sealed")));
    receipt = accept(Buffer.from(bytes), Buffer.from(tag, "hex"));
  } catch {
    const bytes = Buffer.from(
      JSON.stringify({ version: 1, request_sha256: sha, method, status: code }),
    );
    receipt = accept(bytes, createHmac("sha256", key).update(bytes).digest());
  } finally {
    for (const path of [...jobs, run])
      fs.rmSync(path, { force: true, recursive: true });
    key.fill(0);
  }
  write(pub + ".json", receipt);
  if (timing) write(pub + ".timing.json", timing);
  response.writeHead(204).end();
});
server.requestTimeout = 0;
server.listen(socket, () => console.log(socket, token, sha));
