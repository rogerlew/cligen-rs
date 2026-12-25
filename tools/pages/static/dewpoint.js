"use strict";
const select = (id) => document.getElementById(id);
const scales = {
  all: [-30, 30, 10, "31,404 pairs across the US station catalog"],
  west: [-10, 20, 5, "594 summer pairs at 198 California and Nevada stations"],
  stations: [-5, 15, 5, "41 pairs, one per station"],
  months: [-15, 25, 10, "492 pairs, twelve per station"],
};
const fmt = (x) => x.toFixed(2).replace("-", "−");
function plot(view, row, xName, yName, color, grid) {
  const [lo, hi, step] = scales[view];
  const pos = (v) => (220 * (v - lo)) / (hi - lo);
  const x = (v) => 46 + pos(v),
    y = (v) => 235 - pos(v);
  let ticks = "",
    lines = "";
  for (let t = lo; t <= hi; t += step) {
    lines += '<path d="M' + x(t) + " 15v220 M46 " + y(t) + 'h220"/>';
    ticks +=
      '<text x="' +
      x(t) +
      '" y="252">' +
      t +
      '</text><text text-anchor="end" x="40" y="' +
      (y(t) + 4) +
      '">' +
      t +
      "</text>";
  }
  const radius = { all: 1.15, west: 2.3, stations: 3.7, months: 2.4 }[view];
  const dots = row.bins
    .map(([a, b, n]) => {
      const opacity = 1 - Math.pow(view === "all" ? 0.79 : 0.47, n);
      return (
        '<circle cx="' +
        x(a / 4).toFixed(2) +
        '" cy="' +
        y(b / 4).toFixed(2) +
        '" r="' +
        radius +
        '" opacity="' +
        opacity.toFixed(2) +
        '" data-count="' +
        n +
        '"/>'
      );
    })
    .join("");
  const title = grid ? "Daymet vs. " + xName : yName;
  const metric = grid ? "Mean gap" : "Bias";
  const summary =
    metric +
    " " +
    fmt(row.mean) +
    " °C · " +
    (grid ? "Mean absolute gap" : "MAE") +
    " " +
    fmt(row.mae) +
    " °C";
  return `<figure><figcaption>${title}</figcaption>
  <svg viewBox="0 0 281 280" role="img" aria-label="${yName} versus ${xName}, ${row.n} pairs. ${summary}">
  <g stroke="#dbe5e6" fill="none">${lines}</g>
  <g font-size="13" text-anchor="middle" fill="#24434a">${ticks}
  <text x="156" y="274">${xName} (°C)</text>
  <text transform="translate(12 125) rotate(-90)">${yName} (°C)</text></g>
  <g fill="${color}">${dots}</g>
  <path d="M46 235L266 15" fill="none" stroke="#162c34" stroke-width="1.25" stroke-dasharray="4 4"/>
  </svg><div class="metrics-line">${summary}</div></figure>`;
}
async function start() {
  const response = await fetch("dewpoint.json");
  if (!response.ok) throw Error("Missing plots");
  const data = await response.json();
  for (const type of ["grid", "gauge"]) {
    const control = select(type + "-sample");
    const grid = type === "grid";
    const names = ["PRISM", "gridMET", "75/25 blend"];
    const colors = ["#ae510a", "#7844b6", "#006852"];
    function draw() {
      const view = control.value;
      select(type + "-summary").textContent =
        scales[view][3] + " · Diagonal = equal dew points";
      select(type + "-plots").innerHTML = data[view]
        .map((row, i) =>
          plot(
            view,
            row,
            grid ? names[i] : "NOAA",
            grid ? "Daymet" : names[i],
            grid ? "#1974bb" : colors[i],
            grid,
          ),
        )
        .join("");
    }
    control.addEventListener("change", draw);
    draw();
  }
}
start().catch(() => {
  for (const type of ["grid", "gauge"])
    select(type + "-summary").textContent =
      "The scatter plots could not load. See the results below.";
});
