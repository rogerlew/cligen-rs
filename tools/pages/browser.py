"""Local Playwright smoke and accessibility checks. Never record station values."""

import argparse
import functools
import http.server
import os
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright


class Silent(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def audit(page, name):
    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"), name
    assert page.evaluate(
        """() => {
          const header = document.querySelector("header .wrap").getBoundingClientRect();
          const main = document.querySelector("main").getBoundingClientRect();
          return header.left === main.left && header.right === main.right;
        }"""
    ), name
    if not page.evaluate("!!window.axe"):
        page.add_script_tag(path=os.environ["AXE_JS"])
    problems = page.evaluate(
        """async()=> (await axe.run(document,{runOnly:{type:'tag',values:['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa']}})).violations.map(v=>[v.id,v.nodes.length,v.nodes[0].target])"""
    )
    if problems:
        raise ValueError((name, problems))


def notebook(page, base, path):
    page.goto(base + "#experiment")
    page.wait_for_selector("#dots circle")
    page.select_option("#change", "promoted")
    assert page.locator("#results").inner_text() == "1,393 results"
    audit(page, "revision explorer")

    def check_study(number):
        assert page.url == urls[number - 1]
        assert (
            page.locator('header [aria-current="location"]').inner_text()
            == "Investigations"
        )
        links = page.locator(".study-links a")
        assert links.evaluate_all("items => items.map(a => a.href)") == [
            base + "investigations.html",
            *urls,
        ]
        assert (
            page.locator('.study-links [aria-current="page"]').inner_text()
            == f"{number:02}"
        )

    page.click('header a[href="investigations.html"]')
    assert page.url == base + "investigations.html"
    assert page.locator('header [aria-current="page"]').inner_text() == "Investigations"
    studies = page.locator("article h2 a")
    urls = studies.evaluate_all("links => links.map(a => a.href)")
    assert len(set(urls)) == len(urls) == 9
    audit(page, "investigations")
    studies.last.press("Enter")
    check_study(9)
    page.wait_for_selector("#grid-plots circle")

    def pairs(name, n, size):
        charts = page.locator("#" + name + "-plots svg")
        assert charts.count() == n
        assert (
            charts.evaluate_all(
                "els=>els.map(el=>[...el.querySelectorAll('circle')].reduce((s,c)=>s+Number(c.dataset.count),0))"
            )
            == [size] * n
        )

    pairs("grid", 2, 31404)
    pairs("gauge", 3, 41)
    assert page.locator("#dew-errors tr").last.locator("td").all_text_contents() == [
        "−0.023",
        "0.236",
        "0.449",
    ]
    audit(page, "dew-point comparison")
    page.select_option("#grid-sample", "west")
    page.select_option("#gauge-sample", "months")
    pairs("grid", 2, 594)
    pairs("gauge", 3, 492)
    audit(page, "monthly dew point")
    page.click('.study-links a[href="investigations.html"]')
    studies.first.press("Enter")
    check_study(1)
    page.wait_for_selector("#body a")
    assert "2,617" in page.locator("#stats").inner_text()
    assert page.locator("#dots circle").count() == 2617
    assert page.evaluate("[-21,-20,-5,0,5,20,21].map(annualBand)") == [
        "low",
        "lower",
        "lower",
        "mid",
        "higher",
        "higher",
        "high",
    ]
    counts = page.locator("#bands strong")
    assert counts.all_text_contents() == ["2", "96", "1,560", "838", "121"]
    assert page.locator("#bands li").evaluate_all(
        """items => {
          const colors = items.map(item => getComputedStyle(item, "::before").backgroundColor);
          return new Set(colors).size === 5 && items.every((item, i) =>
            getComputedStyle(document.querySelector("#dots ." + item.className)).fill === colors[i]);
        }"""
    )
    page.check("#tight")
    assert counts.all_text_contents() == ["2", "66", "1,454", "739", "96"]
    page.uncheck("#tight")
    audit(page, "daymet")
    page.select_option("#metric", "2")
    assert "30,672" in page.locator("#stats").inner_text()
    page.select_option("#month", "11")
    assert counts.all_text_contents() == ["2", "96", "1,560", "838", "121"]
    page.select_option("#region", "west")
    assert counts.all_text_contents() == ["1", "47", "151", "265", "106"]
    page.check("#tight")
    assert counts.all_text_contents() == ["1", "23", "113", "206", "87"]
    page.locator("#plot button:enabled").first.click()
    assert page.locator("#body tr").count() > 0
    page.click("#reset")
    page.fill("#filter", "id106388.par")
    page.click("#body a")
    page.click("#otherVersion")
    page.wait_for_selector("#heat button")
    assert "2027.b6.1" in page.url and page.locator("#heat button").count() == 144
    audit(page, "revision")
    page.click("#otherVersion")
    page.wait_for_selector("#heat button")
    assert "2027.b4.1" in page.url
    page.goto(base + "decisions.html#d07")
    assert page.locator("article").count() == 26
    assert "1.97%" in page.inner_text("#d26")
    assert "75%" in page.inner_text("#d25")
    assert "Daymet" in page.inner_text("#d24")
    assert "Seligman" in page.inner_text("#d21")
    audit(page, "decisions")
    page.click("#d09 a[href='balance.html']")
    check_study(2)
    page.wait_for_selector("#fields tr")
    assert page.locator("#fields tr").count() == 7
    assert "5.44% lower" in page.inner_text("#verdict")
    assert "Wet-day mean (mm) — 95th percentile" in page.inner_text("#verdict")
    page.select_option("#stat", "p95")
    assert "+10.46% · Over limit" in page.inner_text("#fields")
    page.select_option("#threshold", "mm1")
    page.select_option("#stat", "mae")
    assert "4.22% lower" in page.inner_text("#verdict")
    assert "Skew — average absolute error" in page.inner_text("#verdict")
    assert page.inner_text("#fields").count("Over limit") == 2
    page.check("#implied")
    assert "4.46% lower" in page.inner_text("#verdict")
    page.select_option("#arm", "mean_only")
    assert "0.58% lower" in page.inner_text("#verdict")
    audit(page, "monthly constraint")
    page.click("a[href='persistence.html']")
    check_study(3)
    page.wait_for_selector("#ww tbody tr")
    assert "+1.18" in page.inner_text("#ww") and "-1.36" in page.inner_text("#ww")
    assert "+0.13" in page.inner_text("#wd")
    audit(page, "wet-day persistence")
    for key, expected in [
        ("wins", "40 / 42"),
        ("without", "5.59"),
        ("share", "50.36 to 50.38%"),
        ("bias", "+9.77"),
        ("alone", "3.93"),
        ("term", "+4.10 to +4.11"),
    ]:
        page.select_option("#measure", key)
        assert expected in page.inner_text("#ww")
        if key in ("alone", "without"):
            assert "4.41" in page.inner_text("#ww tfoot")
    audit(page, "source contributions")
    page.click("a[href='decisions.html#d10']")
    page.click("#d10 a[href='persistence.html']")
    page.wait_for_selector("#wd tbody tr")
    page.click("a[href='continuation.html']")
    check_study(4)
    page.wait_for_selector("#annual tr")
    assert page.locator("#fields tr").count() == 7
    assert "4.88% lower" in page.inner_text("#verdict")
    assert "Passed at this threshold" in page.inner_text("#verdict")
    assert "935.66" in page.inner_text("#annual")
    assert "170 of 171" in page.inner_text("#annual-change")
    audit(page, "rain after a wet day")
    page.select_option("#threshold", "mm1")
    assert "1.92% lower" in page.inner_text("#verdict")
    assert "less than 2%" in page.inner_text("#verdict")
    assert "143 of 166" in page.inner_text("#annual-change")
    page.select_option("#basis", "original")
    assert "1.67% lower" in page.inner_text("#verdict")
    assert "+1.38%" in page.inner_text("#fields")
    page.select_option("#basis", "readback")
    assert "1.91% lower" in page.inner_text("#verdict")
    assert "940.36" in page.inner_text("#annual")
    page.select_option("#stat", "p95")
    assert "95th percentile" in page.inner_text("#legend")
    audit(page, "rounded estimates")
    page.click("a[href='decisions.html#d11']")
    page.click("#d11 a[href='continuation.html']")
    page.wait_for_selector("#annual tr")
    page.click("a[href='monthly.html']")
    check_study(5)
    page.wait_for_selector("#sources tbody tr")
    page.wait_for_selector("#fields tr")
    assert page.locator("#sources tbody tr").count() == 6
    assert "71.37" in page.inner_text("#sources")
    assert "3.79% lower" in page.inner_text("#verdict")
    assert "12.19" in page.inner_text("#annual-bias")
    assert "936.35" in page.inner_text("#annual")
    page.click("details summary")
    page.wait_for_selector("#months tbody tr")
    assert page.locator("#months tbody tr").count() == 12
    assert page.locator("#months tbody tr").evaluate_all(
        "rows => rows.every(r=>Number(r.cells[3].textContent)<0)"
    )
    page.select_option("#quantity", "wet_days")
    assert page.locator("#months tbody tr").evaluate_all(
        "rows => rows.every(r=>Number(r.cells[3].textContent)===0)"
    )
    page.focus("#days")
    page.keyboard.press("ArrowLeft")
    assert "14.40" in page.inner_text("#example")
    audit(page, "monthly depth")
    page.select_option("#period", label="January")
    assert "2,581" not in page.inner_text("#coverage")
    page.select_option("#period", index=0)
    page.select_option("#threshold", "mm1")
    assert "1.12% lower" in page.inner_text("#verdict")
    assert "14.99%" in page.inner_text("#fields")
    assert "7.33" in page.inner_text("#sources")
    page.select_option("#view", "mae")
    assert "2.49" in page.inner_text("#sources")
    page.select_option("#view", "bias")
    assert "-0.98" in page.inner_text("#sources")
    page.select_option("#arm", "spread")
    assert "5.08% lower" in page.inner_text("#verdict")
    page.select_option("#basis", "readback")
    assert "Skew" in page.inner_text("#verdict")
    audit(page, "monthly sensitivity")
    page.click("a[href='decisions.html#d12']")
    page.click("#d13 a[href='monthly.html']")
    page.wait_for_selector("#sources tbody tr")
    page.click("a[href='frequency.html']")
    check_study(6)
    page.wait_for_selector("#averages tr")
    assert "2.61% higher" in page.inner_text("#verdict")
    assert "113.91" in page.inner_text("#annual")
    assert "10.0%" in page.inner_text("#worked")
    page.focus("#wet-days")
    page.keyboard.press("ArrowLeft")
    assert "8.0%" in page.inner_text("#worked") and "14.40" in page.inner_text(
        "#worked"
    )
    page.keyboard.press("End")
    assert "more than a 100%" in page.inner_text("#worked")
    page.keyboard.press("Home")
    page.focus("#persist")
    page.keyboard.press("ArrowRight")
    assert page.inner_text("#w") == "65%"
    audit(page, "wet-spell frequency")
    page.select_option("#threshold", "mm1")
    assert "7.33% lower" in page.inner_text("#verdict")
    assert "+29.15%" in page.inner_text("#fields")
    assert "7.03" in page.inner_text("#averages")
    page.select_option("#stat", "p95")
    assert "+29.34%" in page.inner_text("#fields")
    page.select_option("#basis", "readback")
    assert "925.42" in page.inner_text("#annual")
    audit(page, "rounded wet-spell estimates")
    page.click("a[href='decisions.html#d14']")
    page.click("#d14 a[href='frequency.html']")
    page.wait_for_selector("#averages tr")
    page.click("a[href='joint.html']")
    check_study(7)
    page.wait_for_selector("#averages tr")
    assert page.locator("#averages tr").count() == 4
    assert "5.80% lower" in page.inner_text("#verdict")
    assert "32 of 42" in page.inner_text("#verdict")
    assert "Passed at this threshold" in page.inner_text("#verdict")
    assert "936.36" in page.inner_text("#annual")
    assert "12.21" in page.inner_text("#annual-bias")
    page.select_option("#stat", "p95")
    assert "+6.76%" in page.inner_text("#fields")
    audit(page, "joint wet-day estimates")
    page.select_option("#threshold", "mm1")
    page.select_option("#stat", "mae")
    assert "28.05% lower" in page.inner_text("#verdict")
    assert "40 of 42" in page.inner_text("#verdict")
    assert "-27.93%" in page.inner_text("#fields")
    assert "85.02" in page.inner_text("#annual")
    page.select_option("#basis", "readback")
    assert "Passed at this threshold" in page.inner_text("#verdict")
    audit(page, "rounded joint estimates")
    page.click("a[href='decisions.html#d15']")
    page.click("#d15 a[href='joint.html']")
    page.wait_for_selector("#averages tr")
    page.click("a[href='independence.html']")
    check_study(8)
    page.get_by_text("7 PRISM cells, 7 Daymet cells and 3 gridMET cells").wait_for()
    assert page.locator("#matches tr").all_inner_texts() == [
        "Development\t298\t296\t269",
        "Calibration\t76\t76\t72",
        "Evaluation\t35\t34\t31",
    ]
    page.select_option("#positions", "ars_cells")
    assert "8 PRISM cells, 8 Daymet cells and 2 gridMET cells" in page.inner_text(
        "#support"
    )
    page.click("details summary")
    assert page.locator("#locations tr").count() == 15
    assert "538.4" in page.inner_text("#locations")
    audit(page, "independent gauge evidence")
    page.click("a[href='decisions.html#d16']")
    page.click("#d16 a[href='independence.html']")
    page.wait_for_selector("#matches tr")
    page.click('.study-links a[href="investigations.html"]')
    studies.last.click()
    page.click('.study-links a[href="daymet.html"]')
    page.locator("a[href='balance.html']").first.click()
    page.wait_for_selector("#fields tr")
    page.goto(base + "#guide")
    page.wait_for_url(base + "guide.htm")
    assert page.locator("nav [aria-current=page]").inner_text() == "Guide"
    page.click('.article a[href="observations.html"]')
    assert (
        page.locator('nav [aria-current="location"]').get_attribute("href")
        == "guide.htm"
    )
    assert page.locator("main table").first.locator("tbody tr").evaluate_all(
        "rows => rows.map(row => [...row.cells].slice(1).map(cell => cell.textContent))"
    ) == [["249", "2,581"], ["248", "2,535"], ["288", "3,073"], ["41", "485"]]
    audit(page, "observations")
    page.click('a[href="releases.html#weights"]')
    assert page.locator("#masses tbody tr").evaluate_all(
        "rows => rows.map(row => Array.from(row.querySelectorAll('td'), td => parseFloat(td.textContent)))"
    ) == [
        [25, 25, 50],
        [37.5, 12.5, 50],
        [75, 25, 0],
        [75, 25, 0],
        [42.86, 0, 57.14],
        [37.5, 12.5, 50],
        [25, 25, 50],
        [100, 0, 0],
        [25, 25, 50],
        [75, 25, 0],
    ]
    assert "27 to 29 years" in page.inner_text("#main")
    assert "project.py replay my-run PIN" in page.inner_text("#main")
    audit(page, "versions")
    for link in page.locator("a[download]").all():
        with page.expect_download() as download:
            link.click()
        item = download.value
        assert (
            item.path().read_bytes()
            == (Path(path) / item.suggested_filename).read_bytes()
        )


def whiskers(page):
    toggle = page.get_by_label("Show typical agreement across stations", exact=True)
    hint = page.locator("#chart + details#whiskerHelp")
    table = page.locator("#chart details")
    bars = page.locator("#chart .whisker")
    assert not toggle.is_checked() and bars.count() == 0
    assert not hint.evaluate("el => el.open")
    assert table.evaluate("el => el.open && el === el.parentNode.lastElementChild")
    original = page.locator("#chart svg").evaluate("el => el.outerHTML")
    toggle.check()
    assert bars.count() == 12 and not hint.evaluate("el => el.open")
    assert bars.evaluate_all("""bars => bars.every((bar, i) =>
        getComputedStyle(bar.querySelector("path")).stroke ===
        getComputedStyle(document.querySelector(`#heat button[data-index="${i}"]`)).backgroundColor
    )""")
    assert bars.first.evaluate("""bar => {
        const marker = bar.parentNode.querySelector("circle");
        const candidate = marker.cy.baseVal.value;
        const marks = Array.from(bar.querySelectorAll("path[class]"));
        const [top, a, b, d, f, bottom] = marks.map(path => path.getPointAtLength(0).y);
        const [min, max] = data.agreementRanges[0];
        const at = q => top + (bottom - top) * (q - min) / (max - min);
        return marks.map(mark => mark.getAttribute("class")).join() === "gA,gA,gB,gD,gF,gF"
            && marks.every(mark => getComputedStyle(mark).stroke ===
                getComputedStyle(document.querySelector("#heat ." + mark.getAttribute("class"))).backgroundColor)
            && bar.previousElementSibling.tagName === "circle"
            && [a, b, d, f].every((y, i) => Math.abs(y - at(data.limits[0][i])) < 0.0001)
            && top < a && a < b && b < d && d < candidate && candidate < f && f < bottom;
    }""")
    hint.locator("summary").click()
    assert "18.8%" in hint.inner_text() and table.evaluate("el => el.open")
    assert "full range" in hint.inner_text() and "outside the caps" in hint.inner_text()
    assert "not confidence intervals" in hint.inner_text()
    table.locator("summary").click()
    assert hint.evaluate("el => el.open")
    candidate = page.locator('#chart [data-line="4"]')
    candidate.click()
    assert not bars.first.is_visible()
    candidate.click()
    assert bars.first.is_visible()
    page.select_option("#month", "1")
    assert "Feb" in hint.inner_text() and not table.evaluate("el => el.open")
    audit(page, "disagreement whiskers")
    page.select_option("#month", "0")
    toggle.uncheck()
    assert page.locator("#chart svg").evaluate("el => el.outerHTML") == original
    hint.locator("summary").click()
    table.locator("summary").click()


def cell_codes(page, mobile, path):
    def copied(code):
        page.wait_for_function(
            "value => document.querySelector('#cellStatus').textContent === 'Copied ' + value",
            arg=code,
        )
        assert page.evaluate("navigator.clipboard.readText()") == code
        assert page.input_value("#cellCode") == code

    page.context.grant_permissions(["clipboard-read", "clipboard-write"])
    page.locator('#heat button[data-index="13"]').click(button="right")
    copied("id106388.par/p_sd/02@2027.b6.7=C")
    page.keyboard.press("ArrowRight")
    page.keyboard.press("Control+c")
    copied("id106388.par/p_sd/03@2027.b6.7=C")
    page.select_option("#field", "0")
    page.select_option("#month", "0")
    if mobile:
        page.tap("#copyCell")
    else:
        page.click("#copyCell")
    copied("id106388.par/p_mean/01@2027.b6.7=D")
    if (path / "comparisons").exists():
        assert page.locator("#chart thead th").all_text_contents() == [
            "Month",
            "2015",
            "Daymet",
            "gridMET",
            "PRISM",
            "B3.8",
        ]
        assert page.locator("#chart svg g").count() == 5
        assert page.locator("#chart svg circle").count() == 60
        assert "Daymet is shown for comparison only" not in page.inner_text("#cellNote")
        assert (
            page.locator("#chart svg g:first-of-type path").get_attribute(
                "stroke-dasharray"
            )
            == "6 4"
        )
        buttons = page.locator("#chart .series button")
        assert buttons.count() == 5
        for index in range(5):
            button = buttons.nth(index)
            button.tap() if mobile else button.click()
            assert button.get_attribute("aria-pressed") == "false"
            assert (
                button.evaluate("b => getComputedStyle(b).textDecorationLine")
                == "line-through"
            )
            assert not page.locator("#chart svg g").nth(index).is_visible()
        page.select_option("#field", "1")
        page.select_option("#field", "0")
        assert page.locator("#chart svg g:visible").count() == 0
        assert page.locator("#chart tbody tr:first-child td").count() == 5
        for index in range(5):
            buttons.nth(index).press("Enter")
        assert page.locator("#chart svg g:visible").count() == 5
        page.locator("#chart tbody tr:last-child td").first.click(button="right")
        copied("id106388.par/p_mean/12@2027.b6.7=D")
        assert page.locator("#chart tr[aria-current] th").inner_text() == "Dec"
        page.select_option("#field", "11")
        assert page.locator("#chart svg circle").count() == 60
        assert "Daymet is shown for comparison only" in page.inner_text("#cellNote")
    page.evaluate("Object.defineProperty(navigator, 'clipboard', {value: undefined})")
    page.click("#copyCell")
    page.wait_for_selector("#cellStatus:text('Clipboard unavailable')")
    assert page.evaluate(
        "() => {const e=document.querySelector('#cellCode'); return e.selectionStart===0 && e.selectionEnd===e.value.length;}"
    )


def map_navigation(page):
    atlas = page.locator("#atlas")

    def extent():
        return list(map(float, atlas.get_attribute("viewBox").split()))

    page.fill("#search", "az027716.par")
    atlas.evaluate("s => s.scrollIntoView({block:'center'})")
    marker = page.locator("#dots circle").bounding_box()
    x = marker["x"] + marker["width"] / 2
    y = marker["y"] + marker["height"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 60, y - 24, steps=4)
    left, top, width, height = extent()
    assert left < 0 < top and (width, height) == (1000, 610)
    assert atlas.evaluate("s => getComputedStyle(s).outlineStyle") == "none"
    # A drag back to its starting marker must not open the station.
    page.mouse.move(x, y, steps=4)
    page.mouse.up()
    assert extent() == [0, 0, 1000, 610]
    page.press("#agreementTab", "Tab")
    assert atlas.evaluate(
        "s => s.matches(':focus-visible') && getComputedStyle(s).outlineStyle !== 'none'"
    )
    page.keyboard.press("ArrowRight")
    assert extent() == [150, 0, 1000, 610]
    page.click("#resetMap")
    assert extent() == [0, 0, 1000, 610]
    page.click("#plus")
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 60, y - 24, steps=4)
    page.mouse.up()
    left, top, width, height = extent()
    assert 0 <= left < 250 and 152.5 < top <= 305 and (width, height) == (500, 305)
    page.click("#clear")


