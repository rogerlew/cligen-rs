// Exercise the published site in Chromium with network access blocked.
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
const path = require("node:path");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const raw = path.resolve(
  __dirname,
  "../../docs/work-packages/20261230-station-explorer-e1/raw",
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
    assert.equal(await at("#list .row").count(), n);
    assert.equal(await at("#points g").count(), n);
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
  await count(854);
  assert.equal(await at('#points path[fill="#8054C7"]').count(), 652);
  assert.equal(await at('#points circle[fill="#21865B"]').count(), 202);
  assert(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  );
  await screenshot("default");
  await at("#SNOTEL").uncheck();
  await count(202);
  await at("#GHCN").uncheck();
  await count(0);
  await at("#SNOTEL").check();
  await count(652);
  await at("#coverage").selectOption("rain");
  await count(1);
  assert.match(await at("#list").textContent(), /Porter Canyon/);
  await at("#reset").click();
  await count(854);
  await at("#state").selectOption("AK");
  assert.match(await at("#list").textContent(), /Alaska|Anchorage/);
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
  await at("#picker " + boulder).click();
  assert.match(await at("#selection").textContent(), /BOULDER 14 W/);
  await at("#plus").click();
  const view = await at("#map").getAttribute("viewBox");
  await page.reload();
  await at("#selection").waitFor();
  assert.equal(await at("#map").getAttribute("viewBox"), view);
  assert.equal(await at("#query").inputValue(), "40.03581, -105.5452");
  await at("#list " + near).focus();
  await page.keyboard.press("Enter");
  assert.match(await at("#selection").textContent(), /Niwot/);
  await screenshot("chosen");
  await page.goBack();
  assert.match(await at("#selection").textContent(), /BOULDER 14 W/);
  await at("#query").fill("663:CO:SNTL");
  await count(1);
  await at("#query").fill("nonsense-query");
  await count(0);
  await at("#reset").click();
  await count(854);
  await at("#list").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  assert.match(await at("#selection").textContent(), /ABERDEEN/);
  await at("#reset").click();
  await at("#list .row").nth(550).click();
  await page.waitForTimeout(180);
  const scroll = await at("#list").evaluate((e) => e.scrollTop);
  assert(scroll > 0);
  await page.reload();
  await at("#selection").waitFor();
  assert.equal(await at("#list").evaluate((e) => e.scrollTop), scroll);
  await page.goto("http://localhost/index.html?release=bad");
  await at("#pending").filter({ hasText: "Unknown release" }).waitFor();
  await page.goto(
    "http://localhost/index.html?network=SNOTEL&station=2170%3ANV%3ASNTL",
  );
  await at("#pending").filter({ hasText: "Missing release" }).waitFor();
  await page.goto(
    "http://localhost/index.html?release=ghcn-v2-snotel-v3&network=GHCN&station=unknown",
  );
  await at("#pending").filter({ hasText: "Unknown network" }).waitFor();
  await page.goto(file);
  await at("#list .row").first().waitFor();
  await at("#query").fill("Niwot");
  await count(1);
  await at("#list .row").first().click();
  assert.match(await at("#selection").textContent(), /Niwot/);
  await at("#openProfile").click();
  await at(".climate").first().waitFor();
  assert.equal(await at(".tiles .plot").count(), 10);
  await screenshot("climate");
  await at("#roseMonth").selectOption("7");
  assert.equal(await at(".sectors tbody tr").count(), 17);
  await at(".hotspots a").first().click();
  await at("#inspect").waitFor();
  assert.equal(await at("#bodyRows button").count(), 252);
  await at("#returnMap").click();
  await at("#selection").waitFor();
  assert.equal(await at("#query").inputValue(), "Niwot");
  await count(1);
  const porter =
    "?release=ghcn-v2-snotel-v3&network=SNOTEL&station=2170%3ANV%3ASNTL&field=daily_precip_mm&month=7";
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
  assert.match(
    await at("#validation").textContent(),
    /Porter Canyon hourly reconciliation/,
  );
  await at("#parameter").selectOption("solar_mj_m2");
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
    "PASS · map, filters, navigation, overlap, state restoration, unknown identities, local file, profiles, matrix, monthly controls, I7 missing baseline and Q2 evidence",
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
