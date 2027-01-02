// Offline public consistency checks. Private signing keys are destroyed.
import fs from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const pk = join(
  import.meta.dirname,
  "../../../../../docs/work-packages/20261231-snotel-daily-benchmarks/artifacts",
);
const read = (f) => fs.readFileSync(join(pk, f), "utf8");
const json = (f) => JSON.parse(read(f));
const sha = (s) => createHash("sha256").update(s).digest("hex");
const hashes = (name) =>
  Object.fromEntries(
    read(name)
      .trim()
      .split("\n")
      .map((line) => line.split("  ").reverse()),
  );
const fixture = hashes("fixture.sha256"),
  pad = hashes("padded.sha256");
assert.equal(pad["groups.csv"], hashes("weather.sha256")["groups.csv"]);
const native = json("native.json");
const zero = json("zero.json");
for (const row of zero) {
  const field = row.panel === "solar" ? "solar_mj" : "wind_ms";
  const ref = native.find((r) => r.field === field);
  assert.equal(row.sites, ref.sites);
  assert.equal(row.days, ref.days);
  assert.equal(row.bias, -row.mae);
}
const samples = json("samples.json");
const preflight = read("preflight.ndjson")
  .trim()
  .split("\n")
  .map((line) => JSON.parse(line));
const sameKeys = (row, keys) =>
  assert.deepEqual(Object.keys(row).sort(), keys.toSorted());
for (const base of samples.filter((s) => !s.cohort)) {
  const rows = samples.filter((s) => s.field === base.field && s.cohort);
  for (const name of ["sites", "days"])
    assert.equal(
      rows.reduce((n, r) => n + r[name], 0),
      base[name],
    );
  assert(
    Math.abs(
      rows.reduce((n, r) => n + r.mae * r.days, 0) / base.days - base.mae,
    ) < 1e-10,
  );
  const ref = native.find((s) => s.field === base.field);
  assert.equal(base.sites, ref.sites);
  assert.equal(base.days, ref.days);
  assert(Math.abs(base.mae - ref.mae) < 1e-10);
}
const currentScorer = sha(
  JSON.stringify(
    ["coordinator.mjs", "private.mjs", "../score.sql", "../gate.mjs"].map((f) =>
      sha(fs.readFileSync(join(import.meta.dirname, f))),
    ),
  ),
);
const pairedInputs = new Map();
const attempts = [],
  successes = [];
