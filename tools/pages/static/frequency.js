"use strict";
(() => {
  const get = (id) => document.getElementById(id);
  function update() {
    const days = Number(get("wet-days").value);
    const percent = Number(get("persist").value);
    const starts = days * (100 - percent);
    const dry = 30 - days;
    get("n").textContent = days;
    get("w").textContent = percent + "%";
    get("worked").textContent =
      starts > 100 * dry
        ? "This combination would require more than a 100% chance of rain after a dry day. Reduce wet days or increase the chance of rain continuing."
        : "Rain after a dry day would need a " +
          (starts / dry).toFixed(1) +
          "% chance. Rainfall would average " +
          (72 / days).toFixed(2) +
          " mm per wet day.";
  }
  get("wet-days").oninput = update;
  get("persist").oninput = update;
  update();
})();
