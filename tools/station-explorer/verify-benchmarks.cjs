// Check the rendered notebook against public aggregates only.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { createHash } = require("node:crypto");
const path = require("node:path");
const root = path.resolve(__dirname, "../../docs/work-packages");
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");
const fixed = (n) => Number(n).toFixed(3);
const count = (n) => Number(n).toLocaleString("en-US");

function ghcn(name, file, method, run) {
  const dir = "20261228-" + name + "-comparison/artifacts/";
  const native = JSON.parse(read(dir + file + ".json"));
  const other = JSON.parse(read(dir + "receipts/" + run + ".json"));
  assert.equal(other.status, "ok");
  assert.equal(other.method, method);
  assert.equal(native.sites, other.sites);
  assert.equal(native.days, other.days);
  return { native, other, seconds: fixed(other.elapsed_ms / 1000) };
}

// Each timing must cover the same sites and station-days as its accuracy row.
const timingBytes = read(
  "20261231-matched-native-timings/artifacts/timing.json",
);
assert.equal(
  createHash("sha256").update(timingBytes).digest("hex"),
  "f6973fb3cac17c9b0d40a4ec3cf05423d9fb5091c52cd6be6a91cb9f814bd9a1",
);
const matched = JSON.parse(timingBytes);
assert.equal(matched.batches.length, 7);
assert.equal(matched.machine, "Apple M4");
function nativeTime(name, sample, workers) {
  const b = matched.batches.find((row) => row.batch === name);
  assert.deepEqual(
    [b.sites, b.days, b.workers],
    [sample.sites, sample.days, workers],
  );
  assert(b.max_delta >= 0 && b.max_delta <= 1e-9);
  assert.equal(b.trials_ms.length, 5);
  assert(
    [b.warmup_ms, ...b.trials_ms].every((ms) => Number.isFinite(ms) && ms > 0),
  );
  assert.equal(b.median_ms, b.trials_ms.toSorted((a, b) => a - b)[2]);
  return fixed(b.median_ms / 1000);
}

// These four numeric summaries have simple unquoted fields.
function snotel(file, prefix, models) {
  const [header, ...lines] = read("20261229-snotel-" + file)
    .trim()
    .split("\n");
  const fields = header.split(",");
  const scores = models.map((model) => {
    const matches = lines.filter((line) =>
      line.startsWith(prefix + model + ","),
    );
    assert.equal(matches.length, 1);
    const cells = matches[0].split(",");
    assert.equal(cells.length, fields.length);
    return Object.fromEntries(fields.map((field, i) => [field, cells[i]]));
  });
  for (const field of ["sites", "days", "hours"])
    assert(scores.every((s) => s[field] === scores[0][field]));
  return scores;
}

