"use strict";
const $ = (id) => document.getElementById(id);
const esc = (v) =>
  String(v)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
const months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const grades = "ABCDFEU".split("");
const activeGrades = () =>
  ["current", "native"].includes(revised) || location.hash === "#guide"
    ? [...grades.slice(0, 5), "S", "E", "U"]
    : grades;
const names = {
  A: "Closest",
  B: "Close",
  C: "Typical",
  D: "Elevated",
  F: "Highest",
  S: "Single source",
  E: "Historical",
  U: "Unresolved",
  "-": "Too few grids to compare",
};
const src = ["prism", "gridmet", "daymet"],
  products = ["PRISM", "gridMET", "Daymet"];
const num = (n) => n.toLocaleString("en-US");
const fmt = (n, d = 3) =>
  n == null
    ? "—"
    : Number(n).toLocaleString("en-US", { maximumFractionDigits: d });
const pct = (n) => (n == null ? "—" : fmt(n * 100, 2) + "%");
const badge = (g) => `<span class="badge g${g}">${g}</span>`;
function denominator(info) {
  const [d, n, e, u] = info.counts;
  const single = info.cells.split("S").length - 1;
  const missing = info.cells.split("-").length - 1;
  return [
    n ? `${d}/${n} D` : null,
    single ? `${single} S` : null,
    missing ? `${missing} —` : null,
    `${e} E`,
    `${u} U`,
  ]
    .filter(Boolean)
    .join(" · ");
}
let revised = "";
const updated = () =>
  ["current", "native", "reviewed", "prior", "archive"].includes(revised);
const isB38 = () => updated() || revised === "baseline";
const normalPeriod = () => (updated() ? "1996–2025" : "1991–2020");
const versions = [
  ["current", "B3.8 · 1996–2025", "./"],
  ["native", "B3.8 · three-source dew point", "./#native"],
  ["reviewed", "B3.8 · before single-source grading", "./#reviewed"],
  ["prior", "B3.8 · before location review", "./#prior"],
  ["archive", "B3.8 · prior 1996–2025", "./#archive"],
  ["baseline", "B3.8 · 1991–2020", "./#baseline"],
  ["", "B3.1", "./#reference"],
  ["revision", "B3.2", "./#experiment"],
];
const versionId = (key) =>
  key === "current"
    ? data.primary
    : key === "native"
      ? "2027.b6.6"
      : key === "reviewed"
        ? "2027.b6.5"
        : key === "prior"
          ? "2027.b6.4"
          : key === "archive"
            ? "2027.b6.3"
            : key === "baseline"
              ? "2027.b6.2"
              : key === "revision"
                ? "2027.b6.1"
                : data.version;
function versionsNav(s) {
  return (
    '<div class="model-tabs" role="group" aria-label="Station model">' +
    versions
      .filter(
        ([key]) =>
          !["archive", "prior", "reviewed", "native"].includes(key) ||
          revised === key,
      )
      .map(([key, label, home]) => {
        const href = s
          ? s.url.replace(versionId(revised), versionId(key))
          : home;
        const alternate =
          s &&
          ((revised === "revision" && !key) ||
            (!revised && key === "revision"));
        return `<a href="${href}" data-model="${label}" ${alternate ? 'id="otherVersion"' : ""} ${key === revised ? 'aria-current="true"' : ""}>${label}</a>`;
      })
      .join("") +
    "</div>"
  );
}
const passName = (p) =>
  revised
    ? p === "first"
      ? updated()
        ? "B3.8 · 1991–2020"
        : "B3.1 · Reference"
      : isB38()
        ? "B3.8 · " + normalPeriod()
        : "B3.2 · Experiment"
    : p === "first"
      ? "B3a · First"
      : "B3.1 · Selected";
const toggle = () =>
  `<div class="tabs" role="group" aria-label="Estimate pass">${["first", "final"].map((k) => `<button data-pass="${k}" aria-pressed="${k === pass}">${passName(k)}</button>`).join("")}</div>`;
function switchPass(render) {
  document.querySelectorAll("[data-pass]").forEach(
    (b) =>
      (b.onclick = () => {
        pass = b.dataset.pass;
        document
          .querySelectorAll("[data-pass]")
          .forEach((el) =>
            el.setAttribute("aria-pressed", el.dataset.pass === pass),
          );
        render();
      }),
  );
}
const icon = (p) =>
  `<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="${p}"/></svg>`;
const forward = icon("M9 5l7 7-7 7");
let data,
  pass = location.hash === "#first" ? "first" : "final",
  mapData;
const stationPath = (s) => s.url + (pass === "first" ? "#first" : "");
document.querySelector(".skip").onclick = (e) => {
  e.preventDefault();
  $("main").focus();
  $("main").scrollIntoView();
};
function legend() {
  return `<div class="legend">${activeGrades()
    .map((g) => `<span>${badge(g)} ${names[g]}</span>`)
    .join("")}</div>`;
}
// FSWEPP2 rockclim-control.js PRISM_PPT_LEGEND_BINS, inclusive lower limits in inches.
const prismScale = [
  [0, "#660000"],
  [4, "#B33000"],
  [8, "#E65C00"],
  [12, "#FF9900"],
  [16, "#FFCC00"],
  [20, "#FFFF00"],
  [24, "#CCFF00"],
  [28, "#80FF00"],
  [32, "#00FF00"],
  [36, "#00FF80"],
  [40, "#00FFFF"],
  [50, "#33CCFF"],
  [60, "#3366FF"],
  [70, "#0000FF"],
  [80, "#7F00FF"],
  [100, "#FF00FF"],
  [120, "#FF66FF"],
  [140, "#FFB3FF"],
  [160, "#FFE6FF"],
];
const noRainData = "#78858b";
function precipColor(mm) {
  if (mm == null) return noRainData;
  return prismScale.findLast(([inch]) => mm >= inch * 25.4)[1];
}
function stationPrecipitation(s) {
  const fileTotal = s.final.filePrecipMm;
  const mm =
    fileTotal ??
    (s.normals?.every((row) => row[0] != null)
      ? s.normals.reduce((sum, row) => sum + row[0], 0)
      : null);
  const text =
    mm == null
      ? "No annual total"
      : fmt(mm, 1) + " mm" + (fileTotal != null ? " H" : "");
  return {
    color: precipColor(mm),
    text,
    label: `${s.name} · ${s.state} · ${text}`,
  };
}
function precipLegend() {
  const stops = prismScale.map(([inch, color], i) => {
    const next = prismScale[i + 1];
    const limit = fmt(inch * 25.4, 1);
    const range = next
      ? limit + " to under " + fmt(next[0] * 25.4, 1)
      : limit + " or more";
    return `<span style="--color:${color}" title="${range} mm"><span>${limit}${next ? "" : "+"}</span></span>`;
  });
  return `<div class="rain-key"><div>Annual total (mm) · PRISM colors <span style="--color:${noRainData}">No data</span></div><div class="rain-scale" aria-hidden="true">${stops.join("")}</div></div>`;
}
const overlayTabs = `<div class="tabs" role="tablist" aria-label="Station map">
  <button role="tab" id="agreementTab" aria-selected="true" aria-controls="mapPanel">Station agreement</button>
  <button role="tab" id="precipTab" aria-selected="false" aria-controls="mapPanel" tabindex="-1">Annual precipitation</button>
</div>`;
async function resource(path, digest) {
  const response = await fetch(digest ? `${path}?v=${digest}` : path);
  if (!response.ok) throw Error("Missing resource");
  const bytes = await response.arrayBuffer();
  if (digest) {
    const hash = await crypto.subtle.digest("SHA-256", bytes);
    const actual = Array.from(new Uint8Array(hash), (b) =>
      b.toString(16).padStart(2, "0"),
    ).join("");
    if (actual !== digest) throw Error("Digest mismatch");
  }
  return JSON.parse(new TextDecoder().decode(bytes));
}
function heading(label, title, note, tools = "") {
  return `<div class="heading"><div><div class="eyebrow">${label}</div><h1>${title}</h1><p>${note}</p></div>${tools}</div>`;
}
const active = (id) => $(id).setAttribute("aria-current", "page");
const options = (entries) =>
  entries.map(([k, v]) => `<option value="${k}">${v}</option>`).join("");
