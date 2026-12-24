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
const passName = (p) => (p === "first" ? "B3a · First" : "B3.1 · Selected");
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
function explore() {
  active("explore");
  const states = [...new Set(data.stations.map((s) => s.state))].sort();
  $("main").innerHTML =
    heading(
      "Climate normals &nbsp; / &nbsp; 1991–2020",
      "Station explorer",
      "Explore agreement across 2,765 US station records.",
      toggle(),
    ) +
    `<form id="filters" class="filters">
    <label class="search">Search stations<div>${icon("M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0ZM15 15l6 6")}<input id="search" type="search" placeholder="Station name, code or filename" autocomplete="off"></div></label>
    <label>State or territory<select id="state"><option value="">All locations</option>${options(states.map((s) => [s, s]))}</select></label>
    <label>Agreement<select id="grade"><option value="">All grades</option>${options(grades.map((g) => [g, g + " · " + names[g]]))}</select></label>
    <label>Grade change<select id="change"><option value="">All changes</option>${options(["promoted", "demoted", "unchanged", "retained"].map((s) => [s, s[0].toUpperCase() + s.slice(1)]))}</select></label>
    <button type="button" class="plain" id="clear">Reset filters</button></form>
    <div class="overview"><section class="panel mapcard"><div class="panelhead"><h2>Station agreement</h2><span class="minor" id="shown"></span></div>
    <div class="map"><svg id="atlas" role="img" tabindex="0" aria-label="Station locations by agreement. Choose a marker or use the equivalent list. Arrow keys pan after zooming."></svg>
    <div class="mapcontrols"><button id="plus" aria-label="Zoom in">+</button><button id="minus" aria-label="Zoom out">−</button>
    <button id="resetMap" aria-label="Restore map extent">${icon("M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6")}</button></div>
    <div id="tip" hidden></div></div>${legend()}<p class="caption" id="coverage"></p></section>
    <section class="panel directory"><div class="panelhead"><h2>Station list</h2><span class="count" id="results" role="status"></span></div>
    <div class="rows" id="rows"></div><div class="pager"><button id="prev" aria-label="Previous stations">←</button><span id="page"></span><button id="next" aria-label="Next stations">→</button></div></section></div>
    <div class="strip"><div><strong>How to read agreement</strong><p>Lower discrepancy is better. C is typical for the fixed B3.1 reference. Agreement does not measure independent accuracy.</p></div><a href="./#guide">View methods ${forward}</a></div>`;
  let page = 0,
    items = [],
    size = 6;
  const map = drawAtlas(mapData, (s) =>
    location.assign(new URL(stationPath(s), document.baseURI)),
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
            `<a class="row" href="${stationPath(s)}">${badge(s[pass].grade)}<span><strong>${esc(s.name)}, ${s.state}</strong><small>${s.key} &nbsp;·&nbsp; ${denominator(s[pass])}</small></span>${forward}</a>`,
        )
        .join("") ||
      '<p class="empty">No station matches. Try a different name or reset the filters.</p>';
  }
  function filter() {
    const q = $("search").value.trim().toLowerCase();
    items = data.stations.filter(
      (s) =>
        (!$("state").value || s.state === $("state").value) &&
        (!$("grade").value || s[pass].grade === $("grade").value) &&
        (!$("change").value || s.change === $("change").value) &&
        [s.name, s.key, s.state].join(" ").toLowerCase().includes(q),
    );
    page = 0;
    show();
    $("results").textContent = num(items.length) + " results";
    const mapped = map(items, pass);
    $("shown").textContent = num(mapped) + " mapped";
    $("coverage").textContent =
      (mapped < items.length
        ? items.length -
          mapped +
          " Pacific records with conflicting coordinates appear in the list only. "
        : "") +
      "D is the original severe flag count over estimated months. E is historical and U unresolved.";
  }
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
      "National review &nbsp; / &nbsp; B3a → B3.1",
      "National changes",
      "Both passes use one fixed reference. The selected pass reduces gridMET’s share of the precipitation blend.",
    ) +
    `<div class="two">${card(n.stations, "Stations")}${card(n.slots, "Parameter-months")}</div>
    <p class="note">Shared evidence across both passes. ${n.changed_denominators} station denominators changed. Promotions and demotions exclude E and U. Map filters never affect this report.</p>
    <div class="pickers"><label>Parameter<select id="field">${fieldOptions()}</select></label><label>Month<select id="month">${options(months.map((m, i) => [i, m]))}</select></label></div><div id="pair" class="two"></div>`;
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
      "Reference &nbsp; / &nbsp; us-2027-agreement-v1",
      "Reading the atlas",
      "Provisional evidence for 1991–2020. Both passes use the selected B3.1 reference.",
    ) +
    `<article class="panel padded article"><h2>Agreement and screening</h2>${legend()}
    <p>Station grades count severe D warnings in the original B3 screen and divide by the number of estimated slots among 12 parameters × 12 months. E and U counts appear separately. The inclusive upper bounds are A 1/16, B 1/9, C 29/144 and D 13/48. Higher shares receive F. E means history only. U means unresolved.</p>
    <p>Individual heatmap cells compare the B3 discrepancy score to four fixed cutoffs per field and month. Each cutoff includes ties. C represents typical discrepancy. These cells never determine the station ratio. Filters, revisions and map extent cannot reset the cutoffs.</p>
    <h2>Original B3 warnings</h2><p>A requires strong agreement and fit support. B indicates reasonable agreement, C limited support or material disagreement, and D severe discrepancy or an elevation difference of at least 100 m. E retains a historical value. U preserves the original with no usable replacement. A favorable relative grade can coexist with a warning.</p>
    <h2>Inputs and limits</h2><p>B3a divided mass equally between Daymet and the related PRISM and gridMET family. B3.1 reduces gridMET’s share within that family for precipitation. Wet means more than zero millimeters. Conditional amounts and transitions use event denominators. Daily temperature means use a bounded elevation adjustment. Dew point uses PRISM alone. The 2015 period is unknown.</p>
    <p>Eligible dates preserve Daymet leap days and exclude leap-year December 31. Matched fit evidence exists only for development sites. Period shifts compare 2006–2020 with 1991–2005. Missing diagnostics are unavailable. No grade establishes accuracy, confidence bounds or independence. Independent calibration and A4d remain on hold.</p>
    <h2>Version and map</h2><p>US 2027 · ${data.version} · B3.1. Station links require the exact collection, version and filename. Island insets have independent scales. Boundaries from US Atlas 3.0.1, based on US Census geography. <a href="US-Atlas-LICENSE.txt">Map license</a>.</p></article>`;
}
const fieldTitle = (i, m) => data.fields[i][1] + " · " + months[m];
const wrapTable = (head, body) =>
  `<div class="scroll" tabindex="0" role="region" aria-label="${head.join(" · ")}"><table><thead><tr>${head.map((x) => "<th>" + x + "</th>").join("")}</tr></thead><tbody>${body}</tbody></table></div>`;