// Pin the development sample, accepted daily results and batch
// measurements independently of the validation and GHCN comparisons.
async function development(page, data) {
  function evidence(file, sha) {
    const bytes = read("20261231-snotel-daily-benchmarks/artifacts/" + file);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), sha);
    return bytes;
  }
  const coverage = evidence(
    "coverage.csv",
    "97ed05f1ee05147074bf4d810f1101ef6fdff9ce3f7e9fd7b31dec6038c67aee",
  );
  const timing = JSON.parse(
    evidence(
      "timing.json",
      "cdfeae92af926226bc85ac5a3e05c7e080a23c136bd2e33e9865e886c8abe807",
    ),
  );
  const scoring = JSON.parse(
    evidence(
      "scoring.json",
      "b61cd40253a1e69a527e7f22eac7bfcee4a9f1f5e59f168d6f0b173778f055ff",
    ),
  );
  const samples = new Map(
    coverage
      .trim()
      .split("\n")
      .slice(1)
      .map((line) => {
        const [panel, sites, days, , first, last] = line.split(",");
        return [panel, [first + " to " + last, count(sites), count(days)]];
      }),
  );
  assert.deepEqual(
    timing.batches.map((b) => b.panel),
    ["temperature", "wind", "solar"],
  );
  assert.deepEqual(
    data["daily-times"],
    timing.batches.map((b) => {
      assert.equal(b.trials_ms.length, 5);
      assert.equal(b.median_ms, b.trials_ms.toSorted((a, b) => a - b)[2]);
      return [count(b.stations), fixed(b.median_ms / 1000)];
    }),
  );
  const labels = async (id) =>
    (await page.locator(id + " tbody th").allTextContents()).map((s) =>
      s.replace(/\s+/g, " ").trim(),
    );
  assert.deepEqual(await labels("#daily-times"), [
    "Temperature through S8",
    "Wind · N0–N4",
    "Solar · L0–L5",
  ]);
  const scope = (await page.locator("#snotel").innerText()).replace(
    /\s+/g,
    " ",
  );
  assert.equal(
    await page.locator("#snotel h2#development").innerText(),
    "SNOTEL · comparison with WEPPCLIFF-Python",
  );
  assert.doesNotMatch(scope, /2022–2025/);
  const { mae, times } = JSON.parse(
    evidence(
      "matched.json",
      "61180e96e6471fa89d41bb766e2bf6b43ef8fb86b856e0f54e44a82c2e125c74",
    ),
  );
  const header = async (id) =>
    page.locator("#" + id + " thead th").allInnerTexts();
  assert.deepEqual(
    await header("snotel-temperature"),
    await header("temperature"),
  );
  assert.deepEqual(await labels("#snotel-temperature"), ["Minimum", "Maximum"]);
  const dailyHeader = [
    "Daily MAE",
    "Sites",
    "Days",
    "cligen-rs",
    "MICE",
    "PHIGI",
  ];
  assert.deepEqual(await header("subsets"), dailyHeader);
  assert.deepEqual(await header("daily-errors"), dailyHeader);
  const failedSolar = evidence(
    "attempts.csv",
    "794dcdbb31c8291df1cfc0e7c0476f0326db2a43857a84ccb96632e7fb17a254",
  )
    .trim()
    .split("\n")
    .map((line) => line.split(","))
    .filter(([, panel, , method]) => panel === "solar" && method === "PHIGI");
  assert.deepEqual(
    failedSolar.map((r) => r[2]),
    ["0", "1", "2", "3", "4", "5", "6", "7"],
  );
  assert(failedSolar.every((r) => r[6] === "input_invalid"));
  function failure(panel, method) {
    assert.equal(panel, "solar");
    assert.equal(method, "PHIGI");
    return "F";
  }
  assert.deepEqual(await labels("#daily-errors"), [
    "Solar energy (MJ/m²) · diagnostic",
    "Wind speed (m/s)",
  ]);
  assert.deepEqual(await header("external-times"), await header("batches"));
  assert.deepEqual(await labels("#external-times"), [
    "Temperature",
    "Solar energy",
    "Wind speed",
  ]);
  assert.equal(mae.length, 4);
  assert.equal(times.length, 5);
  const methods = ["MICE", "PHIGI"];
  function row(field) {
    const r = mae.find((r) => r.field === field);
    assert.equal(r.cohort, 0);
    const [dates, sites, days] = samples.get(r.panel);
    assert.deepEqual(
      [r.first_date + " to " + r.last_date, count(r.sites), count(r.days)],
      [dates, sites, days],
    );
    assert(scope.includes(dates));
    const scores = [
      fixed(r.mae),
      ...methods.map((method) =>
        r[method] == null ? failure(r.panel, method) : fixed(r[method]),
      ),
    ];
    if (r.panel === "temperature") {
      assert(scope.includes(days + " days at " + sites + " stations"));
      return scores;
    }
    return [sites, days, ...scores];
  }
  assert.deepEqual(data["snotel-temperature"], [row("tmin_c"), row("tmax_c")]);
  assert.deepEqual(data["daily-errors"], [row("solar_mj"), row("wind_ms")]);
  assert.deepEqual(
    data["external-times"],
    ["temperature", "solar", "wind"].map((panel) => {
      const [, sites] = samples.get(panel);
      return [
        sites,
        nativeTime(
          panel,
          mae.find((r) => r.panel === panel),
          4,
        ),
        ...methods.map((method) => {
          const matches = times.filter(
            (t) => t.panel === panel && t.method === method,
          );
          for (const metric of mae.filter((r) => r.panel === panel)) {
            assert.equal(matches.length, Number(metric[method] != null));
          }
          if (!matches.length) return failure(panel, method);
          const [batch] = matches;
          assert.equal(batch.cohort, 0);
          assert.equal(count(batch.sites), sites);
          return fixed(batch.ms / 1000);
        }),
      ];
    }),
  );
  const reference = JSON.parse(
    evidence(
      "zero.json",
      "4ba5ca3c75136f0b79ce333b672b6acc169aadf1d0344a4e5d8a0a230513b729",
    ),
  ).find((r) => r.panel === "solar");
  const solar = mae.find((r) => r.field === "solar_mj" && !r.cohort);
  assert.equal(solar.MICE, reference.mae);
  assert(
    scope.includes(count(reference.zero_days) + " of " + count(reference.days)),
  );
  const performance = (await page.locator("#performance").innerText()).replace(
    /\s+/g,
    " ",
  );
  assert(
    performance.includes(
      "Scoring the three panels together took " +
        fixed(scoring.elapsed_ms / 1000) +
        " seconds",
    ),
  );
  assert(performance.includes(timing.machine));
}