function experiment(s) {
  const prior = s.prior;
  const selected =
    revised === "archive"
      ? (s.archive ?? prior)
      : revised === "reviewed"
        ? (s.reviewed ?? prior)
        : revised === "prior"
          ? prior
          : s[revised];
  return {
    ...s,
    ...selected.location,
    url: s.url.replace(data.version, versionId(revised)),
    first: updated() ? s.baseline : s.final,
    normals: selected.normals,
    estimates: selected.estimates,
    final: selected,
    change: selected.change,
  };
}
function explore(center) {
  const stations = revised ? data.stations.map(experiment) : data.stations;
  active("explore");
  const states = [...new Set(data.stations.map((s) => s.state))].sort();
  $("main").innerHTML =
    heading(
      normalPeriod() +
        (updated() ? " · Updated 30-year normals" : " · Comparison period"),
      "Station explorer",
      isB38()
        ? `B3.8 · Explore 2,765 US records or <a href="regions.html">compare regional normals</a>. ${updated() ? "Updated grades exclude changes between 15-year periods. <a href='decisions.html#d21'>Why grades changed</a>." : "Grade changes compare B3.1 and B3.8."}`
        : revised
          ? 'B3.2 excludes Daymet precipitation. <a href="decisions.html#d07">Read the experiment</a>.'
          : "B3.1 · Original reference. Compare the two early estimates.",
      versionsNav(),
    ) +
    (!revised ? toggle() : "") +
    `<form id="filters" class="filters">
    <label class="search">Search stations<div>${icon("M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0ZM15 15l6 6")}<input id="search" type="search" placeholder="Station name, code or filename" autocomplete="off"></div></label>
    <label>State or territory<select id="state"><option value="">All locations</option>${options(states.map((s) => [s, s]))}</select></label>
    <label>Agreement<select id="grade"><option value="">All grades</option>${options(activeGrades().map((g) => [g, g + " · " + names[g]]))}</select></label>
    <label>Grade change<select id="change"><option value="">All changes</option>${options(["promoted", "demoted", "unchanged", "retained", ...(["current", "native"].includes(revised) ? ["coverage"] : [])].map((s) => [s, s[0].toUpperCase() + s.slice(1)]))}</select></label>
    <button type="button" class="plain" id="clear">Reset filters</button></form>
    <div class="overview"><section class="panel mapcard"><div class="panelhead${isB38() ? " overlay-head" : ""}">${isB38() ? overlayTabs : "<h2>Station agreement</h2>"}<span class="minor" id="shown"></span></div>
    <div class="map" ${isB38() ? 'id="mapPanel" role="tabpanel" aria-labelledby="agreementTab"' : ""}><svg id="atlas" role="img" tabindex="0" aria-label="Station locations by agreement. Choose a marker or use the equivalent list. Drag or use arrow keys to pan."></svg>
    <div class="mapcontrols"><button id="plus" aria-label="Zoom in">+</button><button id="minus" aria-label="Zoom out">−</button>
    <button id="resetMap" aria-label="Restore map extent">${icon("M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6")}</button></div>
    <div id="tip" hidden></div></div><div id="mapLegend">${legend()}</div><p class="caption" id="coverage"></p></section>
    <section class="panel directory"><div class="panelhead"><h2>Station list</h2><span class="count" id="results" role="status"></span></div>
    <div class="rows" id="rows"></div><div class="pager"><button id="prev" aria-label="Previous stations">←</button><span id="page"></span><button id="next" aria-label="Next stations">→</button></div></section></div>
    <div class="strip"><div><strong>How to read agreement</strong><p>Lower discrepancy is better. C is typical for the fixed B3.1 reference. Agreement does not measure independent accuracy.</p></div><a href="./#guide">View methods ${forward}</a></div>`;
  let rain = false;
  let page = 0,
    items = [],
    size = 6;
  const map = drawAtlas(
    mapData,
    (s) => location.assign(new URL(stationPath(s), document.baseURI)),
    { showNames: true, centerKey: center?.key },
  );
  function show() {
    const total = Math.ceil(items.length / size);
    $("page").textContent = total
      ? `Page ${page + 1} of ${num(total)}`
      : "No matches";
    $("prev").disabled = page === 0;
    $("next").disabled = page + 1 >= total;
    $("rows").innerHTML =
      items
        .slice(page * size, (page + 1) * size)
        .map(
          (s) =>
            `<a class="row" href="${stationPath(s)}">${badge(s[pass].grade)}<span><strong>${esc(s.name)}, ${s.state}</strong><small>${s.key} &nbsp;·&nbsp; ${rain ? s.precip.text : denominator(s[pass])}</small></span>${forward}</a>`,
        )
        .join("") ||
      '<p class="empty">No station matches. Try a different name or reset the filters.</p>';
  }
  function filter() {
    const q = $("search").value.trim().toLowerCase();
    items = stations.filter(
      (s) =>
        (!$("state").value || s.state === $("state").value) &&
        (!$("grade").value || s[pass].grade === $("grade").value) &&
        (!$("change").value || s.change === $("change").value) &&
        [s.name, s.key, s.state].join(" ").toLowerCase().includes(q),
    );
    page = 0;
    show();
    $("results").textContent = num(items.length) + " results";
    draw(false);
  }
  function draw(preserveView) {
    const mapped = map(items, rain ? "precip" : pass, preserveView);
    $("shown").textContent = num(mapped) + " mapped";
    $("coverage").textContent =
      (mapped < items.length
        ? items.length -
          mapped +
          " Pacific records with conflicting coordinates appear in the list only. "
        : "") +
      (rain
        ? "Totals require 12 months. H marks totals that include months from the 2015 collection."
        : "D counts severe warnings. S means one source, E historical and U unresolved.");
  }
  if (isB38())
    setupTabs(".overlay-head", (button) => {
      rain = button.id === "precipTab";
      if (rain) for (const s of stations) s.precip ??= stationPrecipitation(s);
      $("mapPanel").setAttribute("aria-labelledby", button.id);
      $("atlas").setAttribute(
        "aria-label",
        `Station locations by ${rain ? "annual precipitation" : "agreement"}. Choose a marker or use the equivalent list. Drag or use arrow keys to pan.`,
      );
      $("mapLegend").innerHTML = rain ? precipLegend() : legend();
      show();
      draw(true);
    });
  $("filters").onsubmit = (e) => {
    e.preventDefault();
    if (items.length === 1) $("rows").querySelector("a").click();
  };
  $("clear").onclick = () => {
    $("filters").reset();
    filter();
    $("search").focus();
  };
  $("search").oninput = filter;
  for (const id of ["state", "grade", "change"]) $(id).onchange = filter;
  $("prev").onclick = () => {
    page--;
    show();
  };
  $("next").onclick = () => {
    page++;
    show();
  };
  switchPass(filter);
  filter();
  if (center) {
    const missing = center.state === "PI";
    if (missing) {
      page = Math.floor(items.findIndex((s) => s.key === center.key) / size);
      show();
    }
    const target = missing ? $("rows") : $("atlas");
    target.scrollIntoView({ block: "center" });
  }
}
function changes() {
  active("compare");
  const n = data.national;
  const card = (
    report,
    title,
  ) => `<section class="panel padded"><h2>${title}</h2>
   <div class="metrics">${["promoted", "demoted", "unchanged", "retained", "coverage"].map((k) => `<div><b>${num(report.changes[k] || 0)}</b><small>${{ unchanged: "Same grade", retained: "Same E / U", coverage: "E / U changes" }[k] || k}</small></div>`).join("")}</div>
   <table><thead><tr><th>Grade</th><th>First</th><th>Selected</th><th>Net</th></tr></thead><tbody>${grades
     .map((g) => {
       const a = report.first[g] || 0,
         b = report.final[g] || 0;
       return `<tr><th>${badge(g)} ${names[g]}</th><td>${num(a)}</td><td>${num(b)}</td><td>${b > a ? "+" : ""}${num(b - a)}</td></tr>`;
     })
     .join("")}</tbody></table></section>`;
  $("main").innerHTML =
    heading(
      "B3.8 · Updated 30-year normals",
      "National changes",
      `We moved the window forward five years and included <a href="decisions.html#d22">sparse wet days</a> in the updated normals. We also <a href="decisions.html#d23">reviewed station locations</a> and <a href="decisions.html#d24">used each grid’s full record</a>. These averages give equal weight to ${num(data.windows.sites)} stations with all 12 months estimated in both periods. <a href="regions.html">Compare regions and individual grids</a>.`,
    ) +
    `<section class="panel padded"><h2>Annual climate at matched stations</h2>
    ${wrapTable(
      ["Measure", "1991–2020", "1996–2025", "Change"],
      data.windows.annual
        .map(
          ([before, after], i) =>
            `<tr><th scope="row">${normalLabels[i]} (${normalUnits[i]})</th><td>${fmt(before, 1)}</td><td>${fmt(after, 1)}</td><td>${after > before ? "+" : ""}${fmt(after - before, 2)}</td></tr>`,
        )
        .join(""),
    )}
    <p class="minor">The two windows share 25 years. The sample can underrepresent dry areas. Each station counts equally, regardless of the area it represents.</p></section>
    <h2>Earlier comparison · B3.1 to B3.8 on 1991–2020</h2>
    <p>These results hold the period fixed and change the model. Promotions mean closer agreement under the original grading rules. They do not measure accuracy.</p>
    <div class="metrics panel padded" id="current-change">${["promoted", "demoted", "unchanged", "retained"].map((k) => `<div><b>${num(data.movement[k])}</b><small>${{ unchanged: "Same grade", retained: "Same E / U", promoted: "Promoted", demoted: "Demoted" }[k]}</small></div>`).join("")}</div>
    <p class="note">The 1991–2020 B3.8 snapshot required all three grids for precipitation. At 55 stations more months now use historical values. The Versions page has the complete B3.8 comparison file.</p>
    <h2>Earlier comparison · B3a to B3.1</h2>
    <div class="two">${card(n.stations, "Stations")}${card(n.slots, "Parameter-months")}</div>
    <p class="note">Shared evidence across both passes. ${n.changed_denominators} station denominators changed. Promotions and demotions exclude E and U. Map filters never affect this report.</p>
    <div class="pickers"><label>Parameter<select id="field">${fieldOptions()}</select></label><label>Month<select id="month">${options(months.map((m, i) => [i, m]))}</select></label></div><div id="pair" class="two"></div><p class="note"><a href="decisions.html#d07">Next comparison · B3.1 to B3.2 without Daymet precipitation</a></p>`;
  function pair() {
    const r = n.months.find(
      (r) =>
        r.field === data.fields[+$("field").value][0] &&
        r.month === +$("month").value + 1,
    );
    $("pair").innerHTML =
      card(r, "Field-month changes") +
      `<section class="panel padded"><h2>Mean absolute discrepancies</h2>
      <p class="minor">Common evidence · score in screening units, other values in ${data.fields[+$("field").value][2]}.</p>
      <table><thead><tr><th>Measure</th><th>Pairs</th><th>First</th><th>Selected</th></tr></thead><tbody>
      ${["score", "error", "split", "terrain"].map((k, i) => `<tr><th>${["B3 score", "Fit error", "Period shift", "Terrain effect"][i]}</th>${r.absolute[k].map((v) => "<td>" + fmt(v, 5) + "</td>").join("")}</tr>`).join("")}</tbody></table>
      <p>— indicates missing evidence or fewer than ten pairs. Zero terrain effect can mean no adjustment was applied.</p></section>`;
  }
  $("field").onchange = $("month").onchange = pair;
  pair();
}
function fieldOptions() {
  return options(data.fields.map((f, i) => [i, f[1]]));
}
function guide() {
  active("guide");
  $("main").innerHTML =
    heading(
      "Methods &nbsp; / &nbsp; US 2027",
      "How to read the station grades",
      "The atlas compares weather estimates across sources and time periods. Even close agreement can’t guarantee accuracy.",
    ) +
    `<article class="panel padded article">
    <h2>Which years do the estimates represent?</h2>
    <p>The explorer opens on <strong>1996–2025</strong>, the latest 30 complete calendar years for this release. Choose <a href="./#baseline">B3.8 · 1991–2020</a> to see the earlier estimate for the same model. The two periods share 25 years. We replaced 1991–1995 with 2021–2025 and updated <a href="decisions.html#d22">how we handle rare precipitation</a>. The <a href="decisions.html#d23">location review</a> also changed where we sampled the grids at 65 stations. <a href="decisions.html#d18">Why we changed periods</a>.</p>
    <h2>Start with the regional picture</h2>
    <p><a href="regions.html">Compare regional normals</a> to see how much precipitation falls and how many days are wet. B3.8 estimates the total from PRISM and gridMET, adjusts how often wet spells start and continue, then divides the total by the expected wet days. Daymet helps estimate occurrence and the spread and skew of wet-day amounts. We also use it for the total where it’s the only grid.</p>
    <h2>Read a station</h2>
    <p>Open a station on the <a href="./">map</a>. The letter beside <strong>Station agreement</strong> tells you how often its estimates raised a severe warning. Stations with an A have the lowest warning rates. C is typical, and F marks the highest rates.</p>
    ${legend()}
    <p>Each square represents one measure in one month. <strong>S</strong> means a single source provided the estimate. A station marked S has estimates but no comparisons. At other stations, only squares with at least two comparable sources count toward the warning rate.</p>
    <p><strong>E</strong> means we kept the historical value. <strong>U</strong> means the station identity or location is unresolved. A dash means no grid supplied a directly comparable statistic. We exclude all three from the warning rate.</p>
    <p class="note"><strong>Example &nbsp; 12/120 D · 12 S · 12 E · 0 U</strong><br>Of 120 comparable estimates, 12 had a severe warning (D). That’s 10%, which earns a <strong>B</strong>. Twelve other estimates have a single source and 12 retain historical values.</p>

    <h2>Check the month you care about</h2>
    <p>In 2027.b6.7, 1,160 of the 1,251 stations graded A have at least one F among the 144 monthly estimates. For a recent fire, check the station location and the months when rain or snow matters at your site. The <a href="releases.html">station files</a> still use historical storm intensity, timing and wind.</p>
    <p>In <strong>Monthly agreement</strong>, select a square or use the arrow keys. Try <strong>Wet-day mean</strong> under <strong>Jul</strong> to see how closely the estimates agree on the average amount of precipitation on wet days in July.</p>
    <p>To discuss a grade, right-click its square or a value in the monthly comparison table. You can also select a square and choose <strong>Copy cell code</strong>. For example, <code>id106388.par/p_mean/01@2027.b6.7=D</code> identifies January’s wet-day mean for that station and version. The letter is the agreement grade. A <code>#first</code> suffix on the version identifies the earlier pass.</p>
    <p>Suppose you see <strong>Agreement D → C</strong>. The differences were larger than usual in the first calculation (D) and typical in the second (C). The comparison is always with the same measure and month at other stations. For the updated normals, the arrow runs from the earlier B3.8 period to the new one. The new grades exclude changes between 15-year periods and local fit errors, so a better grade alone cannot show a gain in accuracy.</p>
    <p><strong>B3 screen</strong> is the original check for problems such as a large elevation mismatch or too little evidence. The station warning rate counts D flags here. A D in the heatmap alone doesn’t count.</p>

    <h2>How well do estimates match observations?</h2>
    <p>For 1991–2020 we could compare precipitation with gauges at 249 stations using the primary wet-day rule. <a href="observations.html">See which observations we used and how we calculated fit errors</a>, including a worked example.</p>

    <h2>What changed between estimates?</h2>
    <p>The explorer opens on B3.8. Switch to B3.1 for the original reference or B3.2 for the experiment excluding Daymet precipitation. On the reference page, First and Selected refer to B3a and B3.1. <a href="releases.html#weights">Compare source weights by version</a>.</p>
    <p>On <a href="./#changes">National changes</a>, a promotion means a move toward A and a demotion means a move toward F. Changes involving E or U appear separately because they describe which estimates are available.</p>

    <details><summary>What do the weather measures mean?</summary>
    <p>A <strong>wet day</strong> has more than 0 mm of precipitation. The wet-day mean averages amounts on those days only. <strong>Wet after dry</strong> is the chance of a wet day following a dry one. A value of 0.30 means 30%. <strong>Wet after wet</strong> asks the same question after a wet day.</p>
    <p>Maximum and minimum temperatures are averages of daily highs and lows. <strong>SD</strong> (standard deviation) describes how much daily values vary around the average. A high positive <strong>skew</strong> means a few unusually wet days stand out.</p>
    <p>In the local charts, 2015 and 2027 identify station collections. The years behind the 2015 values are unknown. A dash or gap means data are unavailable. A zero terrain effect can mean no adjustment was made.</p></details>

    <details><summary>What can trigger a B3 warning?</summary>
    <p>For 1996–2025 we check the range across grids and the size of the terrain adjustment. A shift between 1996–2010 and 2011–2025 carries no penalty. Starting with 2027.b6.6, a single source gets S. Earlier snapshots keep their original grades and could show A with only one grid. The 1991–2020 grades still include period shifts and available development station errors.</p>
    <p>We divide each available difference by a scale for that measure and use the largest absolute result as the score. A score above 2 triggers a <strong>D</strong>. So does a difference of at least 100 m between the reported station elevation and the terrain map (NED).</p>
    <p>A <strong>C</strong> can flag a score above 1, a location concern, a missing comparison between periods or just one source. The remaining estimates receive <strong>B</strong>, or <strong>A</strong> for scores at or below 0.5 with at least 24 years of matched observations for that month.</p></details>

    <details><summary>Where are the grade cutoffs?</summary>
    <p>For stations, use the first limit that includes the share of severe warnings. The limits are <strong>A</strong> 1/16 (6.25%), <strong>B</strong> 1/9 (11.11%), <strong>C</strong> 29/144 (20.14%) and <strong>D</strong> 13/48 (27.08%). Anything higher earns <strong>F</strong>. Only the displayed percentages are rounded.</p>
    <p>For each heatmap square, we compare the B3 score with the 10th, 30th, 70th and 90th percentiles for that measure and month in the selected version (B3.1). Lower scores mean closer agreement. A score exactly on a cutoff gets the better grade. All versions keep these cutoffs.</p></details>

    <details><summary>How do the three weather grids contribute?</summary>
    <p>In B3a and B3.1, Daymet supplies half the starting weight for precipitation. PRISM and gridMET share some of their inputs, so they split the other half. Their shares change from 25% each in First (B3a) to 37.5% for PRISM and 12.5% for gridMET in Selected (B3.1).</p>
    <p>In the local view, <strong>Mass</strong> is the starting weight. The <strong>Effective</strong> share also accounts for how often each grid recorded the relevant event, such as a wet day or a day following a dry one.</p>
    <p>Elevation adjustments change average highs and lows by at most 0.6 °C per grid. For dew point we combine 75% PRISM and 25% gridMET. We use either grid alone where necessary and Daymet where neither is available. <a href="dewpoint.html">Compare these estimates with NOAA measurements</a>. We use each grid’s own 1996–2025 series. Daymet keeps February 29 and omits December 31 in leap years.</p></details>

    <h2>Follow the research</h2>
    <p>The <a href="daymet.html">Daymet investigation</a> shows why we tested another precipitation estimate. The <a href="decisions.html">decision log</a> explains what worked, what failed and why the releases remain provisional.</p>
    <h2>About this version</h2>
    <p>These estimates are provisional. Two sources can agree because they use the same observations. We still need independent checks to say how far an estimate might be from actual conditions. Those checks and the weather generator review (A4d) remain on hold.</p>
    <p class="minor">US 2027 · ${data.primary} · ${data.policy}. Station links identify the exact collection, version and filename. Island maps use separate scales. Boundaries come from US Atlas 3.0.1, based on US Census geography. <a href="US-Atlas-LICENSE.txt">Map license</a>.</p></article>`;
}
const fieldTitle = (i, m) => data.fields[i][1] + " · " + months[m];
const wrapTable = (head, body) =>
  `<div class="scroll" tabindex="0" role="region" aria-label="${head.join(" · ")}"><table><thead><tr>${head.map((x) => "<th>" + x + "</th>").join("")}</tr></thead><tbody>${body}</tbody></table></div>`;
