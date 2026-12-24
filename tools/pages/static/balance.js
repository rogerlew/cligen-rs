"use strict";
const elem = (id) => document.getElementById(id);
const labels = {
  p_mean: "Wet-day mean (mm)",
  p_sd: "Wet-day SD (mm)",
  p_skew: "Skew",
  ww: "Wet after wet",
  wd: "Wet after dry",
  wet: "Wet frequency",
  yield_mm: "Depth per day (mm)",
};
function render(report) {
  const study = report[elem("threshold").value];
  const scope = study[elem("implied").checked ? "implied" : "original"];
  const arm = scope[elem("arm").value],
    gate = arm.gate;
  const stat = elem("stat").value;
  const name = elem("arm").selectedOptions[0].text;
  const [months, stations, blocks] = study.support;
  elem("sample").textContent =
    months.toLocaleString("en-US") +
    " station-months · " +
    stations +
    " stations · " +
    blocks +
    " geographic blocks";
  elem("version").textContent = name;
  const gain = gate.relative_gain * 100;
  const result = gate.pass_gate ? "Passed" : "Failed";
  elem("verdict").textContent =
    name +
    " · " +
    Math.abs(gain).toFixed(2) +
    "% " +
    (gain >= 0 ? "lower" : "higher") +
    " combined error. Improved in " +
    gate.won +
    " of " +
    blocks +
    " blocks. " +
    result +
    " at this threshold.";
  const failures = [];
  if (gain < 2) failures.push("less than 2% overall improvement");
  if (gate.won * 2 <= blocks) failures.push("no majority of blocks improved");
  for (const [measure, fields] of [
    ["average absolute error", gate.mae_regressions],
    ["95th percentile of absolute error", gate.tail_regressions],
  ]) {
    for (const field of fields) failures.push(labels[field] + " — " + measure);
  }
  if (failures.length) {
    const list = document.createElement("ul");
    for (const issue of failures)
      list.appendChild(document.createElement("li")).textContent = issue;
    elem("verdict").append(list);
  }
  const limit = stat === "mae" ? 5 : 10;
  elem("legend").textContent =
    "Changes in " +
    (stat === "mae"
      ? "mean absolute error"
      : "the 95th percentile of absolute error") +
    ". Increases above " +
    limit +
    "% exceed the safeguard. The combined score always uses mean absolute errors.";
  const rows = elem("fields");
  rows.replaceChildren();
  const deltas = Object.keys(labels).map(
    (k) => 100 * (arm[stat][k] / scope["B3.1"][stat][k] - 1),
  );
  const bound = Math.max(...deltas.map(Math.abs), 75);
  Object.entries(labels).forEach(([key, label], i) => {
    const tr = rows.insertRow();
    const th = document.createElement("th");
    th.scope = "row";
    th.textContent = label;
    tr.append(th);
    for (const model of [scope["B3.1"], arm])
      tr.insertCell().textContent = model[stat][key].toFixed(4);
    const cell = tr.insertCell(),
      delta = deltas[i];
    const bar = document.createElement("span");
    bar.className = "track";
    const line = bar.appendChild(document.createElement("i"));
    const width = (50 * Math.abs(delta)) / bound;
    line.style.width = width + "%";
    line.style.left = (delta < 0 ? 50 - width : 50) + "%";
    line.style.background = delta < 0 ? "#087060" : "#a7471a";
    cell.append(
      bar,
      (delta > 0 ? "+" : "") +
        delta.toFixed(2) +
        "%" +
        (delta > limit ? " · Over limit" : ""),
    );
  });
}
fetch("balance.json")
  .then((response) => {
    if (!response.ok) throw Error("missing study");
    return response.json();
  })
  .then((report) => {
    for (const id of ["threshold", "arm", "stat", "implied"])
      elem(id).onchange = () => render(report);
    render(report);
  })
  .catch(() => {
    elem("verdict").textContent =
      "Could not load the study. Check the site files.";
  });