def annual_overlay(page, review):
    assert page.get_attribute("#agreementTab", "aria-selected") == "true"
    page.select_option("#state", "AZ")
    page.click("#next")
    before = page.inner_text("#rows")
    page.click("#plus")
    zoom = page.get_attribute("#atlas", "viewBox")
    page.press("#agreementTab", "ArrowRight")
    assert page.get_attribute("#precipTab", "aria-selected") == "true"
    assert page.input_value("#state") == "AZ"
    assert page.inner_text("#page").startswith("Page 2 ")
    assert page.get_attribute("#atlas", "viewBox") == zoom
    assert "mm" in page.inner_text("#rows")
    assert page.locator(".rain-scale > span").count() == 19
    assert page.evaluate("""() => precipColor(null) === noRainData &&
        prismScale.every(([lo, color], i) => precipColor(lo * 25.4) === color &&
          (!i || precipColor(lo * 25.4 - 0.00001) === prismScale[i-1][1]))""")
    page.press("#precipTab", "ArrowLeft")
    assert page.inner_text("#rows") == before
    assert page.get_attribute("#atlas", "viewBox") == zoom
    page.click("#clear")
    page.click("#precipTab")
    assert page.locator("#dots circle.precip").count() == 2757
    audit(page, "precipitation overlay")
    page.fill("#search", "nv267192.par")
    assert "206.7 mm" in page.inner_text("#rows")
    assert page.locator("#dots circle").evaluate("c=>getComputedStyle(c).fill") == (
        "rgb(230, 92, 0)"
    )
    page.fill("#search", "ak500657.par")
    assert "No annual total" in page.inner_text("#rows")
    page.click("#clear")
    page.click("#agreementTab")


