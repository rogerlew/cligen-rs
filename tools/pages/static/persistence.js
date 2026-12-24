"use strict";
const picker = document.getElementById("measure");
const reading = document.getElementById("reading");
const measures = {
  delta: [
    "Change in error in percentage points. Negative values mean leaving the grid out helped.",
    1.6,
    (x) => x.delta_mae,
  ],
  wins: [
    "Number of geographic blocks where leaving the grid out reduced error. More is better.",
    42,
    (x) => x.mae_wins,
  ],
  without: [
    "Mean absolute error in percentage points after removing each grid. Smaller is better.",
    11,
    (x) => x.without.mae,
  ],
  term: [
    "Each grid’s contribution to the blend’s bias in percentage points. Positive values raise the estimate above the gauge rate.",
    5,
    (x) => x.lower,
    (x) => x.upper,
  ],
  share: [
    "Average share of each probability calculation. Ranges account for one tie.",
    55,
    (x) => x.effective_share,
    (x) => x.share_upper,
  ],
  bias: [
    "Average difference from gauges in percentage points. Positive values mean the grid predicted rain too often.",
    11,
    (x) => x.alone.bias,
  ],
  alone: [
    "Mean absolute error in percentage points for each grid used alone. Smaller is better.",
    11,
    (x) => x.alone.mae,
  ],
};
const grids = { prism: "PRISM", gridmet: "gridMET", daymet: "Daymet" };
function cell(td, row, key) {
  const [, limit, value, upper] = measures[key];
  const signed = ["delta", "term", "bias"].includes(key);
  const lo = value(row) * (key === "wins" ? 1 : 100);
  const hi = upper ? upper(row) * 100 : lo;
  const format = (n) => (signed && n > 0 ? "+" : "") + n.toFixed(2);
  const label =
    key === "wins"
      ? lo + " / 42"
      : format(lo) +
        (hi > lo ? " to " + format(hi) : "") +
        (key === "share" ? "%" : "");
  const bar = document.createElement("span");
  bar.className = signed ? "track" : "track unsigned";
  const line = bar.appendChild(document.createElement("i"));
  const width = Math.min(1, Math.abs(lo) / limit) * (signed ? 50 : 100);
  line.style.width = width + "%";
  line.style.left = (signed ? (lo < 0 ? 50 - width : 50) : 0) + "%";
  line.style.background = signed && lo > 0 ? "#a7471a" : "#087060";
  td.append(bar, label);
}
function render(data) {
  const key = picker.value;
  reading.textContent = measures[key][0];
  const root = document.getElementById("transitions");
  root.replaceChildren();
  for (const [field, title] of [
    ["ww", "Rain after a wet day"],
    ["wd", "Rain after a dry day"],
  ]) {
    const table = document.createElement("table");
    table.id = field;
    table.createCaption().textContent = title;
    const head = table.createTHead().insertRow();
    for (const label of ["Grid", "Above 0 mm", "At least 1 mm"]) {
      const th = document.createElement("th");
      th.scope = "col";
      th.textContent = label;
      head.append(th);
    }
    const body = table.createTBody();
    for (const [id, name] of Object.entries(grids)) {
      const row = body.insertRow();
      const th = document.createElement("th");
      th.scope = "row";
      th.textContent = name;
      row.append(th);
      for (const tag of ["positive", "mm1"])
        cell(row.insertCell(), data[tag][field].sources[id], key);
    }
    if (["bias", "alone", "without"].includes(key)) {
      const reference = table.createTFoot().insertRow();
      const th = document.createElement("th");
      th.scope = "row";
      th.textContent = "B3.1";
      reference.append(th);
      for (const tag of ["positive", "mm1"]) {
        const blend = data[tag][field].blend;
        cell(reference.insertCell(), { alone: blend, without: blend }, key);
      }
    }
    root.append(table);
  }
}
fetch("persistence.json")
  .then((response) => {
    if (!response.ok) throw Error("missing study");
    return response.json();
  })
  .then((data) => {
    picker.onchange = () => render(data);
    render(data);
  })
  .catch(() => {
    reading.textContent = "Could not load the study. Check the site files.";
  });
