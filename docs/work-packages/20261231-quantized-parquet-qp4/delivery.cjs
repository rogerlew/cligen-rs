const fs = require("node:fs");
const {createHash} = require("node:crypto");
const assert = require("node:assert/strict");
const {join} = require("node:path");
const expected = require("../20261231-quantized-parquet-qp3/artifacts/release.json");
const hash = b => createHash("sha256").update(b).digest("hex");
const [original, delivery] = process.argv.slice(2);
const read = (root,name) => fs.readFileSync(join(root,name));
const catalog = read(delivery,"catalog.json");
assert.equal(hash(catalog),expected.release_id);
assert(catalog.equals(read(original,"catalog.json")));
const entries = JSON.parse(catalog).stations;
assert.deepEqual(fs.readdirSync(delivery).sort(),["catalog.json","stations"]);
assert.deepEqual(fs.readdirSync(join(delivery,"stations")).map(p=>"stations/"+p).sort(),entries.map(s=>s.path).sort());
let bytes = catalog.length;
for (const s of entries) {
  assert(fs.lstatSync(join(delivery,s.path)).isFile());
  const data = read(delivery,s.path);
  assert.equal(s.bytes,data.length);
  assert.equal(s.sha256,hash(data));
  assert(data.equals(read(original,s.path)));
  bytes += data.length;
}
assert.equal(bytes,expected.distribution_bytes);
assert.equal(entries.length,expected.identical_station_files);
console.log(JSON.stringify({release_id:expected.release_id,station_files:entries.length,distribution_bytes:bytes},null,2));