function trendSegment(x1, y1, x2, y2, historical, width) {
  return `<path d="M${x1} ${y1} L${x2} ${y2}" ${historical ? 'stroke-width="1.6" stroke-dasharray="5 4"' : 'stroke-width="' + width + '"'} />`;
}
function monthlyPlot(
  label,
  unit,
  values,
  m,
  styles = ["#006852"],
  labels = [],
  retained,
  whiskers,
) {
  const all = values.flat().filter((v) => v !== null);
  if (whiskers)
    for (const bar of whiskers) if (bar) all.push(bar.low, bar.high);
  if (!all.length) return "<p>No monthly data available.</p>";
  const min = Math.min(...all),
    max = Math.max(...all),
    pad = (max - min || 1) * 0.1;
  const low = min - pad,
    high = max + pad;
  const x = (i) => 87 + i * 43,
    y = (v) => 22 + (174 * (high - v)) / (high - low);
  const points = values
    .map((series, k) => {
      if (retained && k === values.length - 1) {
        let segments = "",
          markers = "";
        series.forEach((v, i) => {
          if (v == null) return;
          if (series[i - 1] != null)
            segments += trendSegment(
              x(i - 1),
              y(series[i - 1]),
              x(i),
              y(v),
              retained[i] || retained[i - 1],
              3.5,
            );
          const source = retained[i] ? "2015 historical" : labels[k];
          markers += `<circle cx="${x(i)}" cy="${y(v)}" r="${i === m ? 5.5 : 4}" fill="${retained[i] ? "white" : styles[k]}" stroke-width="2"><title>${source} · ${months[i]} · ${fmt(v, 5)} ${unit}</title></circle>`;
        });
        const stems =
          whiskers
            ?.map((bar, i) => {
              if (!bar) return "";
              const top = y(bar.high),
                bottom = y(bar.low),
                cx = x(i);
              const tick = (grade, yPos, halfWidth) =>
                `<path class="g${grade}" stroke="var(--color)" vector-effect="non-scaling-stroke" d="M${cx - halfWidth} ${yPos}h${2 * halfWidth}"/>`;
              return `<g class="whisker g${bar.grade}" stroke="var(--color)" stroke-width="1">
                <title>${months[i]} · ${bar.description}</title>
                <path vector-effect="non-scaling-stroke" d="M${cx} ${top}V${bottom}"/>
                ${tick("A", top, 6)}
                ${tick("A", y(bar.ab), 4)}
                ${tick("B", y(bar.bc), 4)}
                ${tick("D", y(bar.cd), 4)}
                ${tick("F", y(bar.df), 4)}
                ${tick("F", bottom, 6)}
              </g>`;
            })
            .join("") ?? "";
        return `<g stroke="${styles[k]}" fill="none">${segments}${markers}${stems}</g>`;
      }
      let path = "";
      series.forEach((v, i) => {
        if (v != null)
          path += (series[i - 1] == null ? "M" : "L") + x(i) + " " + y(v);
      });
      return `<g stroke="${styles[k]}" stroke-width="${k === values.length - 1 ? 3.5 : 2}" fill="none"><path d="${path}" stroke-dasharray="${k === 0 && values.length > 1 ? "6 4" : "none"}"/>${series.map((v, i) => (v === null ? "" : `<circle cx="${x(i)}" cy="${y(v)}" r="${i === m ? 4 : 2.5}" fill="white"><title>${labels[k] ? labels[k] + " · " : ""}${months[i]} · ${fmt(v, 5)} ${unit}</title></circle>`)).join("")}</g>`;
    })
    .join("");
  return `<div class="panelhead"><h2>${label}</h2><span class="minor">${unit}</span></div>
    <div class="plot"><svg viewBox="0 0 590 232" role="img" aria-label="Monthly ${label}. Numeric equivalents follow.">
    ${[0, 1, 2, 3, 4]
      .map((i) => {
        const v = low + (i * (high - low)) / 4;
        return `<path d="M69 ${y(v)} H575" stroke="#dce4e5"/><text x="62" y="${y(v) + 4}" text-anchor="end">${fmt(v, 2)}</text>`;
      })
      .join("")}
    <rect x="${x(m) - 16}" y="14" width="32" height="191" fill="#e4f5ee"/>
    ${points}${months.map((name, i) => `<text x="${x(i)}" y="222" text-anchor="middle">${name}</text>`).join("")}</svg></div>`;
}
const twoDecimals = new Intl.NumberFormat("en-US", {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});
const parameterValue = (value) =>
  value == null ? "—" : twoDecimals.format(value);
