// Link immutable downloads into a fresh site on the same volume. Avoid a
// second copy of the full records when replacing an existing site.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
module.exports = function records({ pk, stage, stations, hash }) {
  const pkg = path.join(pk, "20261231-station-explorer-e2");
  const dir = path.join(pkg, "raw/records");
  const catalog = fs.readFileSync(path.join(dir, "catalog.json"));
  assert.equal(
    hash(catalog),
    fs.readFileSync(path.join(pkg, "artifacts/catalog.sha256"), "utf8").trim(),
  );
  const rows = new Map(JSON.parse(catalog).map((s) => [s.key, s]));
  const out = path.join(stage, "records");
  fs.mkdirSync(out);
  for (const s of stations) {
    const key = s.network + "-" + s.station.replaceAll(":", "-");
    assert.match(key, /^[A-Za-z0-9-]+$/);
    const row = rows.get(key);
    rows.delete(key);
    assert.equal(row.hours, s.span_hours);
    const src = path.join(dir, key);
    const manifest = fs.readFileSync(path.join(src, "manifest.json"));
    assert.equal(hash(manifest), row.sha256);
    const m = JSON.parse(manifest);
    assert.equal(m.station, s.station);
    assert.equal(m.network, s.network);
    assert.equal(m.offset_hours, s.offset_hours);
    assert.equal(m.years.length, row.years);
    s.records = row.sha256;
    const target = path.join(out, key);
    fs.mkdirSync(target);
    const files = ["manifest.json", "daily.parquet", "index.js"];
    for (const { year } of m.years) files.push(year + ".js", year + ".parquet");
    for (const f of files) fs.linkSync(path.join(src, f), path.join(target, f));
  }
  assert.equal(rows.size, 0);
  return hash(catalog);
};
