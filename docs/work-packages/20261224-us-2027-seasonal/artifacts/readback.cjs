// Compare the private seasonal display to both verified station downloads.
// Run only against the trusted local review build and pinned extracts.
const vm = require("node:vm");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const root = process.argv[2],
  stage = process.argv[3];
const code = fs
  .readFileSync(root + "/app.js", "utf8")
  .split('window.addEventListener("hashchange"')[0];
const catalog = JSON.parse(fs.readFileSync(root + "/catalog.json"));
const seasonalRows = vm.runInNewContext(code + "\ndata=catalog;seasonalRows", {
  catalog,
  document: { querySelector: () => ({}) },
  location: { hash: "" },
});
for (const [window, version] of [
  ["current", "2027.b6.3"],
  ["baseline", "2027.b6.2"],
]) {
  let retained = [0, 0, 0, 0],
    count = 0;
  for (const s of catalog.stations) {
    const n = s[window].normals;
    if (!n) continue;
    const history = JSON.parse(
      fs.readFileSync(root + "/comparisons/" + s.key + ".json"),
    ).historical;
    const result = seasonalRows(n, history);
    const par = fs
      .readFileSync(stage + "/" + version + "/" + s.key, "latin1")
      .split("\n");
    for (let i = 0; i < 12; i++) {
      const read = (r) =>
        Number(par[r - 1].slice(8 + i * 6, 14 + i * 6).replaceAll(" ", ""));
      const days = [31, 28 + 8 / 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][i];
      const wet = days / (1 + (1 - read(7)) / read(8));
      const values = [
        wet * read(4) * 25.4,
        wet,
        ((read(9) - 32) * 5) / 9,
        ((read(10) - 32) * 5) / 9,
      ];
      for (let k = 0; k < 4; k++) {
        if (n[i][k] === null) retained[k]++;
        else assert.equal(n[i][k], result[i][k]);
        assert.ok(Math.abs(result[i][k] - values[k]) < 0.000051);
        count++;
      }
    }
  }
  assert.equal(count, 2673 * 12 * 4);
  console.log(version, count, retained);
}
