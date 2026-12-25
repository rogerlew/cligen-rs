"use strict";
const positions = document.getElementById("positions");
const support = document.getElementById("support");
fetch("independence.json")
  .then((response) => {
    if (!response.ok) throw Error("Missing inventory");
    return response.json();
  })
  .then(({ sites }) => {
    function update() {
      const points = Object.values(sites).map((s) => s[positions.value]);
      const count = (grid) =>
        new Set(points.map((p) => p[grid].join(","))).size;
      support.textContent =
        points.length +
        " gauges share " +
        count("prism") +
        " PRISM cells, " +
        count("daymet") +
        " Daymet cells and " +
        count("gridmet") +
        " gridMET cells.";
    }
    positions.onchange = update;
    update();
  })
  .catch(() => {
    support.textContent =
      "Could not load the location comparison. Check the site files.";
  });
