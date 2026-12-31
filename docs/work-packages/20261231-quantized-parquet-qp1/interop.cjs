// Independent bounded-linear reader for the SQL projections of four stations.
const fs = require("node:fs"),
  assert = require("node:assert/strict"),
  readline = require("node:readline");
const lines = (path) =>
  readline
    .createInterface({ input: fs.createReadStream(path) })
    [Symbol.asyncIterator]();
const mask = (x) => x.reduce((m, v, h) => m + (v > 0 ? 2 ** h : 0), 0);
const peak = (x) => mask(x.map((v) => v > 0 && v === Math.max(...x)));
const sum = (x) => x.reduce((s, v) => s + v, 0);
const limits = [0.1, 0.2, 0.1, 0.05, 0.1, 18000, 0.704];
function decode(row) {
  const [lo, hi, dl, dh, wind] = row.refs.map(Math.fround);
  const pivot =
    lo === 0
      ? 0
      : hi === 0
        ? 255
        : Math.max(1, Math.min(254, Math.round((-lo * 255) / (hi - lo))));
  const bytes = row.codes.map((c) => Buffer.from(c, "hex"));
  const over = Buffer.from(row.exact_hex, "hex");
  const tag = over[0] || 0;
  let next = 1;
  const x = bytes.map((b) => Array.from(b));
  for (let k = 0; k < 7; k++) {
    const total = sum(bytes[k]);
    for (let h = 0; h < 24; h++) {
      const v = bytes[k][h];
      if ((tag >> k) & 1) {
        x[k][h] = over.readDoubleLE(next);
        next += 8;
        assert.equal(v, 0);
        continue;
      }
      if (!(((k === 6 ? row.direction_hours : row.valid_hours) >> h) & 1)) {
        assert.equal(v, 0);
        x[k][h] = null;
        continue;
      }
      const t = x[0][h];
      switch (k) {
        case 0:
          x[k][h] =
            lo > 0 || hi < 0 || lo === hi
              ? lo + ((hi - lo) * v) / 255
              : v === pivot
                ? 0
                : v < pivot
                  ? (lo * (pivot - v)) / pivot
                  : (hi * (v - pivot)) / (255 - pivot);
          break;
        case 1:
          x[k][h] = (100 * v) / 255;
          break;
        case 2: {
          const a = Math.min(dl, t),
            b = Math.min(dh, t);
          x[k][h] = Math.min(b, a + ((b - a) * v) / 255);
          break;
        }
        case 3:
        case 5:
          x[k][h] = total
            ? ((k === 3 ? row.precip_total_mm : row.solar_mj_m2 * 1e6) * v) /
              total
            : 0;
          break;
        case 4:
          x[k][h] = (wind * v) / 255;
          break;
        case 6:
          x[k][h] = (360 * v) / 256;
          break;
      }
    }
  }
  assert.equal(over.length, tag ? next : 0);
  assert.equal(mask(x[3]), row.wet_hours);
  assert.equal(mask(x[5]), row.lit_hours);
  assert(Math.abs(sum(x[3]) - row.precip_total_mm) <= 1e-9);
  assert(Math.abs(sum(x[5]) / 1e6 - row.solar_mj_m2) <= 1e-9);
  return { x, tag };
}
module.exports = { decode };
if (require.main === module) (async () => {
  const native = lines("native.jsonl"),
    counts = new Map();
  for await (const line of lines("packed.jsonl")) {
    const row = JSON.parse(line),
      src = JSON.parse((await native.next()).value);
    assert.equal(row.date, src.date);
    assert.equal(row.station, src.station);
    const { x, tag } = decode(row);
    const c = counts.get(row.station) || [0, 0, 0, 0, 0, 0];
    counts.set(row.station, c);
    c[0]++;
    c[1] += src.hourly.length;
    c[2] += Boolean(tag);
    c[3] += src.hourly.length < 24;
    c[4] += row.date.endsWith("02-29");
    const rain = Array(24).fill(0);
    let i = 0;
    for (let h = 0; h < 24; h++) {
      if (!((row.valid_hours >> h) & 1)) continue;
      const a = src.hourly[i++];
      rain[h] = a[3];
      assert.equal(
        Math.sign(a[0]) === 0 ? 0 : Math.sign(a[0]),
        Math.sign(x[0][h]) || 0,
      );
      if (a[2] > a[0]) {
        assert.equal(tag & 5, 5);
        c[5]++;
      } else assert(x[2][h] <= x[0][h]);
      for (let k = 0; k < 7; k++) {
        if (a[k] === null) {
          assert.equal(x[k][h], null);
          continue;
        }
        const e = Math.abs(a[k] - x[k][h]);
        assert((k === 6 ? Math.min(e, 360 - e) : e) <= limits[k]);
        if ((tag >> k) & 1) assert.equal(e, 0);
        if (k >= 3 && k <= 5) assert.equal(a[k] > 0, x[k][h] > 0);
      }
    }
    assert.equal(i, src.hourly.length);
    assert.equal(peak(x[3]), peak(rain));
  }
  assert((await native.next()).done);
  assert.equal(counts.size, 4);
  console.log(
    "station,days,hours,exact_days,partial_days,leap_days,source_conflicts",
  );
  for (const [station, c] of counts) console.log([station, ...c].join(","));
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