function comparisonPlot(
  field,
  m,
  labels,
  values,
  note,
  expanded,
  retained,
  whiskers,
) {
  const mark = (i, k) =>
    retained?.[i] && k === values.length - 1 && values[k][i] != null
      ? ' <sup title="2015 historical">H</sup>'
      : "";
  const [, label, unit] = data.fields[field];
  const styles = ["#5c677c", "#1974bb", "#7844b6", "#ae510a", "#006852"];
  const table = wrapTable(
    ["Month", ...labels],
    months
      .map(
        (name, i) =>
          `<tr${i === m ? ' aria-current="true"' : ""}><th scope="row">${name}</th>${values.map((v, k) => "<td>" + parameterValue(v[i]) + mark(i, k) + "</td>").join("")}</tr>`,
      )
      .join(""),
  );
  return (
    monthlyPlot(label, unit, values, m, styles, labels, retained, whiskers) +
    `<div class="series"><strong>${months[m]}</strong>${labels.map((name, k) => `<button type="button" data-line="${k}" aria-pressed="true" style="--series:${styles[k]}">${name} <b>${fmt(values[k][m])}${mark(m, k)}</b></button>`).join("")}</div>
    <p class="caption">Select a label to hide or show its line. ${note}</p>
    <details${expanded ? " open" : ""}><summary>Monthly data table · ${unit}</summary>${table}</details>`
  );
}
function chart(rows, field, m, adjusted) {
  const keys = [
    "historical",
    ...src.map((s) => (adjusted ? s + "_adjusted" : s)),
    pass + "_value",
  ];
  return comparisonPlot(
    field,
    m,
    ["2015", ...products, "2027"],
    keys.map((k) => rows.map((r) => r[k])),
    `${passName(pass)} · ${adjusted ? "Adjusted" : "Raw"} grid values. Gaps indicate missing data. E uses 2015.`,
    false,
  );
}
function diagnostics(r, doc, unit) {
  const terms = ["score", "error", "split", "terrain"];
  return `<div class="two"><section class="panel padded"><h2>Source contributions</h2>
    <p class="minor">Depth moments and transitions use event-weighted contributions. Mass is the source’s initial share.</p>
    ${wrapTable(["Grid", "Raw", "Adjusted", "Mass", "Effective"], src.map((s, i) => `<tr><th>${products[i]}</th><td>${fmt(r[s])}</td><td>${fmt(r[s + "_adjusted"])}</td><td>${pct(r[pass + "_mass_" + s])}</td><td>${pct(r[pass + "_weight_" + s])}</td></tr>`).join(""))}
    <p class="minor">${r.grids} direct grid(s) · ${r.years} complete instances · ${num(r.days)} days · ${unit}. ${r.reason === "estimate" ? "" : esc(r.reason.replaceAll("_", " ")) + " · Zero mass means no active blend."}</p>
    <details><summary>Terrain and grid support</summary>${wrapTable(["Source", "Cell", "Height (m)", "Offset (m)", "Distance (km)"], doc.grids.map((g, i) => `<tr><th>${products[i]}</th><td>${esc(g.cell || g.status)}</td><td>${fmt(g.elevation, 1)}</td><td>${fmt(r[src[i] + "_dz"], 1)}</td><td>${fmt(g.distance)}</td></tr>`).join(""))}
    <p>Offset is reported height minus product elevation. A grid can cover a location without supplying this field.</p></details></section>
    <section class="panel padded"><h2>Pass comparison</h2>
    ${wrapTable(["Measure", "First", "Selected"], [["value", "Value (" + unit + ")"], ["grade", "Agreement"], ["flag", "B3 screen"], ...terms.map((t, i) => [t, ["Score", "Fit error", "Period shift", "Terrain effect"][i]])].map(([k, n]) => `<tr><th>${n}</th>${["first", "final"].map((v) => "<td>" + (["flag", "grade"].includes(k) ? r[v + "_" + k] : fmt(r[v + "_" + k], 5)) + "</td>").join("")}</tr>`).join(""))}
    <p class="minor">Grid range ${fmt(r.spread)} ${unit} · matched fit instances ${fmt(r.fit_years)}. Score is dimensionless. — means unavailable. A zero adjustment does not establish agreement.</p></section></div>`;
}
const normalLabels = [
  "Precipitation",
  "Wet days",
  "Mean daily high",
  "Mean daily low",
];
const normalUnits = ["mm", "days", "°C", "°C"];

