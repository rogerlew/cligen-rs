"use strict";

// Calendar rows match the six native mask bits. Bearing accompanies speed.
const recordVariables = [
  { key: "temp", name: "Temperature", unit: "°C" },
  { key: "rh", name: "Relative humidity", unit: "%" },
  { key: "dew", name: "Dew point", unit: "°C" },
  { key: "rain", name: "Precipitation", unit: "mm" },
  { key: "wind", name: "Wind vector", unit: "m/s" },
  { key: "solar", name: "Solar radiation", unit: "J/m²" },
];

async function showRecord(s, params, esc) {
  const root = $("record");
  const types = [
    "Unfilled input",
    "Agency estimate",
    "Internal fill",
    "Supplemental",
    "Review flag",
  ];
  const grades = [
    "No accepted report",
    "Agency estimate",
    "Agency corrected",
    "Verified",
  ];
  const levels = ["years", "months", "days"];
  const sn = s.network === "SNOTEL";
  const pad = (n) => String(n).padStart(2, "0");
  const clock = (h) => pad(h) + ":00";
  const number = (v) => {
    if (v == null) return "—";
    if (v !== 0 && Math.abs(v) < 0.00001) return v.toExponential(3);
    return v.toLocaleString("en-US", { maximumFractionDigits: 5 });
  };
  const variableIndex = (key) =>
    recordVariables.findIndex((v) => v.key === key);
  const first = s.first_local.slice(0, 10),
    last = s.last_local.slice(0, 10);
  const dayCount = (year, m) => new Date(Date.UTC(year, m, 0)).getUTCDate();
  const bounds = (d) => (d < first ? first : d > last ? last : d);
  const index = await window.stationRecords.index(s.network, s.station);
  const years = new Map(index.years.map((y) => [y.year, y.months]));
  const category = (h, v) => {
    if (h.outside & (1 << v)) return 3;
    if (h.fill & (1 << v)) return 2;
    return h.grades[v] === 1 ? 1 : 0;
  };
  function counts(hours, v) {
    const totals = [0, 0, 0, 0, 0];
    for (const h of hours) {
      if (!h) continue;
      totals[category(h, v)]++;
      if (h.review & (1 << v)) totals[4]++;
    }
    return totals;
  }
  function source(h) {
    if (!h) return "Outside station record";
    const status = category(h, variable);
    if (status) return types[status];
    if (variable === 3 && [1, 2].includes(h.ingest)) return "Recovered report";
    if (variable === 3 && h.ingest === 3) return "Revised report";
    if (h.raw[variable] == null) return "Unfilled input";
    return h.grades[variable] === 2 ? "Agency corrected" : "Direct report";
  }
  const flagged = (h) => h && Boolean(h.review & (1 << variable));
  const measures = recordVariables
    .map((v) => `<option value="${v.key}">${v.name}</option>`)
    .join("");
  let date = params.get("date") ?? last;
  let variable = variableIndex(params.get("variable") ?? "rain");
  let hour =
    params.get("hour") ??
    (params.has("date") ? "12" : s.last_local.slice(11, 13));
  let level = levels.indexOf(
    params.get("level") ?? (params.has("date") ? "days" : "years"),
  );
  let share = params.get("share") ?? "0";
  if (
    !/^\d{4}-\d\d-\d\d$/.test(date) ||
    bounds(date) !== date ||
    !Number.isFinite(Date.parse(date)) ||
    new Date(date).toISOString().slice(0, 10) !== date ||
    !/^(?:[01]?\d|2[0-3])$/.test(hour) ||
    variable < 0 ||
    level < 0 ||
    !/^[0-4]$/.test(share)
  )
    throw Error("Invalid record date, hour, variable or calendar view.");
  hour = Number(hour);
  share = Number(share);
  root.removeAttribute("role");
  root.innerHTML = `<section class="card record-calendar">
    <div class="matrix-top"><h2>Hourly record</h2>
    <select id="recordShare" aria-label="Calendar display">${types.map((label, i) => `<option value="${i}">${label} %</option>`).join("")}</select></div>
    <div class="station-overview"><div id="recordTabs" role="tablist" aria-label="Record calendar" class="annual">
    ${levels.map((key, i) => `<button role="tab" id="recordTab${i}" aria-controls="recordCalendar" data-level="${i}"></button>`).join("")}</div></div>
    <p>Choose a year, month and day in a variable row. Percentages use hours inside the record. Arrow keys move between cells.</p>
    <div class="key">0% <b></b> 100% &nbsp; <span><i class="review-mark"></i> Review flag</span><span>— Outside record</span></div>
    <div class="tablebox" id="recordCalendar" role="tabpanel"></div>
    <p id="recordSummary" aria-live="polite"></p>
    <p>Unfilled input includes direct, corrected, derived and recovered reports. Here we count agency estimates separately. Supplemental values extend beyond sensor coverage. Review flags can overlap any source.</p>
    <p>Wind flags cover speed and direction together. A change to direction alone can flag a measured speed.${sn ? " The calendar uses the speed grade for agency estimates." : ""}</p>
    </section>
    <section class="card record-daily">
    <div class="record-pick">
    <select id="recordVariable" aria-label="Hourly variable">${measures}</select>
    <input type="date" id="recordDate" aria-label="Local date" min="${first}" max="${last}" />
    <select id="recordHour" aria-label="Local hour">${Array.from({ length: 24 }, (_, h) => `<option value="${h}">${clock(h)}</option>`).join("")}</select>
    <button id="copyRecord">Copy hour link</button></div>
    <p>Hours start in local standard time, fixed UTC${s.offset_hours}. Select a point or choose an hour to inspect its source.</p>
    <div id="recordResult" role="status"></div>
    <div id="recordBody"><div class="record-layout"><div class="station-plot"><div id="chart" class="padded"><div id="recordPlot"></div>
      <details><summary>Hourly data table</summary><div id="recordTable"></div></details></div></div>
      <aside><div id="recordDetails" aria-live="polite"></div><div id="recordControl"></div></aside></div>
      <p class="record-files"><a download id="recordDownload"></a> &nbsp; · &nbsp; <a download id="dailyDownload" href="${esc(index.daily)}">Daily Parquet · all years</a> &nbsp; · &nbsp; <a download href="${esc(index.manifest)}">Provenance manifest</a></p>
    </div></section>`;
  const tabs = $("recordTabs").querySelectorAll("button");
  const grid = $("recordCalendar");
  const year = () => Number(date.slice(0, 4)),
    month = () => Number(date.slice(5, 7));
  const group = () => date.slice(0, [4, 7, 10][level]);
  let dataset,
    loaded,
    selectedDay,
    request = 0;
  function calendarPeriods() {
    if (level === 0) {
      return Array.from({ length: 30 }, (_, i) => {
        const y = 1996 + i,
          months = years.get(y) ?? [];
        return {
          key: String(y),
          label: y,
          rows: recordVariables.map((_, v) =>
            types.map((_, t) => months.reduce((sum, m) => sum + m[v][t], 0)),
          ),
        };
      });
    }
    if (level === 1)
      return years.get(year()).map((rows, m) => ({
        key: year() + "-" + pad(m + 1),
        label: us2027.months[m],
        rows,
      }));
    return dataset.days
      .filter((d) => d.date.slice(0, 7) === date.slice(0, 7))
      .map((d) => ({
        key: d.date,
        label: Number(d.date.slice(-2)),
        rows: recordVariables.map((_, v) => counts(d.hours, v)),
      }));
  }
  function description(key, v, totals) {
    return [
      key,
      recordVariables[v].name,
      ...totals.map((n, i) => types[i] + " " + fmt(n) + " h"),
    ].join(" · ");
  }
  function calendar(focus = false) {
    const periods = calendarPeriods();
    tabs.forEach((b, i) => {
      b.textContent = [
        "Years",
        String(year()),
        us2027.months[month() - 1] + " " + year(),
      ][i];
      b.tabIndex = i === level ? 0 : -1;
      b.setAttribute("aria-selected", i === level);
    });
    grid.setAttribute("aria-labelledby", tabs[level].id);
    grid.innerHTML = `<table aria-label="${levels[level]} · ${types[share]} percent"><thead><tr><th>Measure</th>${periods.map((p) => `<th scope="col">${p.label}</th>`).join("")}</tr></thead>
    <tbody>${recordVariables
      .map(
        ({ key, name }, v) =>
          `<tr><th scope="row">${name}</th>${periods
            .map(({ key: period, rows }) => {
              const totals = rows[v],
                n = totals[0] + totals[1] + totals[2] + totals[3];
              const fraction = n ? totals[share] / n : 0;
              const percent = fraction * 100;
              const label = n
                ? description(period, v, totals)
                : period + " · " + name + " · Outside record";
              const selected = period === group() && v === variable;
              if (selected) $("recordSummary").textContent = label;
              const text = !n
                ? "—"
                : percent > 0 && percent < 1
                  ? "&lt;1"
                  : percent < 100 && percent > 99
                    ? "&gt;99"
                    : Math.round(percent);
              return `<td><button data-period="${period}" data-variable="${key}" title="${label}" aria-label="${label}" aria-pressed="${selected}" tabindex="${selected ? 0 : -1}" ${n ? "" : "disabled"} style="--fill:${n ? `hsl(170 46% ${97 - 74 * fraction}%)` : "#f3f5f5"};--fg:${fraction > 0.85 ? "white" : "#011111"}">${text}${totals[4] ? '<i class="review-mark"></i>' : ""}</button></td>`;
            })
            .join("")}</tr>`,
      )
      .join("")}</tbody></table>`;
    const selected = grid.querySelector('[aria-pressed="true"]');
    if (focus) selected.focus({ preventScroll: true });
    const left =
      selected.getBoundingClientRect().left - grid.getBoundingClientRect().left;
    if (
      left < grid.querySelector("th").offsetWidth ||
      left + selected.offsetWidth > grid.clientWidth
    )
      grid.scrollLeft += left - grid.clientWidth * 0.63;
  }

  // The station page's line plot uses twelve month positions. Here the
  // horizontal scale is 24 interval starts, with gaps at absent observations.
  function plot() {
    const { name, unit } = recordVariables[variable];
    const series = [
      ["raw", "Raw report", "#5c677c"],
      ["values", "Assembled", "#006852"],
    ];
    const hours = selectedDay.hours;
    const points = series.map(([key]) =>
      hours.map((h) => h?.[key][variable] ?? null),
    );
    const all = points.flat().filter((v) => v !== null);
    if (!all.length) {
      $("recordPlot").textContent = "No hourly values for this day.";
      return;
    }
    const min = Math.min(...all),
      max = Math.max(...all),
      pad = Math.max((max - min) * 0.1, Math.abs(max) * 0.01, 0.001),
      nonnegative = [1, 3, 4, 5].includes(variable) && min >= 0,
      low = nonnegative ? Math.max(0, min - pad) : min - pad,
      high =
        variable === 1 && max <= 100 ? Math.min(100, max + pad) : max + pad;
    const x = (i) => 87 + 20.5 * i,
      y = (v) => 22 + (174 * (high - v)) / (high - low);
    function line(data, index) {
      let path = "";
      data.forEach((v, i) => {
        if (v != null)
          path += (data[i - 1] == null ? "M" : "L") + x(i) + " " + y(v);
      });
      return `<g stroke="${series[index][2]}" stroke-width="${index ? 3.5 : 2}" fill="none"><path d="${path}" stroke-dasharray="${index ? "none" : "6 4"}"/>${data.map((v, i) => (v == null ? "" : `<circle cx="${x(i)}" cy="${y(v)}" r="${hour === i ? 4 : 2.5}" fill="white" />`)).join("")}</g>`;
    }
    const axis = Array.from({ length: 5 }, (_, i) => {
      const v = low + (i * (high - low)) / 4;
      const label = v.toLocaleString("en-US", {
        notation: "compact",
        maximumSignificantDigits: high - low < Math.abs(high) * 0.1 ? 4 : 3,
      });
      return `<path d="M69 ${y(v)} H575" stroke="#dce4e5"/><text x="62" y="${y(v) + 4}" text-anchor="end">${label}</text>`;
    }).join("");
    const labels = hours
      .map((_, i) =>
        i % 3
          ? ""
          : `<text x="${x(i)}" y="222" text-anchor="middle">${clock(i)}</text>`,
      )
      .join("");
    const review = hours
      .map((h, i) =>
        flagged(h) ? `<circle cx="${x(i)}" cy="9" r="4" fill="#c25500"/>` : "",
      )
      .join("");
    $("recordPlot").innerHTML =
      `<div class="panelhead"><h2>${name} · ${date}</h2><span class="minor">${unit}</span></div>
      <div class="plot"><svg viewBox="0 0 590 232" role="img" aria-label="Hourly ${name}. Numeric equivalents follow.">
      ${axis}<rect x="${x(hour) - 10}" y="14" width="20" height="191" fill="#e4f5ee"/>${points.map(line).join("")}${labels}${review}</svg>
      <div class="hotspots" aria-hidden="true">${hours.map((h, i) => `<button type="button" tabindex="-1" data-hour="${i}" title="${clock(i)} · ${source(h)} · ${number(h?.values[variable])} ${unit}${flagged(h) ? " · Review flag" : ""}"></button>`).join("")}</div></div>
      <div class="series"><strong>${clock(hour)}</strong>${series.map(([, label, color], i) => `<button type="button" data-series="${i}" aria-pressed="true" style="--series:${color}">${label} <b>${number(points[i][hour])} ${unit}</b></button>`).join("")}</div>`;
    const lines = $("recordPlot").querySelectorAll("svg > g");
    for (const b of $("recordPlot").querySelectorAll("[data-series]")) {
      const i = Number(b.dataset.series);
      const toggle = () => {
        lines[i].style.display = hidden.has(i) ? "none" : "";
        b.setAttribute("aria-pressed", !hidden.has(i));
      };
      toggle();
      b.onclick = () => {
        if (hidden.has(i)) hidden.delete(i);
        else hidden.add(i);
        toggle();
      };
    }
  }
  const hidden = new Set();
  function hourly() {
    const h = selectedDay.hours[hour];
    const { unit } = recordVariables[variable];
    plot();
    $("recordHour").value = hour;
    const stamp = new Date(
      Date.parse(date) + (hour - s.offset_hours) * 3600000,
    ).toISOString();
    const utc = stamp.slice(0, 10) + " " + stamp.slice(11, 16) + " UTC";
    const row = (label, v) => `<div><dt>${label}</dt><dd>${v}</dd></div>`;
    const value = (v) => (v == null ? "—" : number(v) + " " + unit);
    const bearing = (v) => (v == null ? "—" : number(v) + "°");
    $("recordTable").innerHTML = us2027.wrapTable(
      [
        "Local hour",
        "Assembled · " + unit,
        "Raw · " + unit,
        "Source",
        "Review",
      ],
      selectedDay.hours
        .map(
          (r, i) =>
            `<tr ${i === hour ? 'aria-current="true"' : ""}><th scope="row">${clock(i)}</th><td>${number(r?.values[variable])}</td><td>${number(r?.raw[variable])}</td><td>${source(r)}</td><td>${flagged(r) ? "Flag" : "—"}</td></tr>`,
        )
        .join(""),
    );
    $("recordDetails").innerHTML =
      `<h2>${date} · ${clock(hour)}</h2><p>${utc}</p><dl>
      ${row("Source", source(h))}
      ${
        h
          ? row("Assembled", value(h.values[variable])) +
            row("Raw report", value(h.raw[variable])) +
            (sn
              ? row(
                  variable === 4 ? "Speed status" : "Agency status",
                  grades[h.grades[variable] ?? 0],
                )
              : "") +
            (variable === 4
              ? row("Direction", bearing(h.values[6])) +
                row("Raw direction", bearing(h.raw[6])) +
                (sn ? row("Direction status", grades[h.grades[6]]) : "")
              : "") +
            (variable === 3 ? row("Rain input", rainInput(h)) : "")
          : ""
      }
      </dl>${flagged(h) ? `<p class="warn">Review flag · ${sn ? "A warning may apply even when the report was retained." : "Replaced after screening."}</p>` : ""}`;
    $("recordControl").innerHTML = variable === 3 ? dailyRain() : "";
  }
  function rainInput(h) {
    if (sn)
      return (
        {
          0: "Hourly report",
          7: "P7 background",
          8: "P8 background",
          9: "Reduced to match total",
          10: "Added residual",
          11: "No residual",
        }[h.method] ?? "—"
      );
    const exclusion = [
      "Gauge unavailable",
      "Instrument outage",
      "Truncated report",
      "Rejected on review",
    ][h.ingest - 4];
    if (exclusion || h.control)
      return [
        exclusion,
        ["No daily constraint", "Daily constraint", "Shifted daily constraint"][
          h.control
        ],
      ]
        .filter(Boolean)
        .join(" · ");
    return h.fill & 8 ? "No daily constraint" : source(h);
  }
  function dailyRain() {
    const d = selectedDay;
    const hours = d.hours.filter(Boolean);
    const total = hours.reduce((a, h) => a + h.values[3], 0);
    const title = hours.length === 24 ? "Daily total" : "Partial total";
    const actions = {
      matched: "Hourly amounts matched the daily control.",
      direct: "Used direct readings without a primary daily control.",
      prior: "Retained the prior reconstruction.",
      scaled: "Reduced hourly reports in proportion to their amounts.",
      gauge: "Added water using gauge timing.",
      grid: "Added water using grid timing.",
      era: "Added water using ERA5 timing.",
      uniform:
        "Spread the residual evenly over the day. Peak timing is uncertain.",
    };
    return `<div class="control"><strong>${title} · ${number(total)} mm</strong>
      <p>${hours.length} assembled hours</p>
      ${sn ? `<p>Daily report · ${d.control == null ? "Missing" : number(d.control) + " mm · " + grades[d.grade]}</p>` : ""}
      ${d.pulseRejected ? `<p class="warn">Daily pulse rejected. The reported amount did not constrain this reconstruction.</p>` : ""}
      ${d.action ? `<p><a href="methods.html#porter">Porter Canyon reconciliation</a> · ${actions[d.action]}</p>` : ""}</div>
      ${d.review ? `<p class="warn">Daily timing review${d.weakTiming ? " · weak timing evidence" : ""}. This check is separate from hourly flags.</p>` : ""}`;
  }

  function syncURL() {
    const q = new URLSearchParams(params);
    q.set("variable", recordVariables[variable].key);
    q.set("date", date);
    q.set("hour", hour);
    q.set("level", levels[level]);
    q.set("share", share);
    history.replaceState(null, "", "index.html?" + q);
    $("copyRecord").textContent = "Copy hour link";
  }
  async function render(focus = false) {
    const current = ++request;
    $("recordVariable").value = recordVariables[variable].key;
    $("recordDate").value = date;
    $("recordShare").value = share;
    syncURL();
    if (loaded !== year()) {
      $("recordBody").hidden = true;
      $("recordResult").textContent = "Loading " + year() + "…";
      $("recordHour").disabled = $("copyRecord").disabled = true;
      if (level < 2) calendar(focus);
      else {
        grid.innerHTML = "";
        $("recordSummary").textContent = "";
      }
      let result;
      try {
        result = await window.stationRecords.year(s.network, s.station, year());
      } catch (error) {
        if (request === current)
          $("recordResult").textContent =
            "Cannot load " + year() + ". " + error.message;
        return;
      }
      if (current !== request) return;
      dataset = result;
      loaded = year();
    }
    selectedDay = dataset.days.find((d) => d.date === date);
    $("recordDownload").href = dataset.parquet;
    $("recordDownload").textContent = "Download " + year() + " hourly Parquet";
    $("recordResult").textContent = "";
    $("recordBody").hidden = false;
    $("recordHour").disabled = $("copyRecord").disabled = false;
    calendar(focus);
    hourly();
  }
  us2027.setupTabs("#recordTabs", (button) => {
    level = Number(button.dataset.level);
    render();
  });
  grid.onclick = (e) => {
    const b = e.target.closest("button");
    if (!b || b.disabled) return;
    const key = b.dataset.period;
    const y = Number(key.slice(0, 4)),
      m = level ? Number(key.slice(5, 7)) : month();
    const day =
      level === 2
        ? Number(key.slice(-2))
        : Math.min(Number(date.slice(-2)), dayCount(y, m));
    date = bounds(y + "-" + pad(m) + "-" + pad(day));
    variable = variableIndex(b.dataset.variable);
    const drill = level < 2;
    if (drill) level++;
    render(true);
    if (!drill && matchMedia("(max-width: 720px)").matches)
      root.querySelector(".record-daily").scrollIntoView({ block: "start" });
  };
  grid.onkeydown = (e) => {
    const b = e.target.closest("button");
    const moves = {
      ArrowUp: [-1, 0],
      ArrowDown: [1, 0],
      ArrowLeft: [0, -1],
      ArrowRight: [0, 1],
    };
    const step = moves[e.key];
    if (!b || !step) return;
    e.preventDefault();
    const row = (variableIndex(b.dataset.variable) + step[0] + 6) % 6;
    const cells = grid.querySelectorAll(
      `[data-variable="${recordVariables[row].key}"]:enabled`,
    );
    const current = Array.from(cells).findIndex(
      (c) => c.dataset.period === b.dataset.period,
    );
    const next = cells[(current + step[1] + cells.length) % cells.length];
    b.tabIndex = -1;
    next.tabIndex = 0;
    next.focus();
  };
  $("recordShare").onchange = (e) => {
    share = Number(e.target.value);
    render();
  };
  $("recordDate").onchange = (e) => {
    if (!e.target.value || !e.target.validity.valid) {
      e.target.value = date;
      return;
    }
    date = e.target.value;
    level = 2;
    render();
  };
  $("recordVariable").onchange = (e) => {
    variable = variableIndex(e.target.value);
    render();
  };
  $("recordHour").onchange = (e) => {
    hour = Number(e.target.value);
    syncURL();
    hourly();
  };
  $("recordPlot").onclick = (e) => {
    const b = e.target.closest("[data-hour]");
    if (!b) return;
    hour = Number(b.dataset.hour);
    syncURL();
    hourly();
  };
  $("copyRecord").onclick = async () => {
    try {
      await navigator.clipboard.writeText(location.href);
      $("copyRecord").textContent = "Link copied";
    } catch {
      window.prompt("Copy hour link", location.href);
    }
  };
  await render();
}
