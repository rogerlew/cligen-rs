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
const names = {
  A: "Closest",
  B: "Close",
  C: "Typical",
  D: "Elevated",
  F: "Highest",
  E: "Historical",
  U: "Unresolved",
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
  return `${d}/${n} D · ${e} E · ${u} U`;
}
let revised = "";
const isB38 = () => revised === "current" || revised === "baseline";
const normalPeriod = () => (revised === "current" ? "1996–2025" : "1991–2020");
const versions = [
  ["current", "B3.8 · 1996–2025", "./"],
  ["baseline", "B3.8 · 1991–2020", "./#baseline"],
  ["", "B3.1", "./#reference"],
  ["revision", "B3.2", "./#experiment"],
];
const versionId = (key) =>
  key === "current"
    ? data.primary
    : key === "baseline"
      ? "2027.b6.2"
      : key === "revision"
        ? "2027.b6.1"
        : data.version;
function versionsNav(s) {
  return (
    '<div class="model-tabs" role="group" aria-label="Station model">' +
    versions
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
      ? revised === "current"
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
const coverageLabels = {
  T: "All estimated",
  R: "Mixed",
  E: "Historical only",
  U: "Unresolved",
};
// The evidence files keep the B3.11 band codes. Only the display changes.
const spreadGrades = { N: "A", M: "B", W: "C", V: "D", S: "S", E: "E", U: "U" };
const ungraded = { S: "One grid", E: "Historical", U: "Unresolved" };
const spreadLabels = {
  A: "Narrow",
  B: "Moderate",
  C: "Wide",
  D: "Very wide",
  ...ungraded,
};
const stationLabels = {
  A: "≥70%",
  B: "60–<70%",
  C: "50–<60%",
  D: "<50%",
  ...ungraded,
};
const gradeMark = (grade) => ({ S: "—", E: "H", U: "?" })[grade] || grade;
const gradeBadge = (grade) =>
  `<span class="badge g${grade}">${gradeMark(grade)}</span>`;
const cellGrade = (info, i) => spreadGrades[info.bands?.[i] ?? "U"];
function stationAgreement(info) {
  const codes = info.bands;
  if (!codes) return { grade: "U", text: ungraded.U };
  const total = (codes.match(/[NMWV]/g) || []).length;
  if (!total) {
    const grade = codes.includes("S") ? "S" : "E";
    return { grade, text: ungraded[grade] };
  }
  const close = (codes.match(/[NM]/g) || []).length;
  const grade =
    10 * close >= 7 * total
      ? "A"
      : 10 * close >= 6 * total
        ? "B"
        : 10 * close >= 5 * total
          ? "C"
          : "D";
  return {
    grade,
    text: `${close}/${total} A or B · ${fmt((100 * close) / total, 1)}%`,
  };
}
const cellFragment = (field, month) =>
  "#" + data.fields[field][0] + "-" + String(month + 1).padStart(2, "0");
const directionLabels = {
  "+": "Higher",
  "-": "Lower",
  "=": "Unchanged",
  "?": "Unavailable",
};
const arrows = { "+": "↑", "-": "↓", "=": "=", "?": "–" };
function supportLegend(labels, counts) {
  return `<div class="legend spread-grades">${Object.entries(labels)
    .map(
      ([key, label]) =>
        `<span>${gradeBadge(key)} ${label}${counts ? ` <b>${num(counts[key] || 0)}</b>` : ""}</span>`,
    )
    .join("")}</div>`;
}
function coverage(info) {
  const [, estimated, history, unresolved] = info.counts;
  const status = unresolved ? "U" : !estimated ? "E" : history ? "R" : "T";
  const text = unresolved
    ? "Unresolved"
    : `${estimated} estimated · ${history} historical`;
  return { status, text };
}
function locationStatus(s) {
  return s.warning === "candidate" ? "clear" : "review";
}
function legend() {
  return `<div class="legend">${grades.map((g) => `<span>${badge(g)} ${names[g]}</span>`).join("")}</div>`;
}
async function resource(path, digest) {
  const response = await fetch(path);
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
  return {
    ...s,
    url: s.url.replace(data.version, versionId(revised)),
    first: revised === "current" ? s.baseline : s.final,
    normals: s[revised].normals,
    estimates: s[revised].estimates,
    final: s[revised],
    change: s[revised].change,
  };
}
function explore() {
  const stations = revised ? data.stations.map(experiment) : data.stations;
  const modern = isB38();
  if (modern)
    for (const s of stations) {
      s.coverage = coverage(s.final);
      s.agreement = stationAgreement(s.final);
    }
  active("explore");
  const states = [...new Set(data.stations.map((s) => s.state))].sort();
  $("main").innerHTML =
    heading(
      normalPeriod() +
        (revised === "current"
          ? " · Updated 30-year normals"
          : " · Comparison period"),
      "Station explorer",
      isB38()
        ? 'B3.8 · Explore 2,765 US records or <a href="regions.html">compare regional normals</a>. Choose a station near your site with similar terrain.'
        : revised
          ? 'B3.2 excludes Daymet precipitation. <a href="decisions.html#d07">Read the experiment</a>.'
          : "B3.1 · Original reference. Compare the two early estimates.",
      versionsNav(),
    ) +
    (!revised ? toggle() : "") +
    `<form id="filters" class="filters">
    <label class="search">Search stations<div>${icon("M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0ZM15 15l6 6")}<input id="search" type="search" placeholder="Station name, code or filename" autocomplete="off"></div></label>
    <label>State or territory<select id="state"><option value="">All locations</option>${options(states.map((s) => [s, s]))}</select></label>
    ${
      modern
        ? `<label>Coverage<select id="coverageFilter"><option value="">All records</option>${options(Object.entries(coverageLabels))}</select></label>
    <label>Location review<select id="change"><option value="">Any status</option><option value="clear">No warning</option><option value="review">Check location</option></select></label>`
        : `<label>Agreement<select id="grade"><option value="">All grades</option>${options(grades.map((g) => [g, g + " · " + names[g]]))}</select></label>
    <label>Grade change<select id="change"><option value="">All changes</option>${options(["promoted", "demoted", "unchanged", "retained"].map((s) => [s, s[0].toUpperCase() + s.slice(1)]))}</select></label>`
    }
    <button type="button" class="plain" id="clear">Reset filters</button></form>
    <div class="overview${modern ? " spread-grades" : ""}"><section class="panel mapcard"><div class="panelhead"><h2>${modern ? "Grid agreement" : "Station agreement"}</h2><span class="minor" id="shown"></span></div>
    ${
      modern
        ? `<div class="map-metric">
    <label>Map by<select id="mapField" form="filters"><option value="">Overall station grade</option>${options(data.fields.slice(0, 11).map((f, i) => [i, f[1]]))}</select></label>
    <label>Month<select id="mapMonth" form="filters"><option value="">All months</option>${options(months.map((n, i) => [i, n]))}</select></label>
    <label>Grade<select id="grade" form="filters"><option value="">All grades</option>${options(Object.keys(spreadLabels).map((g) => [g, ungraded[g] || g]))}</select></label>
    </div><div id="mapLegend"></div>`
        : ""
    }
    <div class="map"><svg id="atlas" role="img" tabindex="0" aria-label="Station locations by agreement. Choose a marker or use the equivalent list. Arrow keys pan after zooming."></svg>
    <div class="mapcontrols"><button id="plus" aria-label="Zoom in">+</button><button id="minus" aria-label="Zoom out">−</button>
    <button id="resetMap" aria-label="Restore map extent">${icon("M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6")}</button></div>
    <div id="tip" hidden></div></div>${modern ? "" : legend()}<p class="caption" id="coverage"></p></section>
    <section class="panel directory"><div class="panelhead"><h2>Station list</h2><span class="count" id="results" role="status"></span></div>
    <div class="rows" id="rows"></div><div class="pager"><button id="prev" aria-label="Previous stations">←</button><span id="page"></span><button id="next" aria-label="Next stations">→</button></div></section></div>
    <div class="strip"><div>${modern ? "<strong>Choosing a climate</strong><p>A means closer grid agreement. The grids share inputs, so agreement alone cannot establish accuracy. Check elevation, location and coverage separately. Climate shifts never lower a grade.</p>" : "<strong>Archived agreement</strong><p>C is typical for the fixed B3.1 reference. Agreement does not measure independent accuracy.</p>"}</div><a href="./#guide">View methods ${forward}</a></div>`;
  let page = 0,
    items = [],
    size = 6;
  let fragment = "";
  const map = drawAtlas(mapData, (s) =>
    location.assign(new URL(stationPath(s) + fragment, document.baseURI)),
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
            `<a class="row" href="${stationPath(s) + fragment}">${modern ? gradeBadge(s.mapped.grade) : badge(s[pass].grade)}<span><strong>${esc(s.name)}, ${s.state}</strong><small>${s.key} &nbsp;·&nbsp; ${modern ? s.mapped.text : denominator(s[pass])}</small>${modern && locationStatus(s) === "review" ? "<small>Check location</small>" : ""}</span>${forward}</a>`,
        )
        .join("") ||
      '<p class="empty">No station matches. Try a different name or reset the filters.</p>';
  }
  function chooseMetric() {
    const field = $("mapField").value;
    const overall = field === "";
    $("mapMonth").disabled = overall;
    $("mapMonth").options[0].disabled = !overall;
    if (overall) $("mapMonth").value = "";
    else if (!$("mapMonth").value) $("mapMonth").value = "0";
    const m = +$("mapMonth").value;
    fragment = overall ? "" : cellFragment(+field, m);
    for (const s of stations) {
      const grade = overall
        ? s.agreement.grade
        : cellGrade(s.final, +field * 12 + m);
      const text = overall
        ? s.agreement.text
        : `${months[m]} · ${spreadLabels[grade]}`;
      s.mapped = {
        grade,
        text,
        label: `${s.name}, ${s.state} · ${gradeMark(grade)} · ${text}${locationStatus(s) === "review" ? " · Check location" : ""}`,
      };
    }
  }
  function filter() {
    const q = $("search").value.trim().toLowerCase();
    items = stations.filter(
      (s) =>
        (!$("state").value || s.state === $("state").value) &&
        (!$("grade").value ||
          (modern ? s.mapped : s[pass]).grade === $("grade").value) &&
        (!modern ||
          !$("coverageFilter").value ||
          s.coverage.status === $("coverageFilter").value) &&
        (!$("change").value ||
          (modern ? locationStatus(s) : s.change) === $("change").value) &&
        [s.name, s.key, s.state].join(" ").toLowerCase().includes(q),
    );
    page = 0;
    show();
    $("results").textContent = num(items.length) + " results";
    if (modern) {
      const counts = {};
      for (const s of items)
        counts[s.mapped.grade] = (counts[s.mapped.grade] || 0) + 1;
      const meaning = fragment
        ? "Grid spread · " + spreadLimits(+$("mapField").value)
        : "Station grades use the percentage of comparable monthly cells graded A or B.";
      $("mapLegend").innerHTML =
        '<div class="caption">' +
        meaning +
        "</div>" +
        supportLegend(fragment ? spreadLabels : stationLabels, counts);
    }
    const mapped = map(items, modern ? "mapped" : pass);
    $("shown").textContent = num(mapped) + " mapped";
    $("coverage").textContent =
      (mapped < items.length
        ? items.length -
          mapped +
          " Pacific records with conflicting coordinates appear in the list only. "
        : "") +
      (modern
        ? fragment
          ? "Monthly grades compare the range across grids for the selected measure. Open a station to see the same month."
          : "Counts include all matching records. Only cells with at least two grids contribute to the station grade."
        : "D is the original severe flag count over estimated months. E is historical and U unresolved.");
  }
  $("filters").onsubmit = (e) => {
    e.preventDefault();
    if (items.length === 1) $("rows").querySelector("a").click();
  };
  $("clear").onclick = () => {
    $("filters").reset();
    if (modern) chooseMetric();
    filter();
    $("search").focus();
  };
  if (modern) {
    chooseMetric();
    $("coverageFilter").onchange = filter;
    $("mapField").onchange = $("mapMonth").onchange = () => {
      chooseMetric();
      filter();
    };
  }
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
      `We kept B3.8 fixed and moved the window forward five years. These averages give equal weight to ${num(data.windows.sites)} stations with all 12 months estimated in both periods. <a href="regions.html">Compare regions and individual grids</a>.`,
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
    <h2>Why a period shift no longer lowers a grade</h2>
    <p>Of 37,722 monthly F grades in 1996–2025, 18,537 crossed the old limit solely because the estimate differed between the two halves of the record. The <a href="decisions.html#d19">new display</a> separates that change from grid spread. The comparisons below preserve the original grades for research.</p>
    <h2>Earlier comparison · B3.1 to B3.8 on 1991–2020</h2>
    <p>These results hold the period fixed and change the model. Promotions mean closer agreement under the original grading rules. They do not measure accuracy.</p>
    <div class="metrics panel padded" id="current-change">${["promoted", "demoted", "unchanged", "retained"].map((k) => `<div><b>${num(data.movement[k])}</b><small>${{ unchanged: "Same grade", retained: "Same E / U", promoted: "Promoted", demoted: "Demoted" }[k]}</small></div>`).join("")}</div>
    <p class="note">B3.8 requires all three grids for precipitation. At 55 stations more months now use historical values. The Versions page has the complete B3.8 comparison file.</p>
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
      "Choosing a station for your site",
      "The atlas compares weather estimates across sources and time periods. Even close agreement can’t guarantee accuracy.",
    ) +
    `<article class="panel padded article">
    <h2>Which years do the estimates represent?</h2>
    <p>The explorer opens on <strong>1996–2025</strong>, the latest 30 complete calendar years for this release. Choose <a href="./#baseline">B3.8 · 1991–2020</a> to see the earlier estimate for the same model. The two periods share 25 years. We replaced 1991–1995 with 2021–2025 and kept the model settings fixed. <a href="decisions.html#d18">Why we changed periods</a>.</p>
    <h2>Start with the regional picture</h2>
    <p><a href="regions.html">Compare regional normals</a> to see how much precipitation falls and how many days are wet. B3.8 estimates the total from PRISM and gridMET, adjusts how often wet spells start and continue, then divides the total by the expected wet days. Daymet still helps estimate occurrence and the spread and skew of wet-day amounts.</p>
    <h2>Check location and coverage</h2>
    <p>For a recent fire, start with the updated period. On the <a href="./">map</a>, find nearby stations with similar elevation and terrain. The location filter flags problems such as an offset between the station coordinates and the observation site. Check the size of that offset and the local elevation range on the station page.</p>
    <h2>Compare station grades</h2>
    <p>The default map counts monthly cells graded A or B and divides by the number with at least two grids. For example, 84 out of 120 is 70%, a station A. One-grid, historical and unresolved cells receive no grade. Check the denominator, especially when comparing stations with different coverage.</p>
    ${supportLegend(stationLabels)}
    <p>These fixed breaks help distinguish stations on the map. They carry no claim of validated suitability for fire modeling. Choose a measure under <strong>Map by</strong> and pick a month to see its individual grade instead. The same thresholds apply across regions and periods.</p>
    <p>Each station has 144 combinations of weather measure and month. Mixed stations use a value from the 2015 collection for at least one combination. Its period is unknown. Check the months important to your project, especially the wet season. A complete station can still be a poor geographic match.</p>

    <h2>Read the monthly evidence</h2>
    <p>Select a square in <strong>Grid spread</strong> to compare weather grids for the same years. The range runs from the lowest to the highest grid estimate. Bands use unrounded values. For daily highs and lows we first adjust for elevation. The comparison chart shows the original grid values. Some products are included for comparison even when the model gives them no weight for that calculation.</p>
    ${supportLegend(spreadLabels)}
    <p>We use fixed bands in each measure’s units. For example, a range of 0.37 °C in daily highs is narrow anywhere in the country. The products <a href="independence.html">share inputs</a>, so a narrow range cannot establish accuracy. One source leaves no range to measure.</p>
    <details><summary>Spread limits in each measure’s units</summary>
    <p>The table gives inclusive upper limits. Anything above the wide limit is very wide. The limits use half, one and two times the original B3 screening scale. They describe the size of a difference. We have no validated threshold for an acceptable error in a fire model.</p>
    ${wrapTable(
      ["Measure", "Unit", "A · Narrow", "B · Moderate", "C · Wide"],
      data.fields
        .slice(0, 11)
        .map(
          ([, label, unit], i) =>
            `<tr><th scope="row">${label}</th><td>${unit}</td>${[0.5, 1, 2].map((f) => "<td>" + fmt(f * data.scales[i]) + "</td>").join("")}</tr>`,
        )
        .join(""),
    )}
    <p>For a probability, 0.05 means five percentage points. Dew point has one source, PRISM.</p></details>
    <p><strong>Coverage</strong> counts years with a complete record for that calendar month across the grids used for the comparison. A B3.8 estimate requires at least 24 such years. Precipitation also needs enough wet days and wet and dry transitions.</p>
    <p>Choose <strong>Period shift</strong> to see what changed. For 1996–2025 we subtract the 1996–2010 estimate from 2011–2025. For 1991–2020 we subtract 1991–2005 from 2006–2020. Each half needs at least eight complete instances of the month and enough precipitation samples where applicable. A shift can reflect changing climate, variability or changes in inputs. It never changes the spread band or station coverage.</p>
    <p>Right-click a square to copy its reference. For example, <code>az027716.par/tmax/10@2027.b6.3=spread-A</code> identifies October’s mean daily high at Seligman, Arizona. The <a href="decisions.html#d19">original F</a> remains in the research archive on that station page.</p>
    <h2>How well do estimates match observations?</h2>
    <p>For 1991–2020 we could compare precipitation with gauges at 249 stations using the primary wet-day rule. <a href="observations.html">See which observations we used and how we calculated fit errors</a>, including a worked example.</p>

    <h2>What changed between estimates?</h2>
    <p>The explorer opens on B3.8. Switch to B3.1 for the original reference or B3.2 for the experiment excluding Daymet precipitation. On the reference page, First and Selected refer to B3a and B3.1. <a href="releases.html#weights">Compare source weights by version</a>.</p>
    <p>On <a href="./#changes">National changes</a>, a promotion means a move toward A and a demotion means a move toward F. Changes involving E or U appear separately because they describe which estimates are available.</p>

    <details><summary>What do the weather measures mean?</summary>
    <p>A <strong>wet day</strong> has more than 0 mm of precipitation. The wet-day mean averages amounts on those days only. <strong>Wet after dry</strong> is the chance of a wet day following a dry one. A value of 0.30 means 30%. <strong>Wet after wet</strong> asks the same question after a wet day.</p>
    <p>Maximum and minimum temperatures are averages of daily highs and lows. <strong>SD</strong> (standard deviation) describes how much daily values vary around the average. A high positive <strong>skew</strong> means a few unusually wet days stand out.</p>
    <p>In the local charts, 2015 and 2027 identify station collections. The years behind the 2015 values are unknown. A dash or gap means data are unavailable. A zero terrain effect can mean no adjustment was made.</p></details>

    <h2>Research archive · Original agreement grades</h2>
    <p>Earlier experiments and the archive on each B3.8 station page preserve the old scale. A station grade counted severe B3 warnings. A cell grade compared the largest discrepancy with other stations. Both could penalize a shift over time. Use them to reproduce earlier work.</p>
    ${legend()}
    <details><summary>What could trigger a B3 warning?</summary>
    <p>We check how far the weather grids differ, how much the terrain adjustment changes the estimate and how much the estimate shifts between the first and last 15 years of each period. For the updated normals these halves are 1996–2010 and 2011–2025. Only the 1991–2020 grades include comparisons with observations at development stations.</p>
    <p>We divide each available difference by a scale for that measure and use the largest absolute result as the score. A score above 2 triggers a <strong>D</strong>. So does a difference of at least 100 m between the reported station elevation and the terrain map (NED).</p>
    <p>A <strong>C</strong> can flag a score above 1, a location concern, a missing comparison between periods or just one source. The remaining estimates receive <strong>B</strong>, or <strong>A</strong> for scores at or below 0.5 with at least 24 years of matched observations for that month.</p></details>

    <details><summary>Where are the grade cutoffs?</summary>
    <p>For stations, use the first limit that includes the share of severe warnings. The limits are <strong>A</strong> 1/16 (6.25%), <strong>B</strong> 1/9 (11.11%), <strong>C</strong> 29/144 (20.14%) and <strong>D</strong> 13/48 (27.08%). Anything higher earns <strong>F</strong>. Only the displayed percentages are rounded.</p>
    <p>For each heatmap square, we compare the B3 score with the 10th, 30th, 70th and 90th percentiles for that measure and month in the selected version (B3.1). Lower scores mean closer agreement. A score exactly on a cutoff gets the better grade. These cutoffs apply only to archived grades.</p></details>

    <details><summary>How do the three weather grids contribute?</summary>
    <p>In B3a and B3.1, Daymet supplies half the starting weight for precipitation. PRISM and gridMET share some of their inputs, so they split the other half. Their shares change from 25% each in First (B3a) to 37.5% for PRISM and 12.5% for gridMET in Selected (B3.1).</p>
    <p>In the local view, <strong>Mass</strong> is the starting weight. The <strong>Effective</strong> share also accounts for how often each grid recorded the relevant event, such as a wet day or a day following a dry one.</p>
    <p>Elevation adjustments change average highs and lows by at most 0.6 °C per grid. Dew point comes from PRISM alone. To match Daymet’s calendar in leap years, we keep February 29 and omit December 31.</p></details>

    <h2>Follow the research</h2>
    <p>The <a href="daymet.html">Daymet investigation</a> shows why we tested another precipitation estimate. The <a href="decisions.html">decision log</a> explains what worked, what failed and why the releases remain provisional.</p>
    <h2>About this version</h2>
    <p>These estimates are provisional. Two sources can agree because they use the same observations. We still need independent checks to say how far an estimate might be from actual conditions. Those checks and the weather generator review (A4d) remain on hold.</p>
    <p class="minor">US 2027 · ${data.primary} · B3.12 station evidence. Station links identify the exact collection, version and filename. Island maps use separate scales. Boundaries come from US Atlas 3.0.1, based on US Census geography. <a href="US-Atlas-LICENSE.txt">Map license</a>.</p></article>`;
}
const fieldTitle = (i, m) => data.fields[i][1] + " · " + months[m];
const wrapTable = (head, body) =>
  `<div class="scroll" tabindex="0" role="region" aria-label="${head.join(" · ")}"><table><thead><tr>${head.map((x) => "<th>" + x + "</th>").join("")}</tr></thead><tbody>${body}</tbody></table></div>`;
