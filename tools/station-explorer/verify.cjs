// Exercise the published site in Chromium with network access blocked.
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
const path = require("node:path");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const raw = path.resolve(
  __dirname,
  "../../docs/work-packages/20261231-station-explorer-refresh/raw",
);
const site = path.join(raw, "site");
const file = pathToFileURL(path.join(site, "index.html")).href;
const near = '[data-id="SNOTEL/663:CO:SNTL"]';
const boulder = '[data-id="GHCN/USW00094075"]';
async function exercise(browser, mobile) {
  const viewport = mobile
    ? { width: 390, height: 844 }
    : { width: 1440, height: 1000 };
  const page = await browser.newPage({
    viewport,
    hasTouch: mobile,
    isMobile: mobile,
  });
  const prefix = mobile ? "mobile" : "desktop";
  const screenshot = (label) =>
    page.screenshot({
      path: path.join(raw, prefix + "-" + label + ".png"),
      fullPage: true,
    });
  const errors = [];
  page.on("pageerror", (e) => {
    errors.push(e.message);
    console.error(e.message);
  });
  const at = (x) => page.locator(x);
  const count = async (n) => {
    assert.equal(await at("#list a.row").count(), Math.min(n, 6));
    assert.equal(await at("#points g").count(), n);
    assert.equal(await at("#count").textContent(), n + " results");
  };
  page.setDefaultTimeout(3000);
  await page.route("http://localhost/**", async (route) => {
    const loc = new URL(route.request().url());
    if (!/^\/(?:profiles\/)?[A-Za-z0-9._-]+$/.test(loc.pathname))
      return route.abort();
    await route.fulfill({ path: path.join(site, loc.pathname) });
  });
  page.on("request", (r) => {
    if (r.url().startsWith("http") && !r.url().startsWith("http://localhost/"))
      errors.push("External request " + r.url());
  });
  await page.goto("http://localhost/index.html");
  await at("#list .row").first().waitFor();
  await count(1729);
  assert.equal(await at('#points path[fill="#8054C7"]').count(), 652);
  assert.equal(await at('#points circle[fill="#21865B"]').count(), 1077);
  assert(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  );
  await screenshot("default");
  // The notebook pages also work without the catalog or a web server.
  const noOverflow = async () =>
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      page.url(),
    );
  const checkLinks = async () => {
    const links = await at("a").evaluateAll((nodes) =>
      nodes.map((a) => a.href),
    );
    for (const href of links) {
      const u = new URL(href);
      if (u.protocol === "https:") continue;
      const name = u.pathname.split("/").pop();
      const pathOnDisk = path.join(site, name);
      assert(fs.existsSync(pathOnDisk), href);
      if (u.hash && name !== "index.html")
        assert(
          fs
            .readFileSync(pathOnDisk, "utf8")
            .includes('id="' + u.hash.slice(1) + '"'),
          href,
        );
    }
  };
  assert.deepEqual(await at("header nav a").allTextContents(), [
    "Stations",
    "Guide",
    "Methods",
    "Benchmarks",
    "About",
  ]);
  await at('nav a[href="guide.htm"]').press("Enter");
  for (const [title, pathName] of [
    ["Guide", "guide.htm"],
    ["Methods", "methods.html"],
    ["Benchmarks", "benchmarks.html"],
    ["About", "about.html"],
  ]) {
    if (title !== "Guide") await at('nav a[href="' + pathName + '"]').click();
    await at("main.notebook").waitFor();
    assert.equal(await at("nav [aria-current]").textContent(), title);
    assert.equal(await at("main h1").count(), 1);
    assert.equal(await at("#data,dialog").count(), 0);
    await noOverflow();
    await checkLinks();
    await page.screenshot({
      path: path.join(raw, prefix + "-" + title.toLowerCase() + ".png"),
    });
    if (title === "Guide") {
      assert.match(await at("#example").textContent(), /7,219/);
      await at("#example a").click();
      await at("#estimate").waitFor();
      assert.equal(await at("#estimate").textContent(), "0.53 mm");
      await checkLinks();
      await page.goBack();
      await at("#observed").waitFor();
    }
    if (title === "Benchmarks") {
      await require("./verify-benchmarks.cjs")(page);
      await at('a[href="#performance"]').click();
      assert.equal(new URL(page.url()).hash, "#performance");
    }
    if (title === "Methods") {
      for (const net of ["ghcn", "snotel"])
        for (const field of ["air", "rain", "moisture", "solar", "wind"])
          assert.equal(await at("#" + net + "-" + field).count(), 1);
      await at('a[href="#models"]').click();
      await at('a[href="#ghcn-wind"]').click();
      assert.equal(new URL(page.url()).hash, "#ghcn-wind");
    }
  }
  await at("nav a").first().click();
  await at("#list a").first().waitFor();

  assert.equal(await at("#page").textContent(), "Page 1 of 289");
  assert(await at("#prev").isDisabled());
  await at("#query").press("Enter");
  await count(1729);
  await at("#next").click();
  await count(1729);
  assert.equal(await at("#page").textContent(), "Page 2 of 289");
  const id = await at("#list a").first().getAttribute("data-id");
  await at("#list a").first().click();
  await at(".station-normals").waitFor();
  await at("#returnMap").click();
  await at("#list a").first().waitFor();
  assert.equal(await at("#page").textContent(), "Page 2 of 289");
  assert.equal(await at("#list [aria-current]").getAttribute("data-id"), id);
  await at("#prev").click();
  await at("#next").click();
  await at("#SNOTEL").uncheck();
  await count(1077);
  assert.equal(await at("#page").textContent(), "Page 1 of 180");
  await at("#GHCN").uncheck();
  await count(0);
  await at("#SNOTEL").check();
  await count(652);
  await at("#coverage").selectOption("rain");
  await count(1);
  assert.match(await at("#list").textContent(), /Porter Canyon/);
  await at("#reset").click();
  await count(1729);
  await at("#state").selectOption("AK");
  assert(
    (await at("#list .row").allTextContents()).every((v) => v.includes(", AK")),
  );
  await at("#state").selectOption("HI");
  assert((await at("#list .row").count()) > 0);
  await at("#state").selectOption("CO");
  await at("#years").selectOption("20");
  await at("#elev").selectOption("alpine");
  const filtered = await at("#list .row").allTextContents();
  assert(filtered.length > 0);
  assert(filtered.every((v) => v.includes(", CO") && /([23]\d) yr/.test(v)));
  await at("#reset").click();
  await at("#query").fill("40.03581, -105.5452");
  assert.equal(
    await at("#list .row").first().getAttribute("data-id"),
    "SNOTEL/663:CO:SNTL",
  );
  const spot = at('[data-key="SNOTEL/663:CO:SNTL"]');
  await spot.scrollIntoViewIfNeeded();
  const box = await spot.boundingBox();
  const tap = [box.x + box.width / 2, box.y + box.height / 2];
  if (mobile) await page.touchscreen.tap(...tap);
  else await page.mouse.click(...tap);
  await at("#picker " + near).waitFor();
  await at("#picker " + boulder).waitFor();
  await screenshot("nearby");
  if (mobile) {
    for (let attempt = 0; attempt < 5; attempt++) {
      await at("#picker button").click();
      await page.touchscreen.tap(...tap);
      await at("#picker " + boulder).waitFor();
    }
  }
  await at("#picker " + boulder).click();
  await at(".station-normals").waitFor();
  assert.match(await at("#profile h1").textContent(), /BOULDER 14 W/);
  await at("#returnMap").click();
  await at("#list a").first().waitFor();
  await at("#plus").click();
  const view = await at("#map").getAttribute("viewBox");
  await page.reload();
  await at("#list a").first().waitFor();
  assert.equal(await at("#map").getAttribute("viewBox"), view);
  assert.equal(await at("#query").inputValue(), "40.03581, -105.5452");
  await at("#list " + near).focus();
  await page.keyboard.press("Enter");
  await at(".station-normals").waitFor();
  assert.match(await at("#profile h1").textContent(), /Niwot/);
  await screenshot("chosen");
  await page.goBack();
  await at("#list a").first().waitFor();
  assert.equal(await at("#map").getAttribute("viewBox"), view);
  await at("#query").fill("663:CO:SNTL");
  await count(1);
  await at("#query").press("Enter");
  await at(".station-normals").waitFor();
  await at("#returnMap").click();
  await at("#list a").first().waitFor();
  await count(1);
  await at("#query").fill("nonsense-query");
  await count(0);
  await at("#reset").click();
  await count(1729);
  await at("#list").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await at(".station-normals").waitFor();
  assert.match(await at("#profile h1").textContent(), /ABERDEEN/);
  assert.deepEqual(await at(".annual strong").allTextContents(), [
    "520.5 mm",
    "98.5 days",
    "13.1 °C",
    "0.7 °C",
  ]);
  assert.match(await at(".station-normals h2").textContent(), /2003–2024/);
  assert.equal(
    await at(".station-normals tbody tr")
      .nth(1)
      .locator("td")
      .first()
      .textContent(),
    "15.9",
  );
  await screenshot("aberdeen");
  await at("#returnMap").click();
  await at("#list a").first().waitFor();
  await at("#query").fill("USW00054933");
  await count(1);
  await at("#points g").click();
  await at(".station-normals").waitFor();
  assert.match(await at("#profile h1").textContent(), /ABERDEEN/);
  await page.goto("http://localhost/index.html?release=bad");
  await at("#pending").filter({ hasText: "Unknown release" }).waitFor();
  await page.goto(
    "http://localhost/index.html?network=SNOTEL&station=2170%3ANV%3ASNTL",
  );
  await at("#pending").filter({ hasText: "Missing release" }).waitFor();
  await page.goto(
    "http://localhost/index.html?release=ghcn-v4-snotel-v3&network=GHCN&station=unknown",
  );
  await at("#pending").filter({ hasText: "Unknown network" }).waitFor();
  await page.goto(file);
  await at("#list .row").first().waitFor();
  await at("#query").fill("Niwot");
  await count(1);
  await at("#list .row").first().click();
  await at(".station-normals").waitFor();
  assert.match(await at("#profile h1").textContent(), /Niwot/);
  assert.equal(await at(".station-normals tbody tr").count(), 12);
  assert.equal(await at(".station-normals .plot:visible").count(), 1);
  assert.equal(await at("#season-panel-0 circle").count(), 12);
  assert.equal(await at("#season-panel-0 rect").count(), 12);
  assert.equal(await at("#chart svg rect").count(), 1);
  assert.equal(await at("#bodyRows button").count(), 252);
  const sources = await at("#seasonal title").allTextContents();
  assert.equal(sources.length, 48);
  assert(sources.every((t) => t.endsWith("SNOTEL 2003–2025")));
  await screenshot("climate");
  await at("#season-tab-1").click();
  assert(await at("#season-panel-1").isVisible());
  await screenshot("temperature");
  await page.keyboard.press("ArrowLeft");
  assert(await at("#season-panel-0").isVisible());
  await at(".hotspots a").nth(6).click();
  assert.equal(await at("#month").inputValue(), "7");
  await at("#parameter").selectOption("wind_ms");
  assert.equal(await at(".sectors tbody tr").count(), 17);
  await at("#returnMap").click();
  await at("#list a").first().waitFor();
  assert.equal(await at("#query").inputValue(), "Niwot");
  await count(1);
  const porter =
    "?release=ghcn-v4-snotel-v3&network=SNOTEL&station=2170%3ANV%3ASNTL&field=daily_precip_mm&month=7";
  await page.goto("http://localhost/index.html" + porter);
  await at("#estimate").waitFor();
  assert.equal(await at("#estimate").textContent(), "0.53 mm");
  assert.match(await at("#inspect").textContent(), /339 of 341/);
  assert.match(await at("#inspect").textContent(), /7,219/);
  assert.equal(await at("#month").inputValue(), "7");
  assert(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  );
  await screenshot("evidence");
  assert.match(await at(".reading").textContent(), /Assembled/);
  for (const [mode, reading, description] of [
    ["observed", "0.58", "Observed baseline"],
    ["share", "88.2", "Unfilled %"],
    ["assembled", "0.53", "July"],
  ]) {
    await at("#mode").selectOption(mode);
    const current = at('#bodyRows [aria-pressed="true"]');
    assert.equal(await current.textContent(), reading);
    assert((await current.getAttribute("aria-label")).startsWith(description));
    assert.equal(await at("#estimate").textContent(), "0.53 mm");
  }
  await at('#inspect a[href="methods.html#snotel-rain"]').click();
  await at("#snotel-rain").waitFor();
  assert.equal(new URL(page.url()).hash, "#snotel-rain");
  await page.goBack();
  await at("#estimate").waitFor();
  await at("#chart [data-line=baseline]").click();
  assert(!(await at("#chart svg g").first().isVisible()));
  await at("#chart [data-line=baseline]").click();
  assert(await at("#chart svg g").first().isVisible());
  assert.match(
    await at("#validation").textContent(),
    /Porter Canyon hourly reconciliation/,
  );
  await at("#chart summary").click();
  await at("#parameter").selectOption("solar_mj_m2");
  assert.equal(await at("#chart details[open] tbody tr").count(), 12);
  assert.equal(await at("#validation details").count(), 2);
  await at("#validation summary").first().click();
  assert.match(await at("#validation").textContent(), /s-l3-swinv/);
  assert.match(await at("#validation").textContent(), /PRISM and ERA5/);
  await at("#parameter").selectOption("daily_precip_mm");
  await at("#bodyRows [aria-pressed=true]").focus();
  await page.keyboard.press("ArrowRight");
  assert.equal(await at("#month").inputValue(), "8");
  await page.keyboard.press("ArrowDown");
  assert.equal(await at("#parameter").inputValue(), "wet_frequency");
  await page.reload();
  await at("#estimate").waitFor();
  assert.equal(await at("#parameter").inputValue(), "wet_frequency");
  await at("#mode").selectOption("observed");
  await at("#month").selectOption("7");
  await at("#parameter").selectOption("wind_ms");
  assert.equal(await at(".sectors tbody tr").count(), 17);
  await page.goto(
    file +
      porter
        .replace("2170%3ANV", "1010%3AOR")
        .replace("daily_precip_mm&month=7", "mx30_mm_h&month=6"),
  );
  await at("#inspect").waitFor();
  assert.match(await at("#inspect").textContent(), /I7 fit months/);
  assert.match(await at("#inspect").textContent(), /I7 percentiles/);
  await at('.facts a[href*="tab=sources"]').click();
  await at(".provenance").waitFor();
  assert.equal(await at(".provenance dl a").count(), 6);
  await checkLinks();
  await at('.provenance a[href="methods.html#peaks"]').click();
  await at("#peaks").waitFor();
  await noOverflow();
  await at('nav a[href="guide.htm"]').click();
  await at('a[href*="1000%3AOR"]').click();
  await at("#estimate").waitFor();
  assert.match(
    await at("#inspect").textContent(),
    /No direct hourly precipitation reports/,
  );
  assert.match(await at("#inspect").textContent(), /651 of 651/);
  await page.goto(
    file +
      porter
        .replace("SNOTEL", "GHCN")
        .replace("2170%3ANV%3ASNTL", "USW00003047")
        .replace("daily_precip_mm", "dew_c"),
  );
  await at("#inspect").waitFor();
  assert.match(await at("#inspect").textContent(), /No raw readings/);
  await page.goto(file + porter.replace("month=7", "month=17"));
  await at("#pending").filter({ hasText: "Unknown parameter" }).waitFor();
  await page.goto(file + porter.replace("daily_precip_mm", "made_up_field"));
  await at("#pending").filter({ hasText: "Unknown parameter" }).waitFor();
  assert.deepEqual(errors, []);
  console.log(
    prefix,
    "PASS · Guide, Methods, Benchmarks, About, anchor links, sample definitions, six-row paging, filters, direct links, search Enter, map, overlap, state restoration, US 2027 seasonal tabs and lines, unknown identities, local file, profiles, matrix, monthly controls, I7 missing baseline and Q2 evidence",
  );
  await page.close();
}
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    console.log("Chromium", browser.version());
    await Promise.all([exercise(browser, false), exercise(browser, true)]);
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
