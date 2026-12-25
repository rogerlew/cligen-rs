// Read the trusted notebook build. Check both periods against the B3.11 evidence.
const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const root = process.argv[2];
const app = fs
  .readFileSync(root + "/app.js", "utf8")
  .split('window.addEventListener("hashchange"')[0];
const { cellGrade, stationAgreement } = vm.runInNewContext(
  app + "\n({cellGrade,stationAgreement})",
  {
    document: { querySelector: () => ({}) },
    location: { hash: "" },
  },
);
const { stations } = JSON.parse(fs.readFileSync(root + "/catalog.json"));
assert.equal(stations.length, 2765);
const report = {};
for (const period of ["current", "baseline"]) {
  const evidence = new Map(
    fs
      .readFileSync(
        __dirname + "/../../20261224-us-2027-b311/artifacts/" + period + ".csv",
        "utf8",
      )
      .trim()
      .split(/\r?\n/)
      .slice(1)
      .map((line) => line.split(",")),
  );
  const totals = () => ({ A: 0, B: 0, C: 0, D: 0, S: 0, E: 0, U: 0 });
  const station = totals(),
    cell = totals();
  for (const record of stations) {
    const info = record[period];
    const raw = evidence.get(record.key);
    assert.equal(info.bands, raw);
    const counts = totals();
    for (let i = 0; i < 144; i++) {
      const grade = "ABCDSEU"["NMWVSEU".indexOf(raw ? raw[i] : "U")];
      assert.ok(grade);
      assert.equal(cellGrade(info, i), grade);
      counts[grade]++;
      cell[grade]++;
    }
    const { A, B, C, D, S, E } = counts;
    const share = (A + B) / (A + B + C + D);
    const expected = Number.isNaN(share)
      ? S
        ? "S"
        : E
          ? "E"
          : "U"
      : share >= 0.7
        ? "A"
        : share >= 0.6
          ? "B"
          : share >= 0.5
            ? "C"
            : "D";
    assert.equal(stationAgreement(info).grade, expected);
    assert.equal(stationAgreement({ bands: raw }).grade, expected);
    station[expected]++;
  }
  report[period] = { station, cell };
}
console.log(JSON.stringify(report, null, 2));