// Both 30-year windows include eight leap days.
const monthDays = [31, 28 + 8 / 30, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const seasonalTabs = ["Precipitation", "Temperature"];
const seasonalColors = ["#145fa6", "#007156", "#b34716", "#145fa6"];

function annual(values, field) {
  if (values.includes(null)) return "—";
  const value =
    field < 2
      ? values.reduce((sum, v) => sum + v, 0)
      : values.reduce((sum, v, i) => sum + v * monthDays[i], 0) /
        (365 + 8 / 30);
  return fmt(value, 1) + " " + normalUnits[field];
}

function seasonalRows(normals, historical) {
  if (!historical) return normals;
  const fields = Object.fromEntries(
    data.fields.map(([key], i) => [key, i * 12]),
  );
  return normals.map((row, month) => {
    if (!row.includes(null)) return row;
    const value = (key) => historical[fields[key] + month];
    const wet =
      (monthDays[month] * value("wd")) / (1 - value("ww") + value("wd"));
    const legacy = [wet * value("p_mean"), wet, value("tmax"), value("tmin")];
    return row.map((v, field) => v ?? legacy[field]);
  });
}

function seasonalPlot(tab, rows, normals) {
  const fields = [2 * tab, 2 * tab + 1];
  const series = fields.map((field) => rows.map((row) => row[field]));
  const extent = series.flat().filter((v) => v != null);
  if (!extent.length) return "<p>No monthly data available.</p>";
  const low = tab ? 5 * Math.floor(Math.min(...extent) / 5) : 0;
  const upper = (max) => low + 4 * Math.max(1, Math.ceil((max - low) / 4));
  const highs = tab
    ? [upper(Math.max(...extent))]
    : [upper(Math.max(...series[0].filter((v) => v != null))), 31];
  const x = (i) => 75 + 40 * i;
  const y = (fraction) => 220 - 195 * fraction;
  const axes = Array.from({ length: 5 }, (_, i) => {
    const tick = y(i / 4);
    return (
      `<path d="M58 ${tick} H532" stroke="#dce4e5"/>` +
      highs
        .filter((_, k) => k === 0 || i === 0 || i === 4)
        .map(
          (high, k) =>
            `<text x="${k ? 540 : 50}" y="${tick + 5}" text-anchor="${k ? "start" : "end"}" fill="${tab ? "#394e54" : seasonalColors[k]}">${fmt(low + ((high - low) * i) / 4, 1)}</text>`,
        )
        .join("")
    );
  }).join("");
  // Paint wet days first so precipitation stays visible at crossings.
  const layers = tab ? [0, 1] : [1, 0];
  const lines = layers
    .map((k) => {
      const values = series[k],
        field = fields[k],
        color = seasonalColors[field],
        wetDays = field === 1,
        halfSize = wetDays ? 3 : 4;
      const height = (v) => y((v - low) / (highs[tab ? 0 : k] - low));
      let segments = "",
        markers = "";
      values.forEach((v, i) => {
        if (v == null) return;
        const retained = normals[i][field] == null;
        if (i && values[i - 1] != null) {
          const dashed = retained || normals[i - 1][field] == null;
          segments += trendSegment(
            x(i - 1),
            height(values[i - 1]),
            x(i),
            height(v),
            dashed,
            wetDays ? 1.8 : 3,
          );
        }
        const marker = k
          ? `rect x="${x(i) - halfSize}" y="${height(v) - halfSize}" width="${2 * halfSize}" height="${2 * halfSize}"`
          : `circle cx="${x(i)}" cy="${height(v)}" r="4.5"`;
        markers += `<${marker} fill="${wetDays || retained ? "white" : color}" stroke-width="${wetDays ? 1.5 : 2}"><title>${months[i]} · ${normalLabels[field]} · ${fmt(v, 1)} ${normalUnits[field]} · ${retained ? "2015 historical" : "B3.8"}</title></${k ? "rect" : "circle"}>`;
      });
      return `<g stroke="${color}">${segments}${markers}</g>`;
    })
    .join("");
  const keys = fields
    .map(
      (field, k) =>
        `<span style="color:${seasonalColors[field]}"><span aria-hidden="true">${field === 1 ? "□" : k ? "■" : "●"}</span> ${normalLabels[field]}${field === 1 ? "" : " (" + normalUnits[field] + ")"}</span>`,
    )
    .join("");
  return `<div class="axis-keys">${keys}</div><div class="plot"><svg viewBox="0 0 590 260" role="img" aria-label="${tab ? "Mean daily high and low in degrees Celsius" : "Precipitation in mm on the left and wet days on the right"}. Monthly values follow in the table.">
    ${axes}${lines}${months.map((name, i) => `<text x="${x(i)}" y="249" text-anchor="middle">${name}</text>`).join("")}</svg></div>`;
}

function currentNormals(s, comparison) {
  if (!s.normals)
    return '<p class="note">No B3.8 station file is available for this unresolved record.</p>';
  const rows = seasonalRows(s.normals, comparison?.historical);
  const missing = s.normals.some((row) => row.includes(null));
  const available = seasonalTabs.map((_, tab) =>
    rows.some((r) => r[2 * tab] != null),
  );
  const first = available.indexOf(true);
  if (first < 0)
    return '<p class="note">This station retains historical values for all four measures. No B3.8 normals are available.</p>';
  const tabs = seasonalTabs
    .map((name, i) => {
      const history = months.filter(
        (_, m) => s.normals[m][2 * i] == null && rows[m][2 * i] != null,
      );
      const source =
        history.length === 12
          ? "2015 only"
          : history.length === 1
            ? history[0] + " from 2015"
            : history.length + " months from 2015";
      const file = history.length
        ? `<span class="indicators">Station file · ${source}</span>`
        : "";
      const indicators = [2 * i, 2 * i + 1]
        .map(
          (field) =>
            `<span>${normalLabels[field]}<strong>${annual(
              rows.map((r) => r[field]),
              field,
            )}</strong></span>`,
        )
        .join("");
      return `<button role="tab" id="season-tab-${i}" aria-controls="season-panel-${i}" aria-selected="${i === first}" tabindex="${i === first ? 0 : -1}" ${available[i] ? "" : "disabled"}>${name}<span class="indicators">${indicators}</span>${file}</button>`;
    })
    .join("");
  const panels = seasonalTabs
    .map(
      (_, i) =>
        `<div id="season-panel-${i}" role="tabpanel" aria-labelledby="season-tab-${i}" tabindex="0" ${i === first ? "" : "hidden"}>${seasonalPlot(i, rows, s.normals)}</div>`,
    )
    .join("");
  const historyNote = comparison
    ? "Dashed lines and H mark retained 2015 values. Their period is unknown. Station file figures include those months."
    : "A dash marks a retained historical month. Annual values require all 12 estimated months.";
  return `<section class="panel padded station-normals">
  <div class="panelhead"><h2>B3.8 station summary · ${normalPeriod()}</h2><a href="regions.html">Compare regions</a></div>
  <div class="two"><div><div class="annual" role="tablist" aria-label="Annual station values">${tabs}</div>
  <div id="seasonal">${panels}</div>
  ${missing ? `<p class="minor">${historyNote}</p>` : ""}</div>
  <div>${wrapTable(["Month", "Precip. (mm)", "Wet days", "High (°C)", "Low (°C)"], rows.map((row, i) => `<tr><th scope="row">${months[i]}</th>${row.map((x, f) => `<td>${fmt(x, 1)}${x != null && s.normals[i][f] == null ? ' <sup title="2015 historical">H</sup>' : ""}</td>`).join("")}</tr>`).join(""))}
  <p class="minor">Wet days have more than 0 mm of precipitation. Annual temperatures are weighted by days in each month. ${updated() ? '<a href="decisions.html#d18">Years used</a>.' : ""}</p></div></div></section>`;
}
function setupTabs(selector, activate) {
  const tabs = Array.from(
    document.querySelectorAll(selector + " [role=tab]:enabled"),
  );
  function select(button) {
    for (const tab of tabs) {
      const selected = tab === button;
      tab.tabIndex = selected ? 0 : -1;
      tab.setAttribute("aria-selected", selected);
      if (!activate) $(tab.getAttribute("aria-controls")).hidden = !selected;
    }
    activate?.(button);
  }
  tabs.forEach((tab, i) => {
    tab.onclick = () => select(tab);
    tab.onkeydown = (event) => {
      const next = {
        ArrowLeft: (i + tabs.length - 1) % tabs.length,
        ArrowRight: (i + 1) % tabs.length,
        Home: 0,
        End: tabs.length - 1,
      }[event.key];
      if (next == null) return;
      event.preventDefault();
      select(tabs[next]);
      tabs[next].focus();
    };
  });
}
const whiskerHint = `<details id="whiskerHelp">
  <summary>How to read the whiskers</summary>
  <p>Each whisker shows the full range of agreement among reference stations for that parameter and month. The green top cap marks the strongest agreement and the red bottom cap marks the weakest.</p>
  <p>Compare the candidate marker with its own whisker. Higher means closer agreement. A candidate can fall outside the caps if its sources agree more or less closely than at any reference station.</p>
  <p>The stem matches the monthly grade. The four short ticks separate the grades, from A at the top to F at the bottom. A marker exactly on a tick gets the better grade.</p>
  <p>These are not confidence intervals. The caps show agreement on the chart’s scale. They do not predict a range of weather values or the size of an error.</p>
  <p id="whiskerReading"></p>
</details>`;

function parameterChart(s, field, month, comparison, offsets) {
  if (!s.normals) return "";
  if (!s.estimates)
    return '<p class="note">This preview has no B3.8 parameter download. See <a href="releases.html">Versions</a> for availability.</p>';
  const [, label, unit] = data.fields[field];
  const monthly = (values) => values.slice(12 * field, 12 * field + 12);
  const series = monthly(s.estimates);
  if (comparison) {
    const grids =
      comparison[revised === "current" ? "2027.b6.6" : versionId(revised)] ??
      (revised === "reviewed" ? comparison["2027.b6.4"] : null) ??
      comparison["2027.b6.3"];
    const historical = monthly(comparison.historical);
    const retained = series.map(
      (_, i) => s.final.flags[12 * field + i] === "E",
    );
    const candidate = series.map((v, i) => (retained[i] ? historical[i] : v));
    const whiskers =
      offsets &&
      monthly(offsets).map((offset, i) => {
        if (!offset || series[i] == null) return null;
        // Reflect the discrepancy offsets around the candidate so agreement increases upward.
        const [lower, upper, rank] = offset;
        const index = 12 * field + i;
        const [min, max, scale] = data.agreementRanges[index];
        const [p10, p30, p70, p90] = data.limits[index];
        const ab = series[i] - lower,
          df = series[i] - upper;
        const high = ab + (p10 - min) * scale,
          low = df - (max - p90) * scale;
        return {
          low,
          high,
          grade: s.final.cells[index],
          ab,
          bc: ab - (p30 - p10) * scale,
          cd: df + (p90 - p70) * scale,
          df,
          description: `Whisker caps at ${parameterValue(low)} and ${parameterValue(high)} ${unit}. ${fmt(100 - rank, 1)}% of reference stations had weaker agreement.`,
        };
      });
    if ($("whiskerReading"))
      $("whiskerReading").textContent = whiskers
        ? `${fieldTitle(field, month)} · ${whiskers[month]?.description ?? "No agreement grade for this month."}`
        : "";
    let omitted = false;
    if (field < 5 && s.final.sparse) {
      for (const month of Object.keys(s.final.sparse)) {
        if (retained[month - 1]) continue;
        historical[month - 1] = null;
        omitted = true;
      }
    }
    return comparisonPlot(
      field,
      month,
      ["2015", "Daymet", "gridMET", "PRISM", "B3.8"],
      [
        historical,
        monthly(grids.daymet),
        monthly(grids.gridmet),
        monthly(grids.prism),
        candidate,
      ],
      `The thick line shows B3.8 alongside unadjusted grids for ${normalPeriod()}. The dashed 2015 line covers an unknown period.${omitted ? " Gaps in the 2015 line mark months estimated from sparse wet days." : ""}${retained.includes(true) ? " Open markers, thin dashed segments and H show where B3.8 retains 2015 values." : ""}`,
      true,
      retained,
      whiskers,
    );
  }
  if (series.every((v) => v == null))
    return '<p class="note">This parameter retains historical values in all 12 months.</p>';
  return (
    monthlyPlot(label, unit, [series], month) +
    `<div class="series"><strong>${months[month]} · B3.8</strong> ${series[month] == null ? "Historical value retained" : fmt(series[month], 5) + " " + unit}</div>
    ${wrapTable(["Month", label + " (" + unit + ")"], months.map((name, i) => `<tr${i === month ? ' aria-current="true"' : ""}><th scope="row">${name}</th><td>${parameterValue(series[i])}</td></tr>`).join(""))}
    <p class="minor">Printed B3.8 estimates in the units shown. A dash marks a retained historical value.</p>`
  );
}
async function stationView(s) {
  active("explore");
  let field = 0,
    m = 0,
    adjusted = false,
    doc = null,
    rows = [];
  const comparison =
    isB38() && s.comparison
      ? await resource("comparisons/" + s.key + ".json", s.comparison)
      : null;
  if (data.full && !revised) {
    doc = await resource("private/" + s.id + ".json", s.sha);
    if (
      doc.par !== s.key ||
      doc.identity.version !== data.version ||
      doc.identity.collection !== data.collection
    )
      throw Error("Identity mismatch");
    rows = doc.slots.map((r) =>
      Object.fromEntries(doc.columns.map((k, i) => [k, r[i]])),
    );
  }
  document.title = s.name + " · CLIGEN";
  const warning =
    s.warning === "candidate"
      ? "No location warning"
      : s.warning.replaceAll("|", " · ").replaceAll("_", " ");
  const offsets = comparison?.disagreement?.[revised];
  const home = versions.find(([k]) => k === revised)[2];
  const back = new URL(home, document.baseURI);
  back.searchParams.set("center", s.key);
  $("main").innerHTML =
    `<a class="back" href="${esc(back.href)}">← All stations</a>
    <p class="note">${versionId(revised)} · ${isB38() ? "B3.8 provisional station model · " + normalPeriod() : revised ? "B3.2 experiment without Daymet precipitation" : "B3.1 provisional reference"}</p>` +
    heading(
      '<span class="filename">' + s.key + "</span>",
      esc(s.name) + ", " + s.state,
      `${s.lat}°, ${s.lon}° &nbsp; · &nbsp; Reported ${fmt(s.height, 1)} m &nbsp; · &nbsp; NED ${fmt(s.ned[0], 1)} m (range ${fmt(s.ned[1], 1)} – ${fmt(s.ned[2], 1)} m)`,
      versionsNav(s),
    ) +
    (isB38() ? currentNormals(s, comparison) : toggle()) +
    `<div class="facts panel"><div id="ratio"></div><div><span class="minor">Location review</span><strong>${esc(warning)}</strong><small>${s.warning.split("|").includes("elevation") ? "Elevation override · difference ≥100 m" : "No elevation override"}${s.reason === "preserved_metadata" ? "" : " · Unresolved · " + esc(s.reason)}</small></div>
    <div><span class="minor">${updated() ? "1991–2020 → 1996–2025" : isB38() ? "B3.1 → B3.8" : revised ? "Reference → experiment" : "First → selected"}</span><strong>${esc(s.change)}</strong><small>${updated() ? "No station-specific fit errors" : revised ? "Rain inputs changed" : "Same support"} · independence unproven</small></div>
    <button id="copy">Copy station link</button><span class="sr" id="copyStatus" role="status"></span></div>
    <div class="stationgrid"><section class="panel padded"><div class="panelhead"><h2>Monthly agreement</h2><span class="minor">12 fields × 12 months</span></div>
    <p class="minor">Select a grade or use the arrow keys. Right-click a grade or press Ctrl+C or ⌘C to copy its code.</p>
    <div class="heatwrap" id="heat"></div>${legend()}
    <div class="cell-copy"><input id="cellCode" aria-label="Agreement cell code" readonly><button id="copyCell">Copy cell code</button></div>
    <span class="minor" id="cellStatus" role="status"></span></section>
    <div><div class="panel padded"><div class="panelhead"><h2 id="selected"></h2><span id="cellGrade"></span></div>
      <p id="cellNote" aria-live="polite" class="minor"></p>
      <div class="pickers"><label>Parameter<select id="field">${fieldOptions()}</select></label><label>Month<select id="month">${options(months.map((name, i) => [i, name]))}</select></label></div>
      ${offsets ? '<label class="check whisker-toggle"><input id="whiskers" type="checkbox"> Show typical agreement across stations</label>' : ""}
      <div id="chart"></div>${offsets ? whiskerHint : ""}${doc ? '<label class="check"><input type="checkbox" id="adjusted"> Show terrain-adjusted grids</label>' : isB38() ? "" : '<p class="note">Summary view · See Versions for snapshot availability. Detailed source charts are available for the reference in the local archive.</p>'}</div></div></div>
    <div id="details"></div>
    <details class="panel padded versions"><summary>Station grade evidence · both passes</summary>
    ${wrapTable(["Pass", "Grade", "D counted", "Compared", "History", "Unresolved", ...(s.final.direct ? ["Single source", "No comparator"] : [])], ["first", "final"].map((v) => `<tr><th>${passName(v)}</th><td>${badge(s[v].grade)}</td>${[...s[v].counts, ...(s.final.direct ? [s[v].cells.split("S").length - 1, s[v].cells.split("-").length - 1] : [])].map((n) => "<td>" + n + "</td>").join("")}</tr>`).join(""))}
    <p>The station grade uses the share of D flags among eligible estimates. Starting with 2027.b6.6 only estimates with two or more sources count. Version ${versionId(revised)} · ${data.policy}.</p>
    ${doc ? '<p class="digests">Parameter SHA-256 · ' + s.sha + "<br>Database SHA-256 · " + data.identity.database_sha256 + "</p>" : ""}</details>
    <p class="note">Agreement is relative to B3.1. Original B3 screening warnings use a different scale. <a href="./#guide">Review the method</a>.</p>`;
  if ($("seasonal")) setupTabs(".annual");
  $("copy").onclick = async () => {
    const url = new URL(stationPath(s), document.baseURI).href;
    try {
      await navigator.clipboard.writeText(url);
      $("copy").textContent = "Link copied";
      $("copyStatus").textContent = "Station link copied";
    } catch {
      const input = document.createElement("input");
      input.readOnly = true;
      input.setAttribute("aria-label", "Station link");
      input.value = url;
      $("copy").replaceWith(input);
      input.select();
    }
  };
  const hiddenLines = new Set();
  function updateLine(button) {
    const index = +button.dataset.line;
    const visible = !hiddenLines.has(index);
    button.setAttribute("aria-pressed", visible);
    const line = $("chart").querySelectorAll("svg g")[index];
    if (line) line.style.display = visible ? "" : "none";
  }
  $("chart").onclick = (event) => {
    const button = event.target.closest("button[data-line]");
    if (!button) return;
    const index = +button.dataset.line;
    if (hiddenLines.has(index)) hiddenLines.delete(index);
    else hiddenLines.add(index);
    updateLine(button);
  };
  function detail(focus = false) {
    const i = field * 12 + m,
      info = s[pass],
      code = info.cells[i];
    const sources = s.grids.filter(
      (g) =>
        (field !== 11 || g === "prism") &&
        !(
          revised === "revision" &&
          pass === "final" &&
          field < 5 &&
          g === "daymet"
        ) &&
        !(isB38() && field === 3 && g === "gridmet"),
    );
    const version = versionId(revised) + (pass === "first" ? "#first" : "");
    $("cellCode").value =
      `${s.key}/${data.fields[field][0]}/${String(m + 1).padStart(2, "0")}@${version}=${code}`;
    $("cellStatus").textContent = "";
    $("field").value = field;
    $("month").value = m;
    $("selected").textContent = fieldTitle(field, m);
    $("cellGrade").innerHTML = badge(code);
    const support = field < 5 ? info.sparse?.[m + 1] : null;
    const count = info.direct
      ? Number(info.direct[i])
      : (support?.direct?.[field] ?? sources.length);
    $("cellNote").textContent =
      `${count} ${support ? "comparable" : "direct"} grid(s) · B3 screen ${info.flags[i]} · Agreement ${s.first.cells[i]} → ${s.final.cells[i]} · ${names[code]}.`;
    if (code === "E") $("cellNote").textContent += " Historical value retained.";
    if (code === "U") $("cellNote").textContent += " Unresolved. No replacement.";
    if (code === "S")
      $("cellNote").textContent +=
        " No agreement grade. A second source is needed for comparison.";
    if (code === "-") $("cellNote").textContent += " No agreement grade.";
    if (
      revised === "current" &&
      field === 11 &&
      count &&
      s.grids.includes("daymet") &&
      s.grids.length > 1
    )
      $("cellNote").textContent += " Daymet is shown for comparison only.";
    if (support) {
      $("cellNote").textContent +=
        " Sparse wet days (PRISM / gridMET / Daymet) " +
        support.counts
          .map((n, j) => (s.grids.includes(src[j]) ? n : "—"))
          .join(" / ") +
        ".";
      if (support.constant)
        $("cellNote").textContent +=
          " Only one wet amount. SD and skew are encoded as zero.";
      if (support.gridmet_ww && field === 3)
        $("cellNote").textContent += " Only gridMET had a preceding wet day.";
    }
    document.querySelectorAll("#heat button").forEach((b, j) => {
      b.tabIndex = i === j ? 0 : -1;
      b.setAttribute("aria-pressed", i === j);
      if (i === j && focus) {
        b.focus();
        const left =
          b.closest("tr").querySelector("th").getBoundingClientRect().right + 5;
        const right = $("heat").getBoundingClientRect().right - 5;
        const rect = b.getBoundingClientRect();
        if (rect.left < left) $("heat").scrollLeft -= left - rect.left;
        if (rect.right > right) $("heat").scrollLeft += rect.right - right;
      }
    });
    const tableOpen = $("chart").querySelector("details")?.open;
    if (isB38()) {
      $("chart").innerHTML = parameterChart(
        s,
        field,
        m,
        comparison,
        $("whiskers")?.checked ? offsets : null,
      );
    } else if (doc) {
      $("chart").innerHTML = chart(
        rows.slice(field * 12, field * 12 + 12),
        field,
        m,
        adjusted,
      );
      $("details").innerHTML = diagnostics(rows[i], doc, data.fields[field][2]);
    }
    $("chart").querySelectorAll("button[data-line]").forEach(updateLine);
    const table = $("chart").querySelector("details");
    if (table && tableOpen !== undefined) table.open = tableOpen;
  }
  function render() {
    const info = s[pass];
    history.replaceState(null, "", new URL(stationPath(s), document.baseURI));
    $("ratio").innerHTML =
      `${badge(info.grade)}<div><strong>Station agreement</strong><small>${denominator(info)}</small></div>`;
    $("heat").innerHTML =
      `<table><thead><tr><th>Field</th>${months.map((n) => `<th>${n}</th>`).join("")}</tr></thead><tbody>${data.fields
        .map(
          (f, j) =>
            `<tr><th scope="row">${f[1]}</th>${months
              .map((n, k) => {
                const i = j * 12 + k,
                  g = info.cells[i];
                return `<td><button class="g${g}" aria-label="${fieldTitle(j, k)}, agreement ${g}, B3 screen ${info.flags[i]}" data-index="${i}">${g}</button></td>`;
              })
              .join("")}</tr>`,
        )
        .join("")}</tbody></table>`;
    detail();
  }
  async function copyCell() {
    const input = $("cellCode"),
      status = $("cellStatus"),
      value = input.value;
    try {
      await navigator.clipboard.writeText(value);
      if (input.value === value) status.textContent = "Copied " + value;
    } catch {
      if (input.value !== value) return;
      input.select();
      status.textContent =
        "Clipboard unavailable. Copy the selected code manually.";
    }
  }
  $("copyCell").onclick = copyCell;
  function selectGrade(e) {
    const b = e.target.closest("button[data-index]");
    if (!b) return;
    field = Math.floor(+b.dataset.index / 12);
    m = +b.dataset.index % 12;
    detail(true);
    if (e.type === "contextmenu") {
      e.preventDefault();
      copyCell();
    }
  }
  $("heat").onclick = selectGrade;
  $("heat").oncontextmenu = selectGrade;
  $("chart").oncontextmenu = (e) => {
    const row = e.target.closest("tbody tr");
    if (!row) return;
    e.preventDefault();
    const scroll = row.closest(".scroll").scrollLeft;
    m = row.sectionRowIndex;
    detail();
    $("chart").querySelector(".scroll").scrollLeft = scroll;
    copyCell();
  };
  $("heat").onkeydown = (e) => {
    if (!e.target.closest("button")) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c") {
      e.preventDefault();
      copyCell();
      return;
    }
    const delta = {
      ArrowDown: [1, 0],
      ArrowUp: [-1, 0],
      ArrowRight: [0, 1],
      ArrowLeft: [0, -1],
    }[e.key];
    if (delta) {
      e.preventDefault();
      field = Math.min(11, Math.max(0, field + delta[0]));
      m = Math.min(11, Math.max(0, m + delta[1]));
      detail(true);
    }
  };
  if (offsets) $("whiskers").onchange = () => detail();
  $("field").onchange = () => {
    field = +$("field").value;
    detail();
  };
  $("month").onchange = () => {
    m = +$("month").value;
    detail();
  };
  if (doc)
    $("adjusted").onchange = () => {
      adjusted = $("adjusted").checked;
      detail();
    };
  switchPass(render);
  render();
}
async function route() {
  try {
    if (!data)
      data = await resource("catalog.json", document.body.dataset.catalog);
    $("mode").textContent =
      (data.full ? "Local full view" : "Summary view") + " · " + data.version;
    document
      .querySelectorAll("nav a")
      .forEach((el) => el.removeAttribute("aria-current"));
    const q = new URLSearchParams(location.search);
    revised =
      q.get("version") === data.primary
        ? "current"
        : q.get("version") === "2027.b6.6"
          ? "native"
          : q.get("version") === "2027.b6.5"
            ? "reviewed"
            : q.get("version") === "2027.b6.4"
              ? "prior"
              : q.get("version") === "2027.b6.3"
                ? "archive"
                : q.get("version") === "2027.b6.2"
                  ? "baseline"
                  : q.get("version") === "2027.b6.1"
                    ? "revision"
                    : "";
    if (/\/stations\/(index\.html)?$/.test(location.pathname)) {
      pass = !isB38() && location.hash === "#first" ? "first" : "final";
      if (
        q.size !== 3 ||
        q.get("collection") !== data.collection ||
        (!revised && q.get("version") !== data.version)
      )
        throw Error("Invalid route");
      const s = data.stations.find((s) => s.key === q.get("station"));
      if (!s) throw Error("Unknown filename");
      if (revised) {
        $("mode").textContent = "Summary view · " + versionId(revised);
        await stationView(experiment(s));
      } else await stationView(s);
    } else if (
      q.size &&
      (q.size !== 1 || !q.has("center") ||
        !versions.some(([, , home]) => home === "./" + location.hash))
    ) {
      throw Error("Unknown route");
    } else if (location.hash === "#changes") {
      document.title = "National changes · CLIGEN";
      $("mode").textContent = "B3.8 · 1996–2025 and 1991–2020";
      changes();
    } else if (location.hash === "#guide") {
      document.title = "Methods · CLIGEN";
      $("mode").textContent = "Methods · " + data.primary;
      guide();
    } else {
      document.title = "Station explorer · CLIGEN";
      revised =
        location.hash === "#experiment"
          ? "revision"
          : location.hash === "#native"
            ? "native"
            : location.hash === "#reviewed"
              ? "reviewed"
              : location.hash === "#prior"
                ? "prior"
                : location.hash === "#archive"
                  ? "archive"
                  : location.hash === "#baseline"
                    ? "baseline"
                    : ["#reference", "#first"].includes(location.hash)
                      ? ""
                      : "current";
      if (revised)
        $("mode").textContent = "Summary view · " + versionId(revised);
      pass = !isB38() && location.hash === "#first" ? "first" : "final";
      if (!mapData) mapData = await resource("states.json");
      let center;
      if (q.has("center")) {
        const key = q.get("center");
        center = data.stations.find((s) => s.key === key);
        if (!center) throw Error("Unknown station");
        history.replaceState(null, "", location.pathname + location.hash);
      }
      explore(center);
    }
  } catch {
    $("main").innerHTML =
      '<h1>Station archive unavailable</h1><p>Check the exact collection, version, filename and local files. No alternate version was loaded.</p><a href="./">Browse the station index</a>';
  }
}
window.addEventListener("hashchange", () => {
  if (location.hash !== "#main") {
    route();
    $("main").focus();
    window.scrollTo(0, 0);
  }
});
route();