def exercise(page, base, mobile, full, path):
    page.goto(base)
    page.wait_for_selector("#dots circle")
    assert page.locator("#dots circle").count() == 2757
    audit(page, "map")
    sample = path / "comparisons/id106388.par.json"
    has_bars = sample.exists() and b'"disagreement":' in sample.read_bytes()
    page.select_option("#grade", "S")
    assert page.inner_text("#results") == "51 results"
    assert page.locator("#dots circle.gS").count() == 51
    page.fill("#search", "ak500352.par")
    page.click(".row")
    page.wait_for_selector("#heat button")
    assert page.inner_text("#ratio .badge") == "S"
    assert page.locator("#heat button.gS").count() == 144
    assert "0/0" not in page.inner_text("#ratio")
    page.click('#heat button[data-index="132"]')
    assert page.input_value("#cellCode") == "ak500352.par/dew/01@2027.b6.7=S"
    assert "Single source" in page.inner_text("#cellNote")
    assert "A–D" not in page.inner_text("#cellNote")
    assert page.locator(".station-normals tbody tr").count() == 12
    if has_bars:
        page.check("#whiskers")
        assert page.locator("#chart .whisker").count() == 0
    audit(page, "single source")
    page.click(".back")
    page.wait_for_selector("#dots circle")
    assert page.is_disabled("#plus")
    labels = page.locator("#station-labels text")
    assert "ANNETTE WSO AP" in labels.all_text_contents()
    assert page.locator("#atlas").evaluate("""svg => {
        const box = svg.viewBox.baseVal;
        const dot = svg.querySelector("#dots circle");
        return box.width === 125 &&
          Math.abs(dot.cx.baseVal.value - box.x - box.width / 2) < 0.001 &&
          Math.abs(dot.cy.baseVal.value - box.y - box.height / 2) < 0.001;
    }""")
    assert page.locator("#dots circle").count() == 2757
    page.click("#minus")
    assert labels.count() == 0
    page.click("#resetMap")
    map_navigation(page)
    assert page.locator(".model-tabs [aria-current]").inner_text() == "B3.8 · 1996–2025"
    assert "Updated 30-year normals" in page.locator(".eyebrow").text_content()
    annual_overlay(page, (path / "comparisons").exists())
    page.fill("#search", "az027716.par")
    assert page.inner_text(".row .badge") == "B"
    assert page.locator("#dots circle.gB").count() == 1
    page.click(".row")
    page.click('#heat button[data-index="69"]')
    assert page.input_value("#cellCode") == "az027716.par/tmax/10@2027.b6.7=B"
    assert "Agreement B → B" in page.inner_text("#cellNote")
    page.click(".back")
    page.wait_for_selector("#dots circle")
    page.fill("#search", "id106388.par")
    page.click(".row")
    page.wait_for_selector(".station-normals")
    assert "version=2027.b6.7&station=id106388.par" in page.url
    assert "1996–2025" in page.inner_text(".station-normals")
    observed = page.locator(".annual strong").all_text_contents()
    assert page.locator(".station-normals tbody tr").count() == 12
    if (path / "2027.b6.7.tar.gz").exists():
        page.wait_for_selector("#chart svg")
        assert page.locator("#chart tbody tr").count() == 12
    assert "upper bounds" not in page.inner_text("#cellNote")
    if has_bars:
        whiskers(page)
    else:
        assert page.locator("#whiskers, #whiskerHelp").count() == 0
    cell_codes(page, mobile, path)
    audit(page, "updated normals")
    page.click('[data-model="B3.8 · 1991–2020"]')
    page.wait_for_selector(".station-normals")
    assert page.locator(".annual strong").all_text_contents() != observed
    assert "1991–2020" in page.inner_text(".station-normals")
    page.click(".back")
    page.wait_for_selector("#dots circle")
    assert page.url == base + "#baseline"
    assert page.is_disabled("#plus")
    assert labels.count() > 0
    page.click("#precipTab")
    page.fill("#search", "id106388.par")
    assert "584 mm" in page.inner_text("#rows")
    page.click("#clear")
    page.click("#agreementTab")
    page.select_option("#change", "promoted")
    assert page.locator("#results").inner_text() == "47 results"
    page.click("#clear")
    page.fill("#search", "id106388.par")
    page.click(".row")
    page.wait_for_selector("#heat button")
    assert "version=2027.b6.2&station=id106388.par" in page.url
    assert page.locator(".annual strong").all_text_contents() == [
        "584 mm",
        "111.7 days",
        "14.3 °C",
        "-0.8 °C",
    ]
    tabs = page.get_by_role("tab")
    assert tabs.count() == 2
    assert (
        "Precipitation" in tabs.first.inner_text()
        and "Wet days" in tabs.first.inner_text()
    )
    assert (
        "Mean daily high" in tabs.last.inner_text()
        and "Mean daily low" in tabs.last.inner_text()
    )
    assert page.locator('#season-panel-0 svg text[text-anchor="end"]').count() == 5
    assert page.locator("#season-panel-0 circle, #season-panel-0 rect").count() == 24
    wet_axis = page.locator('#season-panel-0 svg text[text-anchor="start"]')
    assert wet_axis.all_text_contents() == ["0", "31"]
    layers = page.locator("#season-panel-0 svg > g")
    assert layers.first.locator('rect[fill="white"][width="6"]').count() == 12
    assert layers.first.locator('path[stroke-width="1.8"]').count() == 11
    assert layers.last.locator("circle").count() == 12
    assert layers.last.locator('path[stroke-width="3"]').count() == 11
    tabs.first.press("ArrowRight")
    assert tabs.last.get_attribute("aria-selected") == "true"
    assert page.locator("#season-panel-1").is_visible()
    assert page.locator("#season-panel-1 svg text").count() == 17
    assert page.locator("#season-panel-1 circle, #season-panel-1 rect").count() == 24
    assert "-9.4" in page.locator("#season-panel-1 rect title").first.text_content()
    assert page.locator(".annual strong:visible").count() == 4
    tabs.last.press("Home")
    assert page.locator("#season-panel-0").is_visible()
    assert page.locator(".station-normals table").is_visible()
    if (path / "2027.b6.2.tar.gz").exists():
        assert page.locator("#chart svg").count() == 1
        assert page.locator("#chart tbody tr").count() == 12
        assert (
            page.locator("#chart tbody tr:first-child td").last.inner_text() == "5.82"
        )
        page.select_option("#field", "3")
        page.select_option("#month", "11")
        assert "0.66" in page.inner_text("#chart tbody tr:last-child")
        assert "Dec" in page.inner_text("#chart .series")
        page.locator('#heat button[data-index="60"]').click()
        assert (
            page.locator("#chart tbody tr:first-child td").last.inner_text() == "0.81"
        )
        if (path / "comparisons").exists():
            for i in range(12):
                page.select_option("#field", str(i))
                assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
                assert page.locator("#chart tbody tr").count() == 12
                assert page.locator("#chart tbody td").evaluate_all(
                    r"cells => cells.every(c => /^(—|-?[0-9,]+\.\d{2})$/.test(c.textContent))"
                )
    else:
        assert "Versions" in page.inner_text("#chart")
    assert page.locator(".station-normals tbody tr").count() == 12
    audit(page, "B3.8 station")
    page.click('[data-model="B3.2"]')
    page.wait_for_selector("#heat button")
    assert not page.locator(".station-normals").count()
    assert "version=2027.b6.1&station=id106388.par" in page.url
    page.click('[data-model="B3.8 · 1991–2020"]')
    page.wait_for_selector(".station-normals")
    station = base + "stations/?collection=us-2027&version=2027.b6.2&station="
    for version, coords, height, grade in (
        ("2027.b6.4", "46.42°, -95.57°", "298.7", "F"),
        ("2027.b6.5", "46.41°, -95.55°", "411.2", "A"),
        ("2027.b6.6", "46.41°, -95.55°", "411.2", "B"),
        ("2027.b6.7", "46.41°, -95.55°", "411.2", "A"),
    ):
        page.goto(station.replace("2027.b6.2", version) + "mn216276.par")
        page.wait_for_selector("#ratio .badge")
        assert page.inner_text("#ratio .badge") == grade
        assert coords in page.inner_text("main")
        assert f"Reported {height} m" in page.inner_text("main")
    page.goto(station + "az024702.par")
    page.wait_for_selector("#seasonal")
    review = (path / "comparisons").exists()
    assert wet_axis.all_text_contents() == ["0", "31"]
    assert page.locator("#season-panel-0 circle").count() == (12 if review else 8)
    assert page.locator("#season-panel-0 circle[fill=white]").count() == (
        4 if review else 0
    )
    assert page.locator("#season-panel-0 rect[fill=white]").count() == (
        12 if review else 8
    )
    assert page.locator("#season-panel-0 path[stroke-dasharray]").count() == (
        12 if review else 0
    )
    assert page.locator(".station-normals sup").count() == (8 if review else 0)
    if review:
        assert page.locator(".station-normals tbody tr:nth-child(4) sup").count() == 2
        # Synthetic January with historical wet fraction 1/3 and 6 mm per wet day.
        assert page.evaluate("""() => {
            const history = Array(144).fill(null);
            history[0] = 6;
            history[36] = 0.5;
            history[48] = 0.25;
            history[60] = 7;
            history[72] = -2;
            const [p, days, high, low] = seasonalRows([[null, null, 9, null]], history)[0];
            return p === 62 && days === 31 / 3 && high === 9 && low === -2;
        }""")
    if (path / "2027.b6.2.tar.gz").exists():
        assert page.locator("#chart svg g:last-of-type circle").count() == (
            12 if review else 8
        )
        assert "—" in page.inner_text("#chart tbody tr:nth-child(4)")
    if review:
        assert page.locator("#chart svg g:last-of-type circle[fill=white]").count() == 4
        assert (
            page.locator("#chart svg g:last-of-type path[stroke-dasharray]").count()
            == 6
        )
        assert page.locator("#chart tbody td:last-child sup").count() == 4
        assert "4 months from 2015" in tabs.first.inner_text()
        if has_bars:
            page.check("#whiskers")
            assert page.locator("#chart .whisker").count() == 8
    else:
        assert page.locator(".annual strong").all_text_contents()[:2] == ["—", "—"]
    tabs.last.click()
    assert page.locator("#season-panel-1 circle").count() == 12
    if review:
        page.goto(station.replace("2027.b6.2", "2027.b6.3") + "nv267192.par")
        page.click('#heat button[data-index="6"]')
        assert page.input_value("#cellCode") == "nv267192.par/p_mean/07@2027.b6.3=E"
        assert "Jul from 2015" in tabs.first.inner_text()
        assert page.locator(".annual strong").all_text_contents()[:2] == [
            "206.5 mm",
            "51.8 days",
        ]
        assert page.locator("#chart tr[aria-current] td").all_text_contents() == [
            "3.81",
            "—",
            "—",
            "—",
            "3.81 H",
        ]
        assert page.locator("#chart svg g:last-of-type circle[fill=white]").count() == 1
        assert (
            page.locator("#chart svg g:last-of-type path[stroke-dasharray]").count()
            == 2
        )
        audit(page, "retained July")
        updated = station.replace("2027.b6.2", "2027.b6.7")
        for key, counts, amount in [
            ("ca048351.par", "2 / 4 / 1", "2.28"),
            ("ca049035.par", "35 / 40 / 16", "3.06"),
        ]:
            page.goto(updated + key)
            page.click('#heat button[data-index="6"]')
            assert counts in page.inner_text("#cellNote")
            assert page.inner_text("#chart tr[aria-current] td:first-of-type") == "—"
            assert page.inner_text('#chart [data-line="0"] b') == "—"
            line = page.locator("#chart svg g").first
            assert line.locator("path").get_attribute("d").count("M") == 2
            assert page.inner_text("#chart tr[aria-current] td:last-child") == amount
            assert "2015" not in page.inner_text("#cellNote")
        page.goto(updated + "ca045118.par")
        page.click('#heat button[data-index="6"]')
        for field in range(5):
            page.select_option("#field", str(field))
            history = page.locator("#chart tbody td:first-of-type").all_text_contents()
            assert history[5] == history[7] == "—"
            assert history[6] != "—"
            assert (
                page.inner_text("#chart tr[aria-current] td:last-child")
                == history[6] + " H"
            )
        page.select_option("#field", "5")
        assert (
            "—" not in page.locator("#chart tbody td:first-of-type").all_text_contents()
        )
        page.goto(updated + "ca045123.par")
        page.click('#heat button[data-index="30"]')
        assert "No agreement grade" in page.inner_text("#cellNote")
        audit(page, "one wet event")
    page.goto(station + "ak500352.par")
    page.wait_for_selector("#seasonal")
    assert tabs.first.is_enabled() == review
    assert "Mean daily high" in tabs.last.inner_text()
    for key, message in [
        ("ak505076.par", "historical values for all"),
        ("pi914229.par", "unresolved record"),
    ]:
        page.goto(station + key)
        page.wait_for_selector("#heat button")
        if review and key == "ak505076.par":
            assert page.locator("#seasonal [fill=white]").count() == 48
            assert "2015 only" in tabs.first.inner_text()
            assert "2015 only" in tabs.last.inner_text()
            assert (
                page.locator("#chart svg g:last-of-type circle[fill=white]").count()
                == 12
            )
            assert (
                page.locator("#chart svg g:last-of-type path[stroke-dasharray]").count()
                == 11
            )
        else:
            assert message in page.inner_text("main")
            assert not page.locator("#seasonal").count()
    page.click('nav [href="regions.html"]')
    page.wait_for_selector("#regional tbody tr")
    assert page.locator("#regional tbody tr").count() == 10
    assert page.input_value("#window") == "current"
    assert "1996–2025" in page.inner_text("#regional")
    assert "2,416 sites" in page.inner_text("#caption")
    assert "893.7" in page.inner_text("#regional")
    assert "896.7" in page.inner_text("#regional")
    assert page.locator("#plot svg").count() == 1
    assert "1991–2020" in page.inner_text("#plot")
    assert "30 of the 196" in page.inner_text("#main")
    assert "each grid contributes its own complete months" in page.inner_text("#main")
    audit(page, "paired windows")
    page.select_option("#window", "change")
    assert "Δ PRISM" in page.inner_text("#regional")
    page.select_option("#scope", "withheld")
    assert "Location comparison" in page.inner_text("#caption")
    assert "93 sites" in page.inner_text("#caption")
    assert page.inner_text("#caution") == ""
    page.select_option("#scope", "all")
    page.select_option("#window", "archive")
    assert "896.7" in page.inner_text("#regional")
    page.select_option("#scope", "withheld")
    assert "93 sites" in page.inner_text("#caption")
    assert "Southwest" in page.inner_text("#caution")
    page.get_by_role("link", name="Southwest", exact=True).click()
    assert page.input_value("#area") == "Southwest"
    page.select_option("#metric", index=1)
    page.select_option("#period", index=2)
    page.select_option("#against", label="B3.2")
    page.click("#monthly summary")
    assert page.locator("#values tbody tr").count() == 12
    audit(page, "regional normals")
    page.select_option("#area", label="West")
    assert "Too few" in page.inner_text("#sample")
    page.click("nav #explore")
    page.click('[data-model="B3.1"]')
    page.wait_for_selector('[data-pass="first"]')
    page.click("#plus")
    assert page.get_attribute("#atlas", "viewBox").endswith("500 305")
    page.click("#resetMap")
    page.click("#next")
    page.click("#prev")
    page.select_option("#state", "PI")
    assert page.locator("#dots circle").count() == 0
    assert page.locator("#results").inner_text() == "8 results"
    page.click("#clear")
    page.select_option("#change", "promoted")
    assert page.locator("#results").inner_text() == "55 results"
    page.click("#clear")
    page.select_option("#grade", "A")
    assert page.locator("#results").inner_text() == "294 results"
    page.click('[data-pass="first"]')
    assert page.locator("#results").inner_text() == "306 results"
    page.click("#clear")
    page.fill("#search", "zzzzzzz")
    assert page.locator("#results").inner_text() == "0 results"
    page.fill("#search", "id106388.par")
    assert page.locator("#dots circle").count() == 1
    if mobile:
        page.locator(".row").first.tap()
    else:
        page.locator("#dots circle").first.click(force=True)
    page.wait_for_selector("#heat button")
    assert (
        page.url
        == base
        + "stations/?collection=us-2027&version=2027.b4.1&station=id106388.par#first"
    )
    assert page.locator('[data-pass="first"]').get_attribute("aria-pressed") == "true"
    page.click('[data-pass="final"]')
    assert page.locator("#heat button").count() == 144
    assert page.locator("#chart svg").count() == int(full)
    audit(page, "station")
    page.focus("#heat button")
    page.keyboard.press("ArrowDown")
    page.keyboard.press("ArrowRight")
    assert page.locator("#heat button:focus").get_attribute("data-index") == "13"
    for direction in ("ArrowRight", "ArrowLeft"):
        for _ in range(11):
            page.keyboard.press(direction)
            assert page.evaluate("""() => {
                const b=document.activeElement;
                const rect=b.getBoundingClientRect();
                return rect.left>=b.closest("tr").querySelector("th").getBoundingClientRect().right-1 &&
                  rect.right<=document.querySelector("#heat").getBoundingClientRect().right+1;
            }""")
    page.select_option("#field", "5")
    page.select_option("#month", "11")
    page.click('[data-pass="first"]')
    assert (
        page.locator("#heat button[aria-pressed=true]").get_attribute("data-index")
        == "71"
    )
    assert page.input_value("#cellCode").startswith(
        "id106388.par/tmax/12@2027.b4.1#first="
    )
    if full:
        page.check("#adjusted")
        page.click("#chart summary")
        assert page.locator("#chart tbody tr").count() == 12
        page.click("#details summary")
        audit(page, "tables")
    page.goto(
        base + "stations/?collection=us-2027&version=2027.b4.1&station=ak505076.par"
    )
    page.wait_for_selector("#heat button")
    assert page.locator("#heat button.gE").count() == 144
    page.goto(
        base + "stations/?collection=us-2027&version=2027.b4.1&station=pi914229.par"
    )
    page.wait_for_selector("#heat button")
    assert page.locator("#heat button.gU").count() == 144
    if full:
        assert page.locator("#details").inner_text().count("—") > 0
    page.click("#compare")
    page.wait_for_selector("#pair")
    page.select_option("#month", "11")
    page.select_option("#field", "11")
    assert (
        page.locator("#pair").inner_text().count("—") > 0
        or page.locator("#pair table").count() == 2
    )
    audit(page, "national")
    page.press("#guide", "Enter")
    page.wait_for_url(base + "guide.htm")
    assert page.locator("nav [aria-current=page]").inner_text() == "Guide"
    audit(page, "guide")
    for summary in page.locator(".article summary").all():
        summary.click()
    audit(page, "expanded guide")
    page.click('nav a[href="about.html"]')
    assert page.locator("nav [aria-current=page]").inner_text() == "About"
    audit(page, "about")
    page.click("#explore")
    page.wait_for_selector("#atlas")
    # Changes still switches views within the same document.
    page.press("#compare", "Enter")
    first = page.locator('main a[href="decisions.html#d22"]').first
    first.wait_for()
    assert page.locator("main:focus").evaluate(
        "el => getComputedStyle(el).outlineStyle === 'none'"
    )
    page.keyboard.press("Tab")
    assert first.evaluate(
        "el => el === document.activeElement && getComputedStyle(el).outlineStyle !== 'none'"
    )
    page.click("#explore")
    page.wait_for_selector("#atlas")


