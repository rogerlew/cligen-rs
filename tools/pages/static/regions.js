"use strict";
const byId = (id) => document.getElementById(id);
const months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const fmt = (n) =>
  n.toLocaleString("en-US", {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
const labels = ["2015", "PRISM", "gridMET", "Daymet", "B3.1", "B3.2", "B3.8"];
const order = [6, 0, 1, 2, 3, 4, 5];
const units = ["mm", "days", "°C", "°C"];
const area = byId("area"),
  against = byId("against"),
  metric = byId("metric"),
  scope = byId("scope"),
  period = byId("period");
function chart(rows, field, other) {
  const values = rows.flatMap((r) => [r[field][6], r[field][other]]);
  const lo = Math.min(0, ...values),
    hi = Math.max(0, ...values),
    span = hi - lo || 1;
  const y = (v) => 190 - (160 * (v - lo)) / span;
  const lines = [other, 6]
    .map((s, i) => {
      const points = rows.map((r, m) => [54 + 38 * m, y(r[field][s])]);
      return `<g fill="${i ? "#08675d" : "#aa4c19"}"><polyline fill="none" stroke="${i ? "#08675d" : "#aa4c19"}" stroke-width="3" ${i ? "" : 'stroke-dasharray="7 4"'} points="${points.join(" ")}"/>${points.map(([x, v]) => `<circle cx="${x}" cy="${v}" r="3.3"/>`).join("")}</g>`;
    })
    .join("");
  byId("plot").innerHTML =
    `<div class="series"><strong>B3.8</strong><strong>${labels[other]}</strong></div>
    <svg viewBox="0 0 503 225" role="img" aria-label="Monthly ${metric.value} in ${units[field]}. Exact values in the table below.">
    ${[lo, lo + span / 2, hi].map((v) => `<path d="M49 ${y(v)}H492" stroke="#cad9d9"/><text x="44" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`).join("")}
    ${months.map((m, i) => `<text x="${54 + i * 38}" y="216" text-anchor="middle">${m}</text>`).join("")}${lines}</svg>`;
}
function load({ regions, sources }) {
  if (
    sources.map((s) => s.toLowerCase()).join() !=
    labels.map((s) => s.toLowerCase()).join()
  )
    throw Error("Source order");
  const names = Object.keys(regions);
  names.forEach((n) => area.add(new Option(n)));
  labels.slice(0, -1).forEach((n, i) => against.add(new Option(n, i)));
  months.forEach((n) => period.add(new Option(n)));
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
    chart(rows, field, +against.value);
    document.querySelector("#values thead").innerHTML =
      `<tr><th scope="col">Month</th>${order.map((i) => `<th scope="col">${labels[i]}</th>`).join("")}</tr>`;
    document.querySelector("#values tbody").innerHTML = rows
      .map(
        (r, m) =>
          `<tr><th scope="row">${months[m]}</th>${order.map((i) => `<td>${fmt(r[field][i])}</td>`).join("")}</tr>`,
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
        const flag =
          row &&
          (row[1] - row[0]) * (row[2] - row[0]) < 0 &&
          (row[1] - row[0]) * (row[3] - row[0]) < 0;
        if (flag) flags.push(name);
        return `<tr><th scope="row"><a data-region="${i}" href="#season">${name}</a></th><td>${count.toLocaleString("en-US")}</td>${order.map((s) => `<td>${row ? fmt(row[s]) : "—"}${flag && s === 1 ? " †" : ""}</td>`).join("")}</tr>`;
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
  draw();
}
fetch("normals.json")
  .then((r) => r.json())
  .then(load)
  .catch(() => {
    byId("caption").textContent =
      "Could not load regional normals. Check the site files.";
  });