function monthlyPlot(
  label,
  unit,
  values,
  m,
  styles = ["#006852"],
  labels = [],
) {
  const all = values.flat().filter((v) => v !== null);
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
function comparisonPlot(field, m, labels, values, note, expanded) {
  const [, label, unit] = data.fields[field];
  const styles = ["#5c677c", "#1974bb", "#7844b6", "#ae510a", "#006852"];
  const table = wrapTable(
    ["Month", ...labels],
    months
      .map(
        (name, i) =>
          `<tr${i === m ? ' aria-current="true"' : ""}><th scope="row">${name}</th>${values.map((v) => "<td>" + parameterValue(v[i]) + "</td>").join("")}</tr>`,
      )
      .join(""),
  );
  return (
    monthlyPlot(label, unit, values, m, styles, labels) +
    `<div class="series"><strong>${months[m]}</strong>${labels.map((name, k) => `<button type="button" data-line="${k}" aria-pressed="true" style="--series:${styles[k]}">${name} <b>${fmt(values[k][m])}</b></button>`).join("")}</div>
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
    : series.map((values) =>
        upper(Math.max(...values.filter((v) => v != null))),
      );
  const x = (i) => 75 + 40 * i;
  const y = (fraction) => 220 - 195 * fraction;
  const axes = Array.from({ length: 5 }, (_, i) => {
    const tick = y(i / 4);
    return (
      `<path d="M58 ${tick} H532" stroke="#dce4e5"/>` +
      highs
        .map(
          (high, k) =>
            `<text x="${k ? 540 : 50}" y="${tick + 5}" text-anchor="${k ? "start" : "end"}" fill="${tab ? "#394e54" : seasonalColors[k]}">${fmt(low + ((high - low) * i) / 4, 1)}</text>`,
        )
        .join("")
    );
  }).join("");
  const lines = series
    .map((values, k) => {
      const field = fields[k],
        color = seasonalColors[field];
      const height = (v) => y((v - low) / (highs[tab ? 0 : k] - low));
      let segments = "",
        markers = "";
      values.forEach((v, i) => {
        if (v == null) return;
        const retained = normals[i][field] == null;
        if (i && values[i - 1] != null) {
          const dashed = retained || normals[i - 1][field] == null;
          segments += `<path d="M${x(i - 1)} ${height(values[i - 1])} L${x(i)} ${height(v)}" ${dashed ? 'stroke-width="1.6" stroke-dasharray="5 4"' : 'stroke-width="3"'}/>`;
        }
        const marker = k
          ? `rect x="${x(i) - 4}" y="${height(v) - 4}" width="8" height="8"`
          : `circle cx="${x(i)}" cy="${height(v)}" r="4.5"`;
        markers += `<${marker} fill="${retained ? "white" : color}" stroke-width="2"><title>${months[i]} · ${normalLabels[field]} · ${fmt(v, 1)} ${normalUnits[field]} · ${retained ? "2015 historical" : "B3.8"}</title></${k ? "rect" : "circle"}>`;
      });
      return `<g stroke="${color}">${segments}${markers}</g>`;
    })
    .join("");
  const keys = fields
    .map(
      (field, k) =>
        `<span style="color:${seasonalColors[field]}"><span aria-hidden="true">${k ? "■" : "●"}</span> ${normalLabels[field]}${field === 1 ? "" : " (" + normalUnits[field] + ")"}</span>`,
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
      const indicators = [2 * i, 2 * i + 1]
        .map(
          (field) =>
            `<span>${normalLabels[field]}<strong>${annual(
              s.normals.map((r) => r[field]),
              field,
            )}</strong></span>`,
        )
        .join("");
      return `<button role="tab" id="season-tab-${i}" aria-controls="season-panel-${i}" aria-selected="${i === first}" tabindex="${i === first ? 0 : -1}" ${available[i] ? "" : "disabled"}>${name}<span class="indicators">${indicators}</span></button>`;
    })
    .join("");
  const panels = seasonalTabs
    .map(
      (_, i) =>
        `<div id="season-panel-${i}" role="tabpanel" aria-labelledby="season-tab-${i}" tabindex="0" ${i === first ? "" : "hidden"}>${seasonalPlot(i, rows, s.normals)}</div>`,
    )
    .join("");
  const historyNote = comparison
    ? "Open markers, thin dashed lines and H in the table mark values from the 2015 collection. Its period is unknown."
    : "A dash in the table marks a retained historical month.";
  return `<section class="panel padded station-normals">
  <div class="panelhead"><h2>B3.8 station summary · ${normalPeriod()}</h2><a href="regions.html">Compare regions</a></div>
  <div class="two"><div><div class="annual" role="tablist" aria-label="Annual normals">${tabs}</div>
  <div id="seasonal">${panels}</div>
  ${missing ? `<p class="minor">${historyNote} Annual values require all 12 estimated months.</p>` : ""}</div>
  <div>${wrapTable(["Month", "Precip. (mm)", "Wet days", "High (°C)", "Low (°C)"], rows.map((row, i) => `<tr><th scope="row">${months[i]}</th>${row.map((x, f) => `<td>${fmt(x, 1)}${x != null && s.normals[i][f] == null ? ' <sup title="2015 historical">H</sup>' : ""}</td>`).join("")}</tr>`).join(""))}
  <p class="minor">Wet days have more than 0 mm of precipitation. Annual temperatures are weighted by days in each month. ${revised === "current" ? '<a href="decisions.html#d18">Years used</a>.' : ""}</p></div></div></section>`;
}
function setupNormals() {
  const tabs = Array.from(
    document.querySelectorAll(".annual [role=tab]:enabled"),
  );
  function select(button) {
    for (const tab of tabs) {
      const selected = tab === button;
      tab.tabIndex = selected ? 0 : -1;
      tab.setAttribute("aria-selected", selected);
      $(tab.getAttribute("aria-controls")).hidden = !selected;
    }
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
function parameterChart(s, field, month, comparison) {
  if (!s.normals) return "";
  if (!s.estimates)
    return '<p class="note">This preview has no B3.8 parameter download. See <a href="releases.html">Versions</a> for availability.</p>';
  const [, label, unit] = data.fields[field];
  const monthly = (values) => values.slice(12 * field, 12 * field + 12);
  const series = monthly(s.estimates);
  if (comparison) {
    const grids = comparison[versionId(revised)];
    return comparisonPlot(
      field,
      month,
      ["2015", "Daymet", "gridMET", "PRISM", "B3.8"],
      [
        comparison.historical,
        grids.daymet,
        grids.gridmet,
        grids.prism,
        s.estimates,
      ].map(monthly),
      `The thick line shows the B3.8 candidate alongside unadjusted grids for ${normalPeriod()}. The dashed 2015 line covers an unknown period. Gaps mark missing data or retained months.`,
      true,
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
const halves = () =>
  revised === "current"
    ? ["1996–2010", "2011–2025"]
    : ["1991–2005", "2006–2020"];
function stationSupport(s) {
  const { grade, text } = stationAgreement(s.final);
  const single = (s.final.bands?.match(/S/g) || []).length;
  return `<div id="ratio" class="spread-grades">${gradeBadge(grade)}<div><strong>Station agreement</strong><small>${text}</small></div></div>
    <div><span class="minor">Coverage</span><strong>${coverage(s.final).text}</strong><small>${single} single-grid cells excluded</small></div>`;
}
function locationReview(s) {
  const notes = {
    offset: "Station coordinates differ",
    elevation: "Elevation differs by at least 100 m",
    duplicate: "Duplicate station",
    identity: "Identity conflict",
    header: "Header conflict",
    terrain: "Terrain conflict",
    no_epoch: "No matching location history",
    candidate: "No location warning",
  };
  const warnings = s.warning
    .split("|")
    .map((k) => notes[k] || k.replaceAll("_", " "))
    .join(" · ");
  const offset =
    s.offset == null ? "" : `Observation site offset ${fmt(s.offset, 2)} km`;
  const terrain =
    s.height == null || s.ned[0] == null
      ? ""
      : `Reported minus terrain ${fmt(s.height - s.ned[0], 1)} m`;
  return `<div><span class="minor">Location and terrain</span><strong>${esc(warnings)}</strong>
    <small>${[offset, terrain].filter(Boolean).join(" · ")}</small>
    ${s.reason === "preserved_metadata" ? "" : `<small>${esc(s.reason.replaceAll("_", " "))}</small>`}</div>`;
}
function shiftLegend() {
  return `<div class="legend">${Object.entries(directionLabels)
    .map(([k, label]) => `<span>${arrows[k]} ${label}</span>`)
    .join("")}<span>H Historical</span><span>? Unresolved</span></div>
    <p class="minor">${halves().reverse().join(" minus ")}. The arrows show direction only. A difference between the two halves cannot establish a trend.</p>`;
}
function spreadLimits(field) {
  const scale = data.scales[field];
  const cuts = [scale / 2, scale, 2 * scale].map((v) => fmt(v));
  return `A ≤ ${cuts[0]}, B ≤ ${cuts[1]}, C ≤ ${cuts[2]} ${data.fields[field][2]}. Larger ranges receive D.`;
}
function supportNote(s, comparison, field, m) {
  const i = 12 * field + m,
    info = s.final;
  const band = cellGrade(info, i);
  if (band === "U")
    return "Unresolved station. No replacement or grid comparison.";
  if (band === "E")
    return "The station file retains the 2015 value. This month has no B3.8 estimate or period comparison.";
  const group = field < 5 ? 0 : field < 9 ? 1 : field < 11 ? 2 : 3;
  const start = 2 * (group * 12 + m);
  const years = Number(info.years.slice(start, start + 2));
  const count = field === 11 ? 1 : s.grids.length;
  const unit = data.fields[field][2];
  const evidence = comparison?.support?.[versionId(revised)];
  const spread = evidence?.range[i],
    shift = evidence?.shift[i];
  const direction = info.direction[i];
  const change =
    shift == null
      ? directionLabels[direction]
      : `${arrows[direction]} ${shift > 0 ? "+" : ""}${fmt(shift, Math.abs(shift) < 0.01 ? 5 : 2)} ${unit}`;
  return `<span class="support-stats">
    <span>Grid spread<b>${band === "S" ? "No comparison" : spread == null ? spreadLabels[band] : fmt(spread, spread < 0.01 ? 5 : 2) + " " + unit}</b></span>
    <span>Coverage<b>${years}/30 years</b></span>
    <span>Period shift<b>${change}</b></span></span>
    ${count} grid${count === 1 ? "" : "s"} · ${halves().reverse().join(" minus ")}. ${band === "S" ? "One grid cannot show agreement." : spreadLimits(field)}
    ${field === 5 || field === 6 ? "Spread uses elevation-adjusted temperatures." : ""}
    ${field < 5 ? "All three grids are compared, even when the model uses fewer for a calculation." : ""}`;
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
      ? "No B1 location warning"
      : s.warning.replaceAll("|", " · ").replaceAll("_", " ");
  const modern = isB38();
  const review = modern ? comparison?.support?.[versionId(revised)] : null;
  const selected = modern && /^#([a-z_]+)-(0[1-9]|1[0-2])$/.exec(location.hash);
  if (selected) {
    field = data.fields.findIndex(([name]) => name === selected[1]);
    if (field < 0) throw Error("Unknown measure");
    m = Number(selected[2]) - 1;
  }
  const currentPath = () =>
    stationPath(s) + (selected ? cellFragment(field, m) : "");
  let shifts = false;
  $("main").innerHTML =
    `<a class="back" href="${versions.find(([k]) => k === revised)[2]}">← All stations</a>
    <p class="note">${versionId(revised)} · ${isB38() ? "B3.8 provisional station model · " + normalPeriod() : revised ? "B3.2 experiment without Daymet precipitation" : "B3.1 provisional reference"}</p>` +
    heading(
      '<span class="filename">' + s.key + "</span>",
      esc(s.name) + ", " + s.state,
      `${s.lat}°, ${s.lon}° &nbsp; · &nbsp; Reported ${fmt(s.height, 1)} m &nbsp; · &nbsp; NED ${fmt(s.ned[0], 1)} m (range ${fmt(s.ned[1], 1)} – ${fmt(s.ned[2], 1)} m)`,
      versionsNav(s),
    ) +
    (isB38() ? currentNormals(s, comparison) : toggle()) +
    `<div class="facts panel">${
      modern
        ? stationSupport(s) + locationReview(s)
        : `<div id="ratio"></div><div><span class="minor">Location review</span><strong>${esc(warning)}</strong><small>${s.warning.split("|").includes("elevation") ? "Original elevation override · difference ≥100 m" : "No elevation override"}${s.reason === "preserved_metadata" ? "" : " · Unresolved · " + esc(s.reason)}</small></div>
    <div><span class="minor">${revised ? "Reference → experiment" : "First → selected"}</span><strong>${esc(s.change)}</strong><small>${revised ? "Rain inputs changed" : "Same support"} · independence unproven</small></div>`
    }
    <button id="copy">Copy station link</button><span class="sr" id="copyStatus" role="status"></span></div>
    <div class="stationgrid${modern ? " spread-grades" : ""}"><section class="panel padded"><div class="panelhead"><h2>${modern ? "Monthly evidence" : "Monthly agreement"}</h2><span class="minor">12 fields × 12 months</span></div>
    ${modern ? `<div class="tabs" role="group" aria-label="Monthly evidence"><button id="spreadView" aria-pressed="true">Grid spread</button><button id="shiftView" aria-pressed="false">Period shift</button></div>` : ""}
    <p class="minor">Select a cell or use the arrow keys. Right-click or press Ctrl+C or ⌘C to copy its code.</p>
    <div class="heatwrap" id="heat"></div><div id="heatLegend">${modern ? supportLegend(spreadLabels) : legend()}</div>
    <div class="cell-copy"><input id="cellCode" aria-label="Station cell code" readonly><button id="copyCell">Copy cell code</button></div>
    <span class="minor" id="cellStatus" role="status"></span></section>
    <div><div class="panel padded"><div class="panelhead"><h2 id="selected"></h2><span id="cellGrade"></span></div>
      <p id="cellNote" aria-live="polite" class="minor"></p>
      <div class="pickers"><label>Parameter<select id="field">${fieldOptions()}</select></label><label>Month<select id="month">${options(months.map((name, i) => [i, name]))}</select></label></div>
      <div id="chart"></div>${doc ? '<label class="check"><input type="checkbox" id="adjusted"> Show terrain-adjusted grids</label>' : isB38() ? "" : '<p class="note">Summary view · See Versions for snapshot availability. Detailed source charts are available for the reference in the local archive.</p>'}</div></div></div>
    <div id="details"></div>
    <details class="panel padded versions"><summary>${modern ? "Research archive · Original grades" : "Station grade evidence · both passes"}</summary>
    ${modern ? '<p>The former screen counted period shifts alongside grid differences. Its grades are preserved for research. They can penalize real climate change.</p><p id="legacyNote"></p><code id="legacyCode"></code>' : ""}
    ${wrapTable(["Pass", "Grade", "Original D", "Estimates", "History", "Unresolved"], ["first", "final"].map((v) => `<tr><th>${passName(v)}</th><td>${badge(s[v].grade)}</td>${s[v].counts.map((n) => "<td>" + n + "</td>").join("")}</tr>`).join(""))}
    <p>Station grade uses the share of D flags in original estimated slots. E and U are outside the ratio. Version ${versionId(revised)} · ${data.policy}.</p>
    ${doc ? '<p class="digests">Parameter SHA-256 · ' + s.sha + "<br>Database SHA-256 · " + data.identity.database_sha256 + "</p>" : ""}</details>
    <p class="note">${modern ? "Grid products share inputs. Even a narrow range cannot establish accuracy." : "Agreement is relative to B3.1. Original B3 screening warnings use a different scale."} <a href="./#guide">Review the method</a>.</p>`;
  if ($("seasonal")) setupNormals();
  $("copy").onclick = async () => {
    const url = new URL(currentPath(), document.baseURI).href;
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
    if (selected)
      history.replaceState(null, "", new URL(currentPath(), document.baseURI));
    const i = field * 12 + m,
      info = s[pass],
      code = info.cells[i];
    const band = cellGrade(info, i);
    const limits = data.limits[i];
    const sources = s.grids.filter(
      (g) =>
        (field !== 11 || g === "prism") &&
        !(
          revised === "revision" &&
          pass === "final" &&
          field < 5 &&
          g === "daymet"
        ),
    );
    const version = versionId(revised) + (pass === "first" ? "#first" : "");
    const prefix = `${s.key}/${data.fields[field][0]}/${String(m + 1).padStart(2, "0")}@${version}=`;
    $("cellCode").value =
      prefix +
      (modern
        ? { S: "one-grid", E: "historical", U: "unresolved" }[band] ||
          "spread-" + band
        : code);
    if (modern) $("legacyCode").textContent = prefix + code;
    $("cellStatus").textContent = "";
    $("field").value = field;
    $("month").value = m;
    $("selected").textContent = fieldTitle(field, m);
    $("cellGrade").innerHTML = modern
      ? `<span class="minor">${spreadLabels[band]} ${gradeBadge(band)}</span>`
      : badge(code);
    if (modern) $("cellNote").innerHTML = supportNote(s, comparison, field, m);
    $(modern ? "legacyNote" : "cellNote").textContent =
      `${modern ? fieldTitle(field, m) : sources.length + " direct grid(s)"} · B3 screen ${info.flags[i]} · Agreement ${s.first.cells[i]} → ${s.final.cells[i]} · ${names[code]}. ` +
      (code === "E"
        ? "Historical value retained."
        : code === "U"
          ? "Unresolved. No replacement."
          : "A–D upper bounds (rounded) " +
            limits.map((x) => fmt(x, 4)).join(" / "));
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
      $("chart").innerHTML = parameterChart(s, field, m, comparison);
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
    if (!selected)
      history.replaceState(null, "", new URL(currentPath(), document.baseURI));
    if (!modern)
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
                if (modern) {
                  const band = cellGrade(info, i);
                  const direction = info.direction?.[i];
                  const shifted = shifts && band !== "E" && band !== "U";
                  const value = review?.shift[i];
                  const label = shifted
                    ? directionLabels[direction] +
                      (value != null ? " " + fmt(value, 3) + " " + f[2] : "")
                    : gradeMark(band) + " · " + spreadLabels[band];
                  const description = esc(
                    fieldTitle(j, k) +
                      ", " +
                      (shifted ? "period shift " : "grid spread ") +
                      label,
                  );
                  return `<td><button class="${shifted ? "shift " + directionLabels[direction] : "g" + band}" aria-label="${description}" title="${description}" data-index="${i}">${shifted ? arrows[direction] : gradeMark(band)}</button></td>`;
                }
                return `<td><button class="g${g}" aria-label="${fieldTitle(j, k)}, agreement ${g}, B3 screen ${info.flags[i]}" data-index="${i}">${g}</button></td>`;
              })
              .join("")}</tr>`,
        )
        .join("")}</tbody></table>`;
    detail();
  }
  if (modern) {
    for (const id of ["spreadView", "shiftView"]) {
      $(id).onclick = () => {
        shifts = id === "shiftView";
        $("spreadView").setAttribute("aria-pressed", !shifts);
        $("shiftView").setAttribute("aria-pressed", shifts);
        $("heatLegend").innerHTML = shifts
          ? shiftLegend()
          : supportLegend(spreadLabels);
        render();
      };
    }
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
    } else if (q.size) throw Error("Unknown route");
    else if (location.hash === "#changes") {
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
          : location.hash === "#baseline"
            ? "baseline"
            : ["#reference", "#first"].includes(location.hash)
              ? ""
              : "current";
      if (revised)
        $("mode").textContent = "Summary view · " + versionId(revised);
      pass = !isB38() && location.hash === "#first" ? "first" : "final";
      if (!mapData) mapData = await resource("states.json");
      explore();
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