module.exports = async function verifyBenchmarks(page) {
  const sections = await page
    .locator("main article")
    .evaluateAll((nodes) => nodes.map((n) => "#" + n.id));
  assert.deepEqual(sections.slice(0, 4), [
    "#methods",
    "#ghcn",
    "#snotel",
    "#snotel-validation",
  ]);
  assert.deepEqual(
    await page
      .locator("#contents a")
      .evaluateAll((links) => links.map((a) => a.hash)),
    sections,
  );
  assert.equal(await page.locator("#methods h2").innerText(), "Methods");
  assert.deepEqual(await page.locator("#methods li strong").allInnerTexts(), [
    "MICE",
    "PHIGI",
  ]);
  const setup = await page.locator("#methods").innerText();
  assert.match(setup, /WEPPCLIFF-Python 2\.1\.1/);
  assert.match(setup, /Each station-day counted equally/);
  for (const network of ["#ghcn", "#snotel"]) {
    assert.doesNotMatch(
      await page.locator(network).innerText(),
      /WEPPCLIFF-Python 2\.1\.1|What the comparison measures/,
    );
  }
  assert.match(await page.locator("#ghcn").innerText(), /2019–2021/);
  const data = await page
    .locator("main table")
    .evaluateAll((tables) =>
      Object.fromEntries(
        tables.map((t) => [
          t.id,
          Array.from(t.tBodies[0].rows, (r) =>
            Array.from(r.querySelectorAll("td"), (c) => c.textContent.trim()),
          ),
        ]),
      ),
    );
  assert(
    await page
      .locator("main .scroll")
      .evaluateAll((items) =>
        items.every((item) => item.scrollWidth <= item.clientWidth),
      ),
  );
  await development(page, data);
  const mice = ghcn(
    "thermo",
    "native",
    "MICE",
    "ceb967ab-07a0-421d-aa0f-0c8b68fd3d70",
  );
  const phigi = ghcn(
    "thermo",
    "native",
    "PHIGI",
    "e4bebc00-d672-4818-82cc-decf7761ecc8",
  );
  const solar = ghcn(
    "solar",
    "other",
    "MICE",
    "1fabbb93-3653-4c22-ae6b-8638db0c9de6",
  );
  const dense = ghcn(
    "wind",
    "dense",
    "MICE",
    "d6f3d159-621f-4199-a5c4-69b99be58c29",
  );
  const sparse = ghcn(
    "wind",
    "sparse",
    "MICE",
    "188e3356-a296-4393-b2f9-533cf5e81ca0",
  );
  const sample = (s) =>
    count(s.days) + " days at " + count(s.sites) + " stations";
  assert(
    (await page.locator("#ghcn").textContent()).includes(sample(mice.native)),
  );
  assert.deepEqual(
    data.temperature,
    ["tmin_c", "tmax_c", "td_c"].map((field) =>
      [mice.native, mice.other, phigi.other].map((s) => fixed(s[field].mae)),
    ),
  );
  assert.deepEqual(
    data.subsets,
    [solar, dense, sparse].map(({ native, other }) => {
      const field = native.solar_mj ? "solar_mj" : "wind_ms";
      return [
        count(native.sites),
        count(native.days),
        fixed(native[field].mae),
        fixed(other[field].mae),
        "F",
      ];
    }),
  );
  assert.deepEqual(data.batches, [
    [
      count(mice.native.sites),
      nativeTime("air", mice.native, 10),
      mice.seconds,
      phigi.seconds,
    ],
    [
      count(solar.native.sites),
      nativeTime("sun", solar.native, 7),
      solar.seconds,
      "F",
    ],
    ...[dense, sparse].map((g, i) => [
      count(g.native.sites),
      nativeTime(["dense", "sparse"][i], g.native, 10),
      g.seconds,
      "F",
    ]),
  ]);

  // Every failure marker needs an immediately adjacent explanation.
  const marked = await page.locator("main table").evaluateAll((tables) =>
    tables
      .filter((table) =>
        Array.from(table.querySelectorAll("td")).some(
          (cell) => cell.textContent.trim() === "F",
        ),
      )
      .map((table) => {
        const note = table.parentElement.nextElementSibling;
        return [
          table.id,
          table.getAttribute("aria-describedby"),
          note.id,
          note.innerText.replace(/\s+/g, " "),
        ];
      }),
  );
  assert.deepEqual(
    marked.map((row) => row[0]),
    ["subsets", "daily-errors", "batches", "external-times"],
  );
  for (const [id, description, noteId, text] of marked) {
    assert.equal(description, id + "-failure");
    assert.equal(description, noteId);
    assert.match(
      text,
      id === "subsets" || id === "batches"
        ? /^F - PHIGI failed the synthetic checks for solar energy .*wind speed/
        : /^F - PHIGI failed the solar agreement check .*all seven groups/,
    );
  }

  // Keep the earlier, wider workloads separate from the matched timings.
  assert.deepEqual(
    data.native.map((row) => row[1]),
    [
      "0.938",
      "1.817",
      "1.865",
      "1.136",
      "3.78 + 2.09",
      "≈1.46",
      "0.84",
      "0.84 + 1.06",
    ],
  );

  const temp = snotel("s8-validation/artifacts/extrema.csv", "new_joint,3,", [
    "s8",
    "s4",
  ]);
  assert(
    (await page.locator("#snotel-validation").textContent()).includes(
      sample(temp[0]).replace("days", "complete days"),
    ),
  );
  assert.deepEqual(
    data.extrema,
    ["tmin_mae", "tmax_mae"].map((field) => temp.map((s) => fixed(s[field]))),
  );
  const sensor = (rows, metric, unit) => [
    count(rows[0].sites),
    count(rows[0].hours || rows[0].days) + " " + unit,
    ...rows.map((s) => fixed(s[metric])),
  ];
  assert.deepEqual(data.sensors, [
    sensor(
      snotel("humidity-validation/artifacts/primary.csv", "joint,air,", [
        "guarded",
        "r6",
        "r0",
      ]),
      "station_mae",
      "hours",
    ),
    sensor(
      snotel("wind-validation/artifacts/primary.csv", "joint,", [
        "n2",
        "n4",
        "n0",
      ]),
      "station_mae",
      "hours",
    ),
    ...["SRADV", "SWINV"].map((id) =>
      sensor(
        snotel("solar-validation/artifacts/energy.csv", id + ",joint,start,", [
          "l3",
          "l5",
          "l0",
        ]),
        "mae_mj",
        "blocks",
      ),
    ),
  ]);
  assert.deepEqual(
    await page
      .locator('#references a[href^="https:"]')
      .evaluateAll((links) => links.map((a) => a.href)),
    [
      "https://joss.theoj.org/papers/10.21105/joss.02029",
      "https://github.com/ryanpmcg/WEPPCLIFF",
      "https://github.com/ryanpmcg/WEPPCLIFF-Python",
    ],
  );
};
