// Exercise the final offline build against native rows and downloaded Parquet.
const { chromium } = require("playwright");
const { pathToFileURL, fileURLToPath } = require("node:url");
const path = require("node:path");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const pk = path.resolve(__dirname, "../../docs/work-packages");
const raw = path.join(pk, "20261231-station-explorer-e2/raw");
const site = path.join(pk, "20261231-station-explorer-refresh/raw/site");
const base = pathToFileURL(path.join(site, "index.html")).href;
const store = path.join(pk, "20261230-cligen-build-b5/raw/build");
const duck =
  process.env.DUCKDB ||
  path.join(pk, "20261226-ghcn/raw/hourly/national/bin/duckdb");
const src = JSON.parse(fs.readFileSync(path.join(store, "current.json")));
const cases = [
  ["2170:NV:SNTL", "2024-07-14", 0, "rain", /Daily report · Missing/],
  ["2170:NV:SNTL", "2024-07-15", 12, "rain", /Daily report · Missing/],
  ["2170:NV:SNTL", "2018-04-06", 17, "rain", /Reduced to match total/],
  ["719:OR:SNTL", "2022-04-02", 3, "rain", /Daily pulse rejected/],
  ["1000:OR:SNTL", "2005-03-02", 5, "temp", /Review flag/],
  ["USW00000209", "2014-06-30", 17, "rain", /Outside station record/],
  ["USW00000209", "2025-11-01", 9, "rain", /Outside station record/],
  ["USW00000209", "2014-08-24", 13, "wind", /Raw direction160°/],
  ["USW00000209", "2017-01-14", 12, "rh", /100 %/],
  ["USW00094075", "2024-02-29", 12, "rh", /19:00 UTC/],
  ["USW00063831", "2002-11-03", 23, "solar", /Supplemental/],
  ["USW00063831", "2002-11-04", 0, "solar", /Direct report/],
  ["USW00003810", "2019-12-14", 4, "rain", /Revised report/],
  ["USW00023234", "1996-10-18", 8, "rain", /Recovered report/],
  ["USW00012849", "2023-04-12", 12, "rain", /weak timing evidence/],
];
const sqlFile = (f) => "'" + f.replaceAll("'", "''") + "'";
const fields = [
  "temp_c",
  "rh_pct",
  "dew_c",
  "precip_mm",
  "wind_ms",
  "solar_j_m2",
  "wind_deg",
];
const rawFields = fields.map((f) => "obs_" + f);
const masks = ["fill_mask", "outside_mask", "review_mask"];
const grades = [
  "temp_grade",
  "rh_grade",
  "dew_grade",
  "rain_grade",
  "speed_grade",
  "solar_grade",
  "bearing_grade",
];
function compare(day, network, station, file) {
  const isSn = network === "SNOTEL";
  const source = path.join(
    store,
    "releases",
    src[network.toLowerCase()].release_id,
    "climate.duckdb",
  );
  const columns = [
    ...fields,
    ...rawFields,
    ...masks,
    ...(isSn ? [...grades, "rain_method"] : ["rain_ingest", "rain_control"]),
  ].join(",");
  const query = `CREATE TEMP TABLE native AS SELECT
  epoch(utc_start)::BIGINT//3600 AS utc_hour, hour(utc_start+offset_hours*interval 1 hour) AS h, ${columns}
  FROM hourly JOIN stations USING(station) WHERE station='${station}' AND local_date='${day.date}';
  SELECT * FROM native WHERE (SELECT count(*) FROM (
    (SELECT utc_hour,${columns} FROM native EXCEPT ALL SELECT utc_hour,${columns} FROM ${sqlFile(file)})
  ))=0 ORDER BY h;`;
  const rows = JSON.parse(
    execFileSync(
      duck,
      ["-bail", "-readonly", "-init", "/dev/null", "-json", source, query],
      { encoding: "utf8" },
    ),
  );
  assert.equal(rows.length, day.hours.filter(Boolean).length);
  for (const row of rows) {
    const h = day.hours[row.h];
    const pick = (keys) => keys.map((k) => row[k]);
    assert.deepEqual(h.values, pick(fields));
    assert.deepEqual(h.raw, pick(rawFields));
    assert.deepEqual([h.fill, h.outside, h.review], pick(masks));
    assert.deepEqual(
      h.grades,
      grades.map((k) => row[k] ?? 0),
    );
    assert.deepEqual(
      [h.ingest, h.control, h.method],
      [row.rain_ingest ?? 0, row.rain_control ?? 0, row.rain_method ?? null],
    );
  }
  return rows.length;
}
async function test(browser, mobile) {
  const width = mobile ? 390 : 1440;
  const page = await browser.newPage({
    viewport: { width, height: mobile ? 844 : 1000 },
    isMobile: mobile,
    hasTouch: mobile,
  });
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route(/^https?:/, (route) => {
    errors.push(route.request().url());
    return route.abort();
  });
  const at = (s) => page.locator(s);
  const screenshot = (label) =>
    page.screenshot({
      path: path.join(
        raw,
        (mobile ? "mobile" : "desktop") + "-" + label + ".png",
      ),
      fullPage: true,
    });
  let checked = 0;
  for (const [station, date, hour, variable, pattern] of cases) {
    const network = station.includes(":") ? "SNOTEL" : "GHCN";
    const params = new URLSearchParams({
      release: "ghcn-v4-snotel-v3",
      station,
      network,
      tab: "record",
      date,
      hour,
      variable,
    });
    await page.goto(base + "?" + params);
    await at("#recordDetails h2")
      .waitFor({ timeout: 6000 })
      .catch(async (e) => {
        console.log((await at("body").innerText()).slice(-520));
        throw e;
      });
    assert.match(
      (await at("#recordDetails").textContent()) +
        (await at("#recordControl").textContent()),
      pattern,
    );
    assert.equal(await at("#recordTable tbody tr").count(), 24);
    const ticks = await at('#recordPlot svg text[x="62"]').allTextContents();
    assert.equal(new Set(ticks).size, 5);
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    const url = new URL(await at("#recordDownload").getAttribute("href"), base);
    for (const a of ["#dailyDownload", ".record-files a:last-child"])
      assert(
        fs.existsSync(
          fileURLToPath(new URL(await at(a).getAttribute("href"), base)),
        ),
      );
    if (!mobile) {
      const day = await page.evaluate(
        async ([n, s, d]) =>
          (
            await window.stationRecords.year(n, s, Number(d.slice(0, 4)))
          ).days.find((x) => x.date === d),
        [network, station, date],
      );
      checked += compare(day, network, station, fileURLToPath(url));
    }
    if (date === "2018-04-06" || date === "2005-03-02") await screenshot(date);
  }
  await at("#recordTab0").click();
  for (const p of ["2024", "2024-02", "2024-02-29"]) {
    const button = at(
      `#recordCalendar button[data-variable="temp"][data-period="${p}"]`,
    );
    await button.press("Enter");
  }
  await at("#recordDetails h2").filter({ hasText: "2024-02-29" }).waitFor();
  await at("#recordHour").selectOption("22");
  await at("#recordShare").selectOption("4");
  await page.reload();
  await at("#recordDetails h2").filter({ hasText: "22:00" }).waitFor();
  assert.equal(await at("#recordShare").inputValue(), "4");
  await screenshot("leap");
  await page.goto(
    base +
      "?release=ghcn-v4-snotel-v3&network=GHCN&station=USW00093205&field=wet_mm&month=7",
  );
  await at("#validation")
    .filter({ hasText: "Statistic unavailable" })
    .waitFor();
  assert.deepEqual(errors, []);
  console.log(
    width,
    "PASS",
    cases.length,
    "cases, keyboard drill-down, reload, undefined sample",
    checked,
    "source and download rows compared",
  );
  await page.close();
}
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    await test(browser, false);
    await test(browser, true);
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