for (const name of fs
  .readdirSync(join(pk, "receipts"))
  .filter((n) => n.endsWith(".request.json"))
  .sort()) {
  const file = "receipts/" + name,
    req = json(file);
  const { id, method, panel, sites, days, cohort } = req;
  assert.equal(name, id + ".request.json");
  const receipt = json("receipts/" + id + ".json"),
    time = json("receipts/" + id + ".timing.json");
  assert.equal(receipt.request_sha256, sha(read(file)));
  assert.equal(receipt.method, method);
  assert.equal(receipt.version, 1);
  assert.equal(req.keys, fixture["keys.csv"]);
  assert.equal(req.truth, fixture["truth.csv"]);
  assert.equal(req.native, fixture["native.csv"]);
  const calendar = req.clock.slice(0, 2);
  assert(["D1", "D2"].includes(calendar));
  assert.equal(
    req.masked,
    (calendar === "D2" ? pad : fixture)["visible.parquet"],
  );
  if (calendar === "D2") {
    assert.equal(req.scorer, currentScorer);
    const key = panel + "/" + cohort;
    const input = [
      req.inputs,
      req.selection,
      req.counts,
      req.predictors,
      req.fields,
    ];
    if (pairedInputs.has(key)) assert.deepEqual(input, pairedInputs.get(key));
    pairedInputs.set(key, input);
  }
  assert.equal(req.seed, 20261228);
  assert.equal(req.timeout_ms, 300000);
  assert.equal(req.workers, 10);
  assert.equal(req.version, "2.1.1");
  assert.equal(req.revision, "a82362114d495c7d41c1ff1f18c5853e905b9970");
  assert(
    preflight.some(
      (p) =>
        p.method === method &&
        p.panel === panel &&
        p.status === "ok" &&
        p.invocation === req.invocation,
    ),
  );
  const rows = samples.filter((s) => s.cohort === cohort && s.panel === panel);
  assert(
    rows.length > 0 && rows.every((s) => s.sites === sites && s.days === days),
  );
  sameKeys(time, [
    "run",
    "machine",
    "workers",
    "stations",
    "elapsed_ms",
    "station_median_ms",
    "station_p95_ms",
    "score_attempt_ms",
  ]);
  assert.equal(time.run, id);
  assert.equal(time.machine, "Apple M4");
  assert.equal(time.workers, 10);
  assert.equal(time.stations, sites);
  assert(
    [time.station_median_ms, time.station_p95_ms, time.elapsed_ms].every(
      (x) => Number.isFinite(x) && x > 0,
    ),
  );
  assert(
    time.station_median_ms <= time.station_p95_ms &&
      time.station_p95_ms <= time.elapsed_ms + 1 &&
      time.elapsed_ms <= Math.ceil(sites / 10) * 300000 + 30000,
  );
  assert(
    time.score_attempt_ms === null ||
      (Number.isInteger(time.score_attempt_ms) &&
        time.score_attempt_ms > 0 &&
        time.score_attempt_ms <= 120000),
  );
  const common = ["version", "status", "request_sha256", "method"];
  const result = {
    id,
    calendar,
    panel,
    method,
    cohort,
    sites,
    days,
    status: receipt.status,
  };
  attempts.push(result);
  if (receipt.status !== "ok") {
    sameKeys(receipt, common);
    assert(
      [
        "run_failed",
        "output_invalid",
        "input_invalid",
        "scoring_failed",
      ].includes(receipt.status),
    );
    continue;
  }
  sameKeys(receipt, [...common, "elapsed_ms", "metrics"]);
  assert.equal(receipt.elapsed_ms, time.elapsed_ms);
  assert(time.score_attempt_ms > 0);
  assert.deepEqual(
    receipt.metrics.map((r) => r.field),
    req.fields.toSorted(),
  );
  for (const metric of receipt.metrics) {
    sameKeys(metric, [
      "panel",
      "field",
      "sites",
      "days",
      "bias",
      "mae",
      "rmse",
    ]);
    assert.equal(metric.panel, panel);
    assert.deepEqual([metric.sites, metric.days], req.counts[metric.field]);
    const { bias, mae, rmse } = metric;
    assert([bias, mae, rmse].every(Number.isFinite));
    assert(
      mae >= 0 &&
        rmse >= 0 &&
        Math.abs(bias) <= mae + 1e-9 &&
        mae <= rmse + 1e-9 &&
        rmse <= Math.sqrt(metric.days) * mae + 1e-9,
    );
    // Check the reported coincidence using only released aggregates.
    if (metric.field === "solar_mj" && !cohort && method === "MICE") {
      const ref = zero.find((r) => r.panel === "solar");
      assert.equal(ref.zero_days, 31);
      for (const key of ["mae", "bias", "rmse"])
        assert(Math.abs(metric[key] - ref[key]) < 1e-10);
    }
    // Direction has a separate gate denominator and no public comparison.
    if (metric.field === "wind_deg") continue;
    const sample = rows.find((s) => s.field === metric.field);
    assert.equal(metric.sites, sample.sites);
    assert.equal(metric.days, sample.days);
  }
  assert(
    !successes.some(
      (s) =>
        s.panel === panel &&
        s.method === method &&
        (!cohort || !s.cohort || s.cohort === cohort),
    ),
  );
  successes.push(result);
}
// Preserve the four original failures and require exactly one triplet per run.
assert.deepEqual(
  attempts
    .filter((r) => r.calendar === "D1")
    .map((r) => [r.method, r.panel, r.cohort, r.status].join("/"))
    .sort(),
  [
    "MICE/solar/0/output_invalid",
    "MICE/temperature/0/run_failed",
    "MICE/temperature/4/run_failed",
    "MICE/wind/0/output_invalid",
  ],
);
assert.deepEqual(
  fs.readdirSync(join(pk, "receipts")).sort(),
  attempts
    .flatMap(({ id }) => [
      id + ".json",
      id + ".request.json",
      id + ".timing.json",
    ])
    .sort(),
);
// Full D2 dispatch for each pair, then all and only nonempty groups
// on a failed panel. D1 failures remain in the ledger.
for (const method of ["MICE", "PHIGI"]) {
  for (const panel of ["solar", "temperature", "wind"]) {
    const runs = attempts.filter(
      (a) => a.calendar === "D2" && a.method === method && a.panel === panel,
    );
    const full = runs.find((a) => a.cohort === 0);
    assert(full);
    const expected =
      full.status === "ok"
        ? [0]
        : [
            ...new Set(
              samples.filter((s) => s.panel === panel).map((s) => s.cohort),
            ),
          ];
    assert.deepEqual(runs.map((r) => r.cohort).sort(), expected.sort());
  }
}
const ordered = attempts.sort(
  (a, b) =>
    a.panel.localeCompare(b.panel) ||
    a.method.localeCompare(b.method) ||
    a.calendar.localeCompare(b.calendar) ||
    a.cohort - b.cohort,
);
const times = [],
  mae = [],
  lines = [];
for (const obj of ordered) {
  const { id, calendar, panel, cohort, method, sites, days, status } = obj;
  const receipt = json("receipts/" + id + ".json"),
    time = json("receipts/" + id + ".timing.json");
  const fields = [
    calendar,
    panel,
    cohort,
    method,
    sites,
    days,
    status,
    time.elapsed_ms,
    time.station_median_ms,
    time.station_p95_ms,
    time.score_attempt_ms ?? "",
    id,
  ];
  lines.push(fields);
  if (status !== "ok") continue;
  times.push({ panel, cohort, method, sites, id, ms: time.elapsed_ms });
  for (const m of receipt.metrics) {
    if (m.field === "wind_deg") continue;
    const native = samples.find(
      (x) => x.cohort === cohort && x.field === m.field,
    );
    const row = mae.find((x) => x.cohort === cohort && x.field === m.field);
    if (!row) mae.push({ ...native, [method]: m.mae });
    else row[method] = m.mae;
  }
}
const rank = (f) => ["tmin_c", "tmax_c", "wind_ms", "solar_mj"].indexOf(f);
mae.sort((a, b) => rank(a.field) - rank(b.field) || a.cohort - b.cohort);
const text =
  "calendar,panel,cohort,method,sites,days,status,elapsed_ms,station_median_ms,station_p95_ms,scoring_ms,run\n" +
  lines.map((x) => x.join(",")).join("\n") +
  "\n";
const report = {
  "attempts.csv": text,
  "matched.json": JSON.stringify({ mae, times }, null, 2) + "\n",
};
for (const [name, body] of Object.entries(report)) {
  if (process.argv.includes("--write")) fs.writeFileSync(join(pk, name), body);
  else assert.equal(read(name), body);
}
console.log(
  attempts.length,
  "verified attempts,",
  successes.length,
  "accepted",
);
