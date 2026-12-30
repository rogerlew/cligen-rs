// Exercise the published site in Chromium with network access blocked.
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
const path = require("node:path");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const raw = path.resolve(
  __dirname,
  "../../docs/work-packages/20261230-station-explorer-e0/raw",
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
    if (!/^\/[A-Za-z0-9._-]+$/.test(loc.pathname)) return route.abort();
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
  assert.deepEqual(errors, []);
  console.log(
    prefix,
    "PASS · map, filters, navigation, overlap, state restoration, unknown identities and local file",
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
