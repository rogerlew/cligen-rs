// Build one verified local profile per station. Load only the chosen profile.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { createHash } = require("node:crypto");
const hash = (d) => createHash("sha256").update(d).digest("hex");
const read = (p) => fs.readFileSync(p);
function* lines(filename) {
  const fd = fs.openSync(filename, "r"),
    buf = Buffer.alloc(1 << 20);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let rest = "";
  try {
    for (let n; (n = fs.readSync(fd, buf)) > 0; ) {
      const rows = (
        rest + decoder.decode(buf.subarray(0, n), { stream: true })
      ).split("\n");
      rest = rows.pop();
      yield* rows;
    }
    rest += decoder.decode();
    if (rest) yield rest;
  } finally {
    fs.closeSync(fd);
  }
}
// Ordered rows let us publish a station at a time, including under file://.
module.exports = function profiles({
  pk,
  stage,
  stations,
  bundle,
  manifest,
  duckdb,
}) {
  const input = (k) => path.join(path.dirname(bundle), k);
  const release = manifest.release;
  const q1 = input("q1"),
    q2 = input("q2");
  function check(dir, name, prior, names) {
    const m = JSON.parse(read(path.join(dir, "manifest.json")));
    assert.equal(m.release, release);
    assert.equal(m.format, "station-explorer-" + name + "-v1");
    assert.equal(
      m[prior + "_manifest_sha256"],
      hash(read(path.join(input(prior), "manifest.json"))),
    );
    for (const f of names)
      assert.equal(hash(read(path.join(dir, f))), m.assets[f].sha256, f);
    return m;
  }
  const evidence = check(q1, "q1", "q0", [
    "evidence.parquet",
    "wind_sectors.parquet",
  ]);
  const pinned = JSON.parse(
    read(path.join(pk, "20261231-station-explorer-refresh/artifacts/q1.json")),
  );
  assert.deepEqual(evidence.assets, pinned.assets);
  const receipts = new Map();
  {
    const links = check(q2, "q2", "q1", ["links.parquet", "receipts.json"]);
    assert.deepEqual(
      links,
      JSON.parse(
        read(
          path.join(pk, "20261231-station-explorer-refresh/artifacts/q2.json"),
        ),
      ),
    );
    for (const r of JSON.parse(read(path.join(q2, "receipts.json")))) {
      assert(r.id && !receipts.has(r.id));
      receipts.set(r.id, r);
    }
  }
  const file = (d, f) => "'" + path.join(d, f).replaceAll("'", "''") + "'";
  // Hash the large archives incrementally, before reading any daily values.
  const store = "20261230-cligen-build-b5/raw/build";
  const current = JSON.parse(read(path.join(pk, store, "current.json")));
  const sources = [
    ["GHCN", "g"],
    ["SNOTEL", "s"],
  ].map(([network, alias]) => {
    const id = current[network.toLowerCase()].release_id;
    assert(/^[a-f0-9]{64}$/.test(id));
    return [network, path.join(store, "releases", id, "climate.duckdb"), alias];
  });
  const attach = sources.map(([network, name, alias]) => {
    const fd = fs.openSync(path.join(pk, name), "r");
    const digest = createHash("sha256"),
      buffer = Buffer.allocUnsafe(1 << 22);
    try {
      for (let n; (n = fs.readSync(fd, buffer)) > 0; )
        digest.update(buffer.subarray(0, n));
    } finally {
      fs.closeSync(fd);
    }
    assert.equal(
      digest.digest("hex"),
      manifest.sources.find((s) => s.network === network).file_sha256,
      network,
    );
    return "ATTACH " + file(pk, name) + " AS " + alias + " (READ_ONLY);";
  });
  const link = "q.status,q.receipt_ids,q.limitations";
  const join = `LEFT JOIN ${file(q2, "links.parquet")} q USING(network,station,month,parameter)`;
  execFileSync(
    duckdb,
    [
      "-bail",
      "-list",
      "-init",
      "/dev/null",
      ":memory:",
      `
    ${attach.join("\n")}
    CREATE TEMP VIEW annual AS FROM ${file(bundle, "annual.parquet")};
    ${read(path.join(__dirname, "seasonal.sql"))}
    COPY (SELECT e.*,${link} FROM ${file(q1, "evidence.parquet")} e ${join} ORDER BY 1,2,3,4,5) TO 'cells.ndjson' (FORMAT JSON);
    COPY (FROM ${file(q1, "wind_sectors.parquet")} ORDER BY network,station,month,sector_id) TO 'wind.ndjson' (FORMAT JSON);
    `,
    ],
    { cwd: stage },
  );
  const seasonal = lines(path.join(stage, "seasonal.ndjson"));
  const pack = {};
  const cells = lines(path.join(stage, "cells.ndjson")),
    wind = lines(path.join(stage, "wind.ndjson"));
  const groups = new Set();
  fs.mkdirSync(path.join(stage, "profiles"));
  for (const s of stations) {
    const id = s.network + "/" + s.station;
    const used = new Set();
    function collect(iter, n, kind) {
      const all = [],
        keys = new Set();
      for (let i = 0; i < n; i++) {
        const row = JSON.parse(iter.next().value);
        assert.equal(row.network + "/" + row.station, id);
        assert(
          Number.isInteger(row.month) && row.month >= 1 && row.month <= 12,
        );
        if (kind === "cells") {
          assert.equal(row.release_id, release);
          assert(
            ["observed", "partial", "linked", "unavailable"].includes(
              row.status,
            ),
          );
          assert(
            Array.isArray(row.receipt_ids) && Array.isArray(row.limitations),
          );
          for (const code of row.receipt_ids) {
            assert.equal(receipts.get(code)?.network, s.network, code);
            used.add(code);
          }
          groups.add(row.parameter);
        } else assert(row.sector_id >= -1 && row.sector_id < 16);
        keys.add(row.month + "/" + (row.parameter ?? row.sector_id));
        delete row.release_id;
        delete row.network;
        delete row.station;
        pack[kind] ??= Object.keys(row);
        all.push(pack[kind].map((k) => row[k]));
      }
      assert.equal(keys.size, n);
      return all;
    }
    const summary = Array.from({ length: 13 }, (_, month) => {
      const v = JSON.parse(seasonal.next().value);
      assert.equal(v.network + "/" + v.station, id);
      assert.equal(v.month, month);
      assert.equal(v.years, s.whole_years_in_span);
      assert.equal(v.last_year - v.first_year + 1, v.years);
      const values = [v.mm, v.wet, v.high, v.low];
      assert(values.every(Number.isFinite));
      return { values, first: v.first_year, last: v.last_year };
    });
    const data = {
      years: [summary[0].first, summary[0].last],
      annual: summary[0].values,
      normals: summary.slice(1).map((r) => r.values),
      id,
      release,
      cells: collect(cells, 252, "cells"),
      wind: collect(wind, 204, "wind"),
      receipts: [...used].map((code) => receipts.get(code)),
    };
    const body = JSON.stringify(data);
    s.profile = hash(body);
    fs.writeFileSync(
      path.join(stage, "profiles", s.profile + ".js"),
      "window.profilePayload=" + JSON.stringify(body) + ";\n",
    );
  }
  assert.equal(groups.size, 21);
  for (const it of [cells, wind, seasonal]) assert(it.next().done);
  for (const f of ["cells.ndjson", "wind.ndjson", "seasonal.ndjson"])
    fs.unlinkSync(path.join(stage, f));
  pack.sources = manifest.sources.map(
    ({ network, schema_id, file_sha256 }) => ({
      network,
      schema_id,
      file_sha256,
    }),
  );
  return pack;
};
