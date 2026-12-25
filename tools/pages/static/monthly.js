"use strict";
(() => {
  const get = (id) => document.getElementById(id);
  const names = [
    "All months",
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
  ];
  for (const name of names.slice(1)) get("period").add(new Option(name));
  get("days").oninput = () => {
    const n = Number(get("days").value);
    get("example").textContent =
      "72 mm ÷ " +
      n +
      " wet " +
      (n === 1 ? "day" : "days") +
      " = " +
      (72 / n).toFixed(2) +
      " mm per wet day";
  };
  function row(body, label, values) {
    const tr = body.insertRow();
    const title = document.createElement("th");
    title.scope = "row";
    title.textContent = label;
    tr.append(title);
    for (const v of values) tr.insertCell().textContent = v.toFixed(2);
  }
  function render(report) {
    const tag = get("threshold").value;
    const rows = report[tag];
    const entry = rows[get("period").selectedIndex];
    const view = get("view").value;
    get("coverage").textContent =
      entry.months.toLocaleString("en-US") +
      " station-months · " +
      entry.sites +
      " stations · " +
      entry.blocks +
      " geographic blocks. " +
      (tag === "mm1"
        ? "Amounts below 1 mm are excluded."
        : "All precipitation counts.");
    get("explain").textContent = {
      estimate:
        "Grids and gauges report counted wet days. The two models estimate wet days from rain probabilities.",
      bias: "Positive values mean the estimate was too high. Negative values mean it was too low.",
      mae: "We averaged the size of each error without its sign. Smaller values mean closer agreement with gauges.",
    }[view];
    const table = get("sources").tBodies[0];
    table.replaceChildren();
    function add(name, x) {
      row(table, name, [x.depth_mm, x.wet_days, x.mean_mm]);
    }
    if (view === "estimate") add("Gauges", entry.gauge);
    for (const [key, name] of Object.entries({
      prism: "PRISM",
      gridmet: "gridMET",
      daymet: "Daymet",
      "B3.5": "B3.5",
      "B3.6": "B3.6",
    }))
      add(name, entry.models[key][view]);
    const months = get("months").tBodies[0];
    months.replaceChildren();
    const field = get("quantity").value;
    rows.slice(1).forEach((item, i) => {
      const a = item.models["B3.5"].mae[field],
        b = item.models["B3.6"].mae[field];
      row(months, names[i + 1].slice(0, 3), [a, b, b - a]);
    });
  }
  fetch("by_month.json")
    .then((response) => {
      if (!response.ok) throw Error("missing monthly data");
      return response.json();
    })
    .then((report) => {
      for (const key of ["period", "view", "threshold", "quantity"])
        get(key).addEventListener("change", () => render(report));
      render(report);
    })
    .catch(() => {
      get("coverage").textContent =
        "Could not load monthly data. Check the site files.";
    });
})();
