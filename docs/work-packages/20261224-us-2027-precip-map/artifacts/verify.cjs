// Run against the trusted build and the FSWEPP2 legend recorded in package.md.
const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const [root, legend] = process.argv.slice(2);
const bins = [
  ...fs
    .readFileSync(legend, "utf8")
    .matchAll(/^\| (\d+) - (\d+) \| (#[0-9A-F]+) /gm),
].map(([, low, high, hex]) => [Number(low), Number(high), hex]);
const [, last, color] = fs
  .readFileSync(legend, "utf8")
  .match(/^\| > (\d+) \| (#[0-9A-F]+) /m);
bins.push([Number(last), Infinity, color]);
assert.equal(bins.length, 19);
const catalog = JSON.parse(fs.readFileSync(root + "/catalog.json"));
const code = fs
  .readFileSync(root + "/app.js", "utf8")
  .split('window.addEventListener("hashchange"')[0];
const { stationPrecipitation, seasonalRows, annual, precipColor, noRainData } =
  vm.runInNewContext(
    code +
      "\ndata=catalog;({stationPrecipitation, seasonalRows, annual, precipColor, noRainData})",
    {
      catalog,
      document: { querySelector: () => ({}) },
      location: { hash: "" },
    },
  );
for (const [lo, , hex] of bins) assert.equal(precipColor(lo * 25.4), hex);
for (const period of ["current", "baseline"]) {
  const totals = { complete: 0, retained: 0, unavailable: 0 };
  for (const s of catalog.stations) {
    const final = s[period],
      normals = final.normals;
    const historical =
      s.comparison &&
      JSON.parse(fs.readFileSync(root + "/comparisons/" + s.key + ".json"))
        .historical;
    const values =
      normals && seasonalRows(normals, historical).map((r) => r[0]);
    const shown = stationPrecipitation({ ...s, final, normals });
    if (!values || values.includes(null)) {
      assert.equal(shown.color, noRainData);
      assert.equal(shown.text, "No annual total");
      totals.unavailable++;
      continue;
    }
    const retained = normals.some((r) => r[0] == null);
    const mm = values.reduce((sum, x) => sum + x, 0);
    if (retained) assert.ok(Math.abs(mm - final.filePrecipMm) < 1e-9);
    assert.equal(shown.text, annual(values, 0) + (retained ? " H" : ""));
    assert.equal(
      shown.color,
      bins.find(([lo, high]) => mm / 25.4 >= lo && mm / 25.4 < high)[2],
    );
    totals[retained ? "retained" : "complete"]++;
  }
  console.log(period, totals);
}