def run(path, full):
    # Emulate a repository subpath without serving its parent or recording requests.
    class Nested(Silent):
        def do_GET(self):
            if not self.path.startswith("/cligen-rs/"):
                return self.send_error(404)
            self.path = self.path[len("/cligen-rs") :]
            super().do_GET()

    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", 0), functools.partial(Nested, directory=path)
    )
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}/cligen-rs/"
    errors = []
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=os.environ.get("CHROMIUM"))
        for mobile, width in [(False, 1366), (True, 390)]:
            page = browser.new_page(
                viewport={"width": width, "height": 900},
                has_touch=mobile,
                is_mobile=mobile,
            )
            page.set_default_timeout(6000)
            page.on("pageerror", lambda _: errors.append("pageerror"))
            page.on(
                "request",
                lambda r: (
                    errors.append("external") if not r.url.startswith(base) else None
                ),
            )
            exercise(page, base, mobile, full, path)
            notebook(page, base, path)
            print("passed", width, "pixels")
        good = "collection=us-2027&version=2027.b4.1&station=id106388.par"
        for bad in [
            good.upper(),
            good.replace("id10", "ID10"),
            good.replace("b4.1", "b4.2"),
            good + "&station=id106388.par",
            good + "&extra=x",
            good.split("&station")[0],
            good.replace("id106388.par", "%252e%252e"),
            good.replace("id", "missing"),
        ]:
            page.goto(base + "stations/?" + bad)
            page.wait_for_selector("h1")
            assert page.locator("h1").inner_text() == "Station archive unavailable"
        if full:
            page.route(
                "**/private/*.json?*",
                lambda route: route.fulfill(status=200, body="{}"),
            )
            page.goto(base + "stations/?" + good)
            page.wait_for_selector("h1")
            assert page.locator("h1").inner_text() == "Station archive unavailable"
        assert not errors, errors[:3]
        print("exact routes and accessibility checks passed", browser.version)
        browser.close()
    server.shutdown()
    server.server_close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("path", type=Path)
    parser.add_argument("--full", action="store_true")
    opts = parser.parse_args()
    run(opts.path, opts.full)
