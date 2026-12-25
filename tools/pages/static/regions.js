"use strict";
const byId = (id) => document.getElementById(id);
const months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const fmt = (n) =>
  n.toLocaleString("en-US", {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
const view = byId("window");
const archiveLabels = [
  "2015",
  "PRISM",
  "gridMET",
  "Daymet",
  "B3.1",
  "B3.2",
  "B3.8",
];
const sources = ["B3.8", "PRISM", "gridMET", "Daymet"];
const delta = ([old, now]) => now - old;
function format(n, change = false) {
  if (n == null) return "—";
  const rounded = Math.abs(n) < 0.05 ? 0 : n;
  return (change && rounded > 0 ? "+" : "") + fmt(rounded);
}
const units = ["mm", "days", "°C", "°C"];
const area = byId("area"),
  against = byId("against"),
  metric = byId("metric"),
  scope = byId("scope"),
  period = byId("period");
function chart(rows, field, other, labels) {
  const values = rows.flatMap((r) => [r[field][0], r[field][other]]);
  const lo = Math.min(0, ...values),
    hi = Math.max(0, ...values),
    span = hi - lo || 1;
  const y = (v) => 190 - (160 * (v - lo)) / span;
  const lines = [other, 0]
    .map((s, i) => {
      const points = rows.map((r, m) => [54 + 38 * m, y(r[field][s])]);
      return `<g fill="${i ? "#08675d" : "#aa4c19"}"><polyline fill="none" stroke="${i ? "#08675d" : "#aa4c19"}" stroke-width="3" ${i ? "" : 'stroke-dasharray="7 4"'} points="${points.join(" ")}"/>${points.map(([x, v]) => `<circle cx="${x}" cy="${v}" r="3.3"/>`).join("")}</g>`;
    })
    .join("");
  byId("plot").innerHTML =
    `<div class="series"><strong>${labels[0]}</strong><strong>${labels[other]}</strong></div>
    <svg viewBox="0 0 503 225" role="img" aria-label="Monthly ${metric.value} in ${units[field]}. Exact values in the table below.">
    ${[lo, lo + span / 2, hi].map((v) => `<path d="M49 ${y(v)}H492" stroke="#cad9d9"/><text x="44" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`).join("")}
    ${months.map((m, i) => `<text x="${54 + i * 38}" y="216" text-anchor="middle">${m}</text>`).join("")}${lines}</svg>`;
}
function load([both, archive]) {
  if (
    both.sources.join() != sources.join() ||
    both.periods.join() !== "1991–2020,1996–2025" ||
    archive.sources.join().toLowerCase() != archiveLabels.join().toLowerCase()
  )
    throw Error("Source identity");
  const names = Object.keys(both.regions);
  names.forEach((n) => area.add(new Option(n)));
  months.forEach((n) => period.add(new Option(n)));
  let regions, labels;
  function configure() {
    const historical = view.value === "archive";
    const changes = view.value === "change";
    regions = historical ? archive.regions : both.regions;
    labels = historical
      ? ["B3.8", ...archiveLabels.slice(0, -1)]
      : changes
        ? sources.map((s) => "Δ " + s)
        : ["B3.8 1996–2025", "B3.8 1991–2020", "Change", ...sources.slice(1)];
    against.replaceChildren();
    labels.forEach((name, i) => {
      if (i && name !== "Change") against.add(new Option(name, i));
    });
    byId("reading").textContent =
      "Choose a region for its monthly pattern. " +
      (historical
        ? "A † marks a PRISM difference from 2015 opposite to both other grids."
        : (changes
            ? "Each change is 1996–2025 minus 1991–2020. "
            : "Change is the newer B3.8 estimate minus the earlier one. The grid columns cover 1996–2025. ") +
          "A † marks a shift in PRISM opposite to both other grids. Check the sizes of these differences.");
    document.querySelector("#regional thead").innerHTML =
      `<tr><th scope="col">Region</th><th scope="col">Sites</th>${headers()}</tr>`;
    draw();
  }
  const headers = () =>
    labels.map((name) => `<th scope="col">${name}</th>`).join("");
  function display(row) {
    if (view.value === "archive") return [row[6], ...row.slice(0, 6)];
    if (view.value === "change") return row.map(delta);
    return [
      row[0][1],
      row[0][0],
      delta(row[0]),
      ...row.slice(1).map((pair) => pair[1]),
    ];
  }
  function cells(raw, mark = false) {
    const row = raw ? display(raw) : [];
    return labels
      .map(
        (label, i) =>
          `<td>${format(row[i], view.value === "change" || label === "Change")}${mark && label.includes("PRISM") ? " †" : ""}</td>`,
      )
      .join("");
  }
  function review(raw) {
    if (!raw) return false;
    const [p, g, d] =
      view.value === "archive"
        ? raw.slice(1, 4).map((v) => v - raw[0])
        : raw.slice(1).map(delta);
    return p * g < 0 && p * d < 0;
  }
  function season() {
    const field = metric.selectedIndex;
    const region = regions[area.value],
      entry = region[scope.value];
    byId("season").textContent =
      area.value + " · " + metric.value + " (" + units[field] + ")";
    byId("sample").textContent =
      entry.count.toLocaleString("en-US") +
      " sites · " +
      (area.selectedIndex ? region.states : "48 adjoining states") +
      (entry.normals ? "" : " · Too few sites to display averages.");
    byId("monthly").hidden = !entry.normals;
    byId("plot").replaceChildren();
    if (!entry.normals) return;
    const rows = entry.normals.slice(1);
    chart(
      rows.map((r) => r.map(display)),
      field,
      +against.value,
      labels,
    );
    document.querySelector("#values thead").innerHTML =
      `<tr><th scope="col">Month</th>${headers()}</tr>`;
    document.querySelector("#values tbody").innerHTML = rows
      .map(
        (r, m) =>
          `<tr><th scope="row">${months[m]}</th>${cells(r[field])}</tr>`,
      )
      .join("");
  }
  function draw() {
    const field = metric.selectedIndex,
      month = period.selectedIndex;
    byId("regional-heading").textContent =
      period.value + " · " + metric.value + " (" + units[field] + ")";
    const n = regions["All regions"][scope.value].count;
    byId("caption").textContent =
      n.toLocaleString("en-US") +
      " sites · Equal weight per station" +
      (scope.value === "withheld" ? " · Location comparison only" : "");
    const flags = [];
    const tbody = document.querySelector("#regional tbody");
    tbody.innerHTML = names
      .map((name, i) => {
        const { count, normals } = regions[name][scope.value];
        const row = normals?.[month][field];
        const flag = review(row);
        if (flag) flags.push(name);
        return `<tr><th scope="row"><a data-region="${i}" href="#season">${name}</a></th><td>${count.toLocaleString("en-US")}</td>${cells(row, flag)}</tr>`;
      })
      .join("");
    byId("caution").textContent = flags.length
      ? "Review PRISM in " + flags.join(", ") + "."
      : "";
    season();
  }
  byId("season").tabIndex = -1;
  byId("regional").onclick = (e) => {
    const index = e.target.dataset.region;
    if (index != null) {
      area.selectedIndex = Number(index);
      season();
      byId("season").focus();
    }
  };
  for (const control of [metric, scope, period]) control.onchange = draw;
  area.onchange = against.onchange = season;
  view.onchange = configure;
  configure();
}
Promise.all(
  ["windows.json", "normals.json"].map((path) =>
    fetch(path).then((r) => r.json()),
  ),
)
  .then(load)
  .catch(() => {
    byId("caption").textContent =
      "Could not load regional normals. Check the site files.";
  });
