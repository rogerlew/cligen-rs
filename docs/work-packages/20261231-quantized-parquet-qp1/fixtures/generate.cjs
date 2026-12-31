// Synthetic conformance examples. Codes and tags are assigned by hand,
// independently of the Rust encoder. Rebuild with Node, no station archives.
"use strict";
const assert = require("node:assert/strict");
const full = 0xffffff;
const values = (f) =>
  Array.from({ length: 24 }, (_, i) => (typeof f === "function" ? f(i) : f));
const none = values(0);
const mask = (a) => a.reduce((m, v, i) => m + (v > 0 ? 2 ** i : 0), 0);
const sum = (a) => a.reduce((t, v) => t + v, 0);
function example(id, network, date, offset, valid, x, q, tag, temperature) {
  const use = (h) => Boolean(valid & (1 << h));
  const active = (a) => a.filter((_, h) => use(h));
  const [t, r, d, p, w, s, b] = x;
  const range = (a) => [Math.min(...active(a)), Math.max(...active(a))];
  const stats = [
    ...range(t),
    ...range(r),
    ...range(d),
    sum(active(w)) / active(w).length,
    range(w)[1],
  ].map(Math.fround);
  const totals = [sum(p), sum(s) / 1e6];
  const present = mask(b.map((v, h) => use(h) && v !== null));
  const exact = tag ? [Buffer.from([tag])] : [];
  for (let k = 0; k < 7; k++)
    if (tag & (1 << k)) {
      assert.deepEqual(q[k], none);
      const bytes = Buffer.alloc(192);
      x[k].forEach((v, i) => bytes.writeDoubleLE(v, 8 * i));
      exact.push(bytes);
    }
  const decoded = q.map((a, k) =>
    a.map((code, h) => {
      if (!use(h) || (k === 6 && b[h] === null)) return null;
      if (tag & (1 << k)) return x[k][h];
      switch (k) {
        case 0:
          return temperature[h];
        case 1:
          return (100 * code) / 255;
        case 2: {
          const low = Math.min(temperature[h], stats[4]),
            high = Math.min(temperature[h], stats[5]);
          return low + ((high - low) * code) / 255;
        }
        case 3:
        case 5:
          return sum(a)
            ? ((k === 3 ? totals[0] : totals[1] * 1e6) * code) / sum(a)
            : 0;
        case 4:
          return (stats[7] * code) / 255;
        case 6:
          return (360 * code) / 256;
      }
    }),
  );
  return {
    id,
    network,
    date,
    offset,
    first_utc: new Date(
      Date.parse(date) + 3600000 * (values(use).indexOf(true) - offset),
    ).toISOString(),
    input: x,
    stats,
    totals,
    masks: [valid, mask(p), mask(s), present],
    q8: q.map((v) => Buffer.from(v).toString("hex")),
    exact_hours: Buffer.concat(exact).toString("hex"),
    decoded,
  };
}
const t = values((h) => [-2, 0, 2][h % 3]);
const wind = values((h) => (h === 0 ? 0 : 4));
const p = values((h) => ({ 9: 1, 10: 2, 13: 4 })[h] ?? 0);
const daylight = values((h) => (h === 12 ? 1000000 : 0));
const ends = values((h) => (h >= 22 ? -1 : 0));
const around = values((h) => [-2, -0.0001, 0, 0.0001, 2][h % 5]);
const rows = [
  example(
    "leap",
    "GHCN",
    "2024-02-29",
    -7,
    full,
    [
      t,
      values(100),
      t,
      p,
      wind,
      daylight,
      values((h) => (h === 0 ? null : h === 1 ? 360 : 90)),
    ],
    [
      values((h) => [0, 128, 255][h % 3]),
      values(255),
      values((h) => (h % 3 === 0 ? 0 : 255)),
      values((h) => ({ 9: 64, 10: 128, 13: 255 })[h] ?? 0),
      values((h) => (h === 0 ? 0 : 255)),
      values((h) => (h === 12 ? 255 : 0)),
      values((h) => (h < 2 ? 0 : 64)),
    ],
    0,
    t,
  ),
  example(
    "partial",
    "SNOTEL",
    "2019-12-31",
    -8,
    0xc00000,
    [
      ends,
      values((h) => (h >= 22 ? 100 : 0)),
      ends,
      none,
      none,
      none,
      values(null),
    ],
    [none, values((h) => (h >= 22 ? 255 : 0)), none, none, none, none, none],
    0,
    ends,
  ),
  example(
    "zero-and-near-tie",
    "GHCN",
    "2025-01-01",
    -5,
    full,
    [
      around,
      values(50),
      values(-3),
      values((h) => [1, 0.9998][h] ?? 0),
      none,
      none,
      values(null),
    ],
    [
      values((h) => [0, 127, 128, 129, 255][h % 5]),
      values(128),
      none,
      none,
      none,
      none,
      none,
    ],
    8,
    values((h) => [-2, -2 / 128, 0, 2 / 127, 2][h % 5]),
  ),
  example(
    "source-conflict-and-traces",
    "SNOTEL",
    "2022-06-01",
    -8,
    full,
    [
      none,
      values(100),
      values((h) => (h === 3 ? 0.1 : 0)),
      values((h) => (h === 0 ? 55 : 0.00001)),
      values((h) => (h === 0 ? 60 : 0.001)),
      values((h) => (h === 12 ? 5000000 : 1)),
      values(180),
    ],
    [none, values(255), none, none, none, none, values(128)],
    61,
    none,
  ),
  example(
    "positive-range",
    "GHCN",
    "2020-03-01",
    -6,
    full,
    [
      values((h) => (h === 1 ? 14 : 10)),
      values(80),
      values((h) => (h === 1 ? 12 : 9)),
      none,
      none,
      none,
      values(null),
    ],
    [
      values((h) => (h === 1 ? 255 : 0)),
      values(204),
      values((h) => (h === 1 ? 255 : 0)),
      none,
      none,
      none,
      none,
    ],
    0,
    values((h) => (h === 1 ? 14 : 10)),
  ),
];
process.stdout.write(
  JSON.stringify(rows, null, 2).replace(
    /\[\s*([-0-9.null,\s]+?)\s*\]/g,
    (_, a) => "[" + a.replace(/\s/g, "") + "]",
  ) + "\n",
);