function chart(rows, field, m, adjusted) {
  const [, label, unit] = data.fields[field];
  const styles = ["#5c677c", "#ae510a", "#7844b6", "#1974bb", "#006852"];
  const labels = ["2015", ...products, "2027"];
  const keys = [
    "historical",
    ...src.map((s) => (adjusted ? s + "_adjusted" : s)),
    pass + "_value",
  ];
  const values = keys.map((k) => rows.map((r) => r[k]));
  const all = values.flat().filter((v) => v !== null);
  if (!all.length) return "<p>No monthly data available.</p>";
  const min = Math.min(...all),
    max = Math.max(...all),
    pad = (max - min || 1) * 0.1;
  const low = min - pad,
    high = max + pad;
  const x = (i) => 56 + i * 43,
    y = (v) => 22 + (174 * (high - v)) / (high - low);
  const color = (i) => `style="--series:${styles[i]}"`;
  const points = values
    .map((series, k) => {
      let path = "";
      series.forEach((v, i) => {
        if (v != null)
          path += (series[i - 1] == null ? "M" : "L") + x(i) + " " + y(v);
      });
      return `<g stroke="${styles[k]}" stroke-width="${k === 4 ? 3.5 : 2}" fill="none"><path d="${path}" stroke-dasharray="${k === 0 ? "6 4" : "none"}"/>${series.map((v, i) => (v === null ? "" : `<circle cx="${x(i)}" cy="${y(v)}" r="${i === m ? 4 : 2.5}" fill="white"/>`)).join("")}</g>`;
    })
    .join("");
  return `<div class="panelhead"><h2>${label}</h2><span class="minor">${unit}</span></div>
    <div class="plot"><svg viewBox="0 0 560 232" role="img" aria-label="Monthly ${label}. Numeric equivalents follow.">
    ${[4]
      .map((i) => {
        const v = low + (i * (high - low)) / 4;
        return `<path d="M50 ${y(v)} H538" stroke="#dce4e5"/><text x="44" y="${y(v) + 4}" text-anchor="end">${fmt(v, 2)}</text>`;
      })
      .join("")}
    <rect x="${x(m) - 16}" y="14" width="32" height="191" fill="#e4f5ee"/>
    ${points}${months.map((name, i) => `<text x="${x(i)}" y="222" text-anchor="middle">${name}</text>`).join("")}</svg></div>
    <div class="series">${labels.map((name, k) => `<span ${color(k)}>${name} <b>${fmt(values[k][m])}</b></span>`).join("")}</div>
    <p class="caption">${months[m]} · ${passName(pass)} · ${adjusted ? "Adjusted" : "Raw"} grid values. Gaps indicate missing data. E uses 2015.</p>
    <details><summary>Monthly data table</summary>${wrapTable(["Month", ...labels], months.map((n, i) => `<tr><th>${n}</th>${values.map((s) => "<td>" + fmt(s[i], 5) + "</td>").join("")}</tr>`).join(""))}</details>`;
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
async function stationView(s) {
  active("explore");
  let field = 0,
    m = 0,
    adjusted = false,
    doc = null,
    rows = [];
  if (data.full) {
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
  $("main").innerHTML =
    `<a class="back" href="./">← All stations</a>` +
    heading(
      '<span class="filename">' + s.key + "</span>",
      esc(s.name) + ", " + s.state,
      `${s.lat}°, ${s.lon}° &nbsp; · &nbsp; Reported ${fmt(s.height, 1)} m &nbsp; · &nbsp; NED ${fmt(s.ned[0], 1)} m (range ${fmt(s.ned[1], 1)} – ${fmt(s.ned[2], 1)} m)`,
      toggle(),
    ) +
    `<div class="facts panel"><div id="ratio"></div><div><span class="minor">Location review</span><strong>${esc(warning)}</strong><small>${s.warning.split("|").includes("elevation") ? "Original elevation override · difference ≥100 m" : "No elevation override"}${s.reason === "preserved_metadata" ? "" : " · Unresolved · " + esc(s.reason)}</small></div>
    <div><span class="minor">First → selected</span><strong>${esc(s.change)}</strong><small>Same support · independence unproven</small></div>
    <button id="copy">Copy station link</button><span class="sr" id="copyStatus" role="status"></span></div>
    <div class="stationgrid"><section class="panel padded"><div class="panelhead"><h2>Monthly agreement</h2><span class="minor">12 fields × 12 months</span></div>
    <p class="minor">Select a cell or move with the arrow keys.</p>
    <div class="heatwrap" id="heat"></div>${legend()}</section>
    <div><div class="panel padded"><div class="panelhead"><h2 id="selected"></h2><span id="cellGrade"></span></div>
      <p id="cellNote" aria-live="polite" class="minor"></p>
      <div class="pickers"><label>Parameter<select id="field">${fieldOptions()}</select></label><label>Month<select id="month">${options(months.map((name, i) => [i, name]))}</select></label></div>
      <div id="chart"></div>${doc ? '<label class="check"><input type="checkbox" id="adjusted"> Show terrain-adjusted grids</label>' : '<p class="note">Summary view · Monthly weather, scores and weights are available only in the private local build.</p>'}</div></div></div>
    <div id="details"></div>
    <details class="panel padded versions"><summary>Station grade evidence · first and selected</summary>
    ${wrapTable(["Pass", "Grade", "Original D", "Estimates", "History", "Unresolved"], ["first", "final"].map((v) => `<tr><th>${passName(v)}</th><td>${badge(s[v].grade)}</td>${s[v].counts.map((n) => "<td>" + n + "</td>").join("")}</tr>`).join(""))}
    <p>Station grade uses the share of D flags in original estimated slots. E and U are outside the ratio. Version ${data.version} · ${data.policy}.</p>
    ${doc ? '<p class="digests">Parameter SHA-256 · ' + s.sha + "<br>Database SHA-256 · " + data.identity.database_sha256 + "</p>" : ""}</details>
    <p class="note">Agreement is relative to B3.1. Original B3 screening warnings use a different scale. <a href="./#guide">Review the method</a>.</p>`;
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
  function detail(focus = false) {
    const i = field * 12 + m,
      info = s[pass],
      code = info.cells[i];
    const limits = data.limits[i];
    const sources = s.grids.filter((g) => field !== 11 || g === "prism");
    $("field").value = field;
    $("month").value = m;
    $("selected").textContent = fieldTitle(field, m);
    $("cellGrade").innerHTML = badge(code);
    $("cellNote").textContent =
      `${sources.length} direct grid(s) · B3 screen ${info.flags[i]} · Agreement ${s.first.cells[i]} → ${s.final.cells[i]} · ${names[code]}. ` +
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
    if (doc) {
      $("chart").innerHTML = chart(
        rows.slice(field * 12, field * 12 + 12),
        field,
        m,
        adjusted,
      );
      $("details").innerHTML = diagnostics(rows[i], doc, data.fields[field][2]);
    }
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
  $("heat").onclick = (e) => {
    const b = e.target.closest("button");
    if (b) {
      field = Math.floor(+b.dataset.index / 12);
      m = +b.dataset.index % 12;
      detail(true);
    }
  };
  $("heat").onkeydown = (e) => {
    if (!e.target.closest("button")) return;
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
    if (/\/stations\/(index\.html)?$/.test(location.pathname)) {
      pass = location.hash === "#first" ? "first" : "final";
      if (
        q.size !== 3 ||
        q.get("collection") !== data.collection ||
        q.get("version") !== data.version
      )
        throw Error("Invalid route");
      const s = data.stations.find((s) => s.key === q.get("station"));
      if (!s) throw Error("Unknown filename");
      await stationView(s);
    } else if (q.size) throw Error("Unknown route");
    else if (location.hash === "#changes") {
      document.title = "National changes · CLIGEN";
      changes();
    } else if (location.hash === "#guide") {
      document.title = "Methods · CLIGEN";
      guide();
    } else {
      document.title = "Station explorer · CLIGEN";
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
