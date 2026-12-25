function annualBand(gap) {
  if (gap < -20) return "low";
  if (gap <= -5) return "lower";
  if (gap < 5) return "mid";
  if (gap <= 20) return "higher";
  return "high";
}

async function loadStudy() {
  const [keys, sets] = await read("daymet.json", document.body.dataset.study);
  const catalog = await read("catalog.json", document.body.dataset.catalog);
  const index = new Map(catalog.stations.map((s) => [s.key, s]));
  const sites = keys.map((key) => {
    const s = index.get(key);
    return [
      key,
      s.name,
      s.state,
      s.lon < -110 ? "west" : s.lon < -90 ? "central" : "east",
      Math.trunc(s.height),
      Math.trunc(s.ned[2] - s.ned[1]),
    ];
  });
  const drawMap = drawAtlas(await read("states.json"), (s) => {
    $("filter").value = s.key;
    $("metric").selectedIndex = 0;
    draw();
    $("filter").focus();
  });

  const $ = (id) => document.getElementById(id),
    months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" "),
    fmt = (x, n = 1) => x.toLocaleString("en-US", { maximumFractionDigits: n }),
    sign = (x, n) => (x > 0 ? "+" : "") + fmt(x, n);
  sets.forEach(([name], i) => $("metric").add(new Option(name, i)));
  months.forEach((name, i) => $("month").add(new Option(name, i)));
  let rows = [],
    bin = -1,
    pg = 0,
    graph = [],
    raw = false,
    unit = "",
    edges = [],
    labels = [];
  function draw() {
    const shown = [];
    sites.forEach(([key, name, state, region], i) => {
      const v = sets[0][2][i],
        gap = v[4];
      if (
        ($("region").value && region !== $("region").value) ||
        ($("tight").checked && v[5] > 5)
      )
        return;
      shown.push({
        ...index.get(key),
        annual: {
          grade: annualBand(gap),
          label: name + " · " + state + " · " + sign(gap, 1) + "%",
        },
      });
    });
    drawMap(shown, "annual");
    for (const band of $("bands").children) {
      const count = document.querySelectorAll(
        "#dots ." + band.className,
      ).length;
      band.querySelector("strong").textContent = fmt(count, 0);
    }
    const k = +$("metric").value,
      annual = k === 0;
    raw = $("units").value === "raw";
    $("month").disabled = annual;
    const data = sets[k][2];
    unit = sets[k][1];
    const cuts = raw
      ? [100, 2, 2, 5, 5, 0.5, 0.5][k]
      : k === 1 || k === 2 || k === 3
        ? 10
        : 5;
    edges = Array.from({ length: 12 }, (_, i) => (i - 4) * cuts);
    labels = [
      "<" + edges[0],
      ...edges.slice(1).map((v, i) => edges[i] + " to " + v),
      "≥" + edges.at(-1),
    ];
    graph = labels.map(() => 0);
    rows = [];
    bin = -1;
    pg = 0;
    data.forEach((values, i) => {
      const s = sites[annual ? i : Math.floor(i / 12)],
        m = annual ? -1 : i % 12;
      if (
        values[0] === null ||
        (!annual && +$("month").value >= 0 && +$("month").value !== m) ||
        ($("region").value && $("region").value !== s[3])
      )
        return;
      if (!annual) {
        const ref = (values[0] + values[1]) / 2;
        values = [
          ...values,
          values[2] - ref,
          (100 * (values[2] - ref)) / ref,
          (100 * Math.abs(values[0] - values[1])) / ref,
        ];
      }
      if ($("tight").checked && values[5] > 5) return;
      const x = values[raw ? 3 : 4];
      let b = edges.findIndex((e) => x < e);
      if (b === -1) b = edges.length;
      graph[b]++;
      rows.push({ s, m, x, b, values });
    });
    const n = rows.length,
      sorted = rows.map((r) => r.x).sort((a, b) => a - b);
    const q = (p) => {
      let v = (n - 1) * p,
        j = Math.floor(v);
      return sorted[j] + (v - j) * (sorted[Math.ceil(v)] - sorted[j]);
    };
    const stat = (name, value) =>
      "<div><small>" + name + "</small><b>" + value + "</b></div>";
    const U = raw ? "" : "%";
    $("stats").innerHTML =
      stat(annual ? "Stations" : "Station-months", fmt(n, 0)) +
      stat("Median gap", n ? sign(q(0.5), 2) + U : "—") +
      stat("10th percentile", n ? sign(q(0.1), 2) + U : "—") +
      stat("90th percentile", n ? sign(q(0.9), 2) + U : "—");
    $("axis").textContent = raw
      ? unit === "% of days"
        ? "Percentage points"
        : unit
      : "Gap (%)";
    $("plot").replaceChildren();
    const peak = Math.max(...graph, 1);
    graph.forEach((v, i) => {
      const btn = document.createElement("button");
      btn.disabled = !v;
      btn.innerHTML =
        "<strong>" +
        fmt(v, 0) +
        '</strong><i style="height:' +
        (v ? Math.max(1, (v / peak) * 66) : 0) +
        "%;background:" +
        (i <= 4 ? "#b65c28" : "#167567") +
        '"></i><span>' +
        labels[i] +
        "</span>";
      btn.onclick = () => {
        bin = bin === i ? -1 : i;
        pg = 0;
        table();
      };
      $("plot").append(btn);
    });
    $("read").textContent =
      "Each bar counts " +
      (annual ? "stations" : "station-months") +
      ". Select a bar to inspect its rows below. Select it again to clear.";
    table();
  }
  function table() {
    [...$("plot").children].forEach((el, i) => {
      el.classList.toggle("on", i === bin);
      el.setAttribute("aria-pressed", i === bin);
    });
    const filter = $("filter").value.toLowerCase().trim(),
      sort = $("sort").value;
    const data = rows
      .filter(
        (r) =>
          (bin < 0 || r.b === bin) &&
          r.s.slice(0, 3).join(" ").toLowerCase().includes(filter),
      )
      .sort((a, b) =>
        sort === "hi"
          ? b.x - a.x
          : sort === "lo"
            ? a.x - b.x
            : Math.abs(b.x) - Math.abs(a.x),
      );
    const pages = Math.max(1, Math.ceil(data.length / 15));
    pg = Math.min(pg, pages - 1);
    $("count").textContent =
      fmt(data.length) +
      " results" +
      (bin < 0 ? "" : " · " + labels[bin] + (raw ? "" : "%"));
    $("hint").textContent =
      "Grid values in " +
      unit +
      ". Gap in " +
      (unit === "% of days" ? "percentage points" : unit) +
      ". Search and sorting apply to this table only.";
    $("body").replaceChildren();
    for (const r of data.slice(pg * 15, pg * 15 + 15)) {
      const tr = $("body").insertRow(),
        title = tr.insertCell();
      const link = document.createElement("a");
      link.href = index.get(r.s[0]).url;
      link.textContent = r.s[1];
      title.append(link);
      const id = document.createElement("small");
      id.textContent = r.s[0];
      title.append(id);
      const d = r.m < 0 ? 1 : 2;
      [
        months[r.m] || "Year",
        ...r.values.slice(0, 3).map((v) => fmt(v, d)),
        sign(r.values[3], d),
        sign(r.values[4], 1) + "%",
        fmt(r.s[4]),
        fmt(r.s[5]),
      ].forEach((v, i) => {
        const c = tr.insertCell();
        c.textContent = v;
        if (i === 4 || i === 5) c.className = r.x < 0 ? "neg" : "key";
      });
    }
    $("page").textContent = "Page " + (pg + 1) + " of " + pages;
    $("prev").disabled = pg === 0;
    $("next").disabled = pg === pages - 1;
  }
  for (const id of ["metric", "month", "units", "region", "tight"])
    $(id).onchange = draw;
  $("prev").onclick = () => {
    pg--;
    table();
  };
  $("next").onclick = () => {
    pg++;
    table();
  };
  $("filter").oninput = $("sort").onchange = () => {
    pg = 0;
    table();
  };
  $("reset").onclick = () => {
    document.querySelectorAll("select").forEach((s) => (s.selectedIndex = 0));
    $("tight").checked = false;
    $("filter").value = "";
    draw();
  };
  draw();
}
async function read(url, hash) {
  const response = await fetch(url);
  if (!response.ok) throw Error("missing");
  const bytes = await response.arrayBuffer();
  if (hash) {
    const digest = Array.from(
      new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)),
      (x) => x.toString(16).padStart(2, "0"),
    ).join("");
    if (hash !== digest) throw Error("mismatch");
  }
  return JSON.parse(new TextDecoder().decode(bytes));
}
loadStudy().catch(() => {
  document.getElementById("chart").textContent =
    "Investigation data unavailable. Check the site files.";
});
