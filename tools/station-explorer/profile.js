"use strict";
// The map and profile share the same checksummed catalog. Profile assets are
// classic scripts containing just one string so the site works on disk.
async function showProfile({ release, stations, profiles }, params) {
  const s = stations.find(
    (v) =>
      v.network === params.get("network") &&
      v.station === params.get("station"),
  );
  if (params.get("release") !== release || !s)
    throw Error("Unknown release or station.");
  const id = s.network + "/" + s.station;
  const months =
    "January February March April May June July August September October November December".split(
      " ",
    );
  const labels = {
    daily_precip_mm: "Daily precipitation",
    wet_frequency: "Wet-day frequency",
    wet_mm: "Wet-day amount",
    wet_sd_mm: "Wet-day SD",
    wet_skew: "Wet-day skew",
    wet_after_wet: "Wet after wet",
    wet_after_dry: "Wet after dry",
    mx1_mm_h: "1 h peak",
    mx30_mm_h: "30 min peak",
    tmax_c: "Maximum temperature",
    tmin_c: "Minimum temperature",
    tmax_sd_c: "Maximum temp. SD",
    tmin_sd_c: "Minimum temp. SD",
    rhmax_pct: "Maximum RH",
    rhmin_pct: "Minimum RH",
    rhmax_sd_pct: "Maximum RH SD",
    rhmin_sd_pct: "Minimum RH SD",
    dew_c: "Dew point",
    solar_mj_m2: "Solar radiation",
    solar_sd_mj_m2: "Solar radiation SD",
    wind_ms: "Wind speed",
  };
  const fields = Object.keys(labels);
  const tabs = {
    climate: "Climate",
    quality: "Monthly evidence",
    sources: "Provenance",
  };
  let field = params.get("field") ?? "daily_precip_mm",
    month = Number(params.get("month") ?? 1);
  let tab = params.get("tab") ?? "quality";
  if (
    !fields.includes(field) ||
    !Number.isInteger(month) ||
    month < 1 ||
    month > 12 ||
    !Object.hasOwn(tabs, tab) ||
    params.has("field") !== params.has("month")
  )
    throw Error("Unknown parameter, month or view.");
  const esc = (v) =>
    String(v)
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;");
  const unit = (x) =>
    ({
      fraction: "%",
      degC: "°C",
      1: "",
      "MJ/m2": "MJ/m²",
      "percentage points": "pp",
    })[x.units] ?? x.units;
  const display = (x, v = x.estimate, precision = 2) =>
    v == null
      ? "—"
      : (v * (x.units === "fraction" ? 100 : 1)).toLocaleString("en-US", {
          maximumFractionDigits: precision,
        });
  const value = (x) => display(x) + " " + unit(x);
  const pct = (v, n) =>
    n
      ? ((v * 100) / n).toLocaleString("en-US", { maximumFractionDigits: 1 }) +
        "%"
      : "—";
  const sel = (a, b) => (a === b ? "selected" : "");
  const sn = s.network === "SNOTEL";
  const ids = profiles.sources;
  $("pending").textContent = "Loading " + s.name + "…";
  await new Promise((ok, bad) => {
    const script = document.createElement("script");
    script.src = "profiles/" + s.profile + ".js";
    script.onload = ok;
    script.onerror = () => bad(Error("Station profile unavailable."));
    document.head.append(script);
  });
  const text = window.profilePayload;
  const bytes = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(text),
  );
  if (
    Array.from(new Uint8Array(bytes), (v) =>
      v.toString(16).padStart(2, "0"),
    ).join("") !== s.profile
  )
    throw Error("Profile checksum mismatch.");
  const data = JSON.parse(text);
  if (data.release !== release || data.id !== id)
    throw Error("Profile ID mismatch.");
  const unpack = (key) =>
    data[key].map((row) =>
      Object.fromEntries(profiles[key].map((k, i) => [k, row[i]])),
    );
  const cells = unpack("cells"),
    wind = unpack("wind"),
    series = Object.fromEntries(
      fields.map((k) => [k, cells.filter((c) => c.parameter === k)]),
    );
  for (const key of fields)
    if (
      series[key].length !== 12 ||
      series[key].some((c, i) => c.month !== i + 1)
    )
      throw Error("Incomplete monthly evidence.");
  const root = $("profile");
  const base = new URLSearchParams(params);
  for (const k of ["field", "month", "tab"]) base.delete(k);
  const back = "index.html?" + base;
  const link = (which, k = field, m = month) => {
    const q = new URLSearchParams(base);
    if (which === "quality") {
      q.set("field", k);
      q.set("month", m);
    } else q.set("tab", which);
    return "index.html?" + q;
  };
  const header = esc(s.name) + ", " + s.state;
  document.title = s.name + " · CLIGEN";
  document.querySelector(".intro").hidden = true;
  $("pending").hidden = true;
  document.querySelector(".skip").href = "#profileBody";
  document.querySelector("nav a").href = back;
  root.innerHTML = `<div class="crumb"><a href="${back}" id="returnMap">← Station map</a><span>${release}</span></div>
    <div class="station-title"><div><div class="byline"><i class="${s.network}"></i>${s.network} &nbsp; / &nbsp; ${s.station}</div>
    <h1>${header}</h1><p>${s.latitude}°, ${s.longitude}° &nbsp; · &nbsp; ${fmt(s.elevation_m)} m &nbsp; · &nbsp; ${s.climate_class} &nbsp; · &nbsp; UTC${s.offset_hours}</p></div>
    <div class="period"><small>Station climatology</small><strong>${s.first_local.slice(0, 10)} – ${s.last_local.slice(0, 10)}</strong>${s.whole_years_in_span} whole calendar years</div></div>
    <div class="tabstrip">${Object.entries(tabs)
      .map(
        ([k, name]) =>
          `<a ${tab === k ? 'aria-current="page"' : ""} href="${link(k)}">${name}</a>`,
      )
      .join("")}</div>
    <div id="profileBody" tabindex="-1"></div>`;
  root.hidden = false;
  function chart(key, selected = 0) {
    const xs = series[key],
      hasRaw = xs.some((c) => c.baseline !== null);
    const values = xs
      .flatMap((c) => [c.estimate, c.baseline])
      .filter(Number.isFinite);
    const low = Math.min(0, ...values),
      high = Math.max(0, ...values);
    const y = (v) => Math.round(132 - (114 * (v - low)) / (high - low || 1));
    const guides = [
      high,
      low < 0 && high > 0 ? 0 : low + (high - low) / 2,
      low,
    ];
    const paths = xs.map((c, i) => {
      const x = 44 + i * 31;
      const fill = c.month === selected ? "#0c594e" : "#54a99c";
      return `<g>${c.month === selected ? `<rect fill="#e6f3ef" x="${x - 14}" width="28" height="163" rx="5"/>` : ""}
      ${c.estimate === null ? "" : `<rect x="${x - 9}" y="${Math.min(y(0), y(c.estimate))}" width="18" height="${Math.max(1, Math.abs(y(c.estimate) - y(0)))}" rx="2" fill="${fill}"/>`}
      ${c.baseline === null ? "" : `<circle cx="${x}" cy="${y(c.baseline)}" r="3.8" stroke="white" stroke-width="1.4" fill="#a24912"/>`}
      <text x="${x}" y="153" text-anchor="middle">${months[i].slice(0, 3)}</text></g>`;
    });
    return `<div class="plot"><svg viewBox="0 0 405 165" aria-hidden="true">
      ${[...new Set(guides)].map((g) => `<text x="26" text-anchor="end" y="${y(g) + 4}">${display(xs[0], g, 1)}</text><line x1="31" x2="403" y1="${y(g)}" y2="${y(g)}" stroke="#cddddd"/>`).join("")}
      ${paths.join("")}</svg><div class="hotspots">${xs
        .map((c, i) => {
          const title = $title(c);
          return `<a href="${link("quality", key, i + 1)}" aria-label="${title}" title="${title}" data-time="${i + 1}"></a>`;
        })
        .join("")}</div></div>
      <div class="plotkey"><span>Assembled</span>${hasRaw ? "<span>Observed baseline</span>" : "No observed baseline"}</div>`;
  }
  function $title(c) {
    return (
      months[c.month - 1] +
      " · " +
      labels[c.parameter] +
      " · " +
      value(c) +
      " · " +
      fmt(c.sample_n) +
      " " +
      sampleType(c) +
      (c.baseline == null
        ? ""
        : " · Baseline " +
          display(c, c.baseline) +
          " " +
          unit(c) +
          " over " +
          fmt(c.baseline_n) +
          " " +
          sampleType(c))
    );
  }
  function sampleType(c) {
    return {
      days: "days",
      wet_days: "wet days",
      complete_months: "complete months",
      wet_antecedents: "days following rain",
      dry_antecedents: "days following dry weather",
    }[c.denominator];
  }
  function rose(m) {
    const sectors = wind.filter((w) => w.month === m),
      calm = sectors[0];
    const max = Math.max(0.00001, ...sectors.slice(1).map((w) => w.frequency));
    const blades = sectors.slice(1).map((w, i) => {
      const r = (74 * w.frequency) / max;
      return `<path transform="rotate(${i * 22.5})" d="M0 0 L${-r * 0.175} ${-r * 0.985} L${r * 0.175} ${-r * 0.985} Z" fill="#177a6a"><title>${w.sector} · ${pct(w.frequency, 1)}</title></path>`;
    });
    return `<div class="rose"><svg role="img" aria-label="${months[m - 1]} wind from each direction" viewBox="-97 -97 194 194">
      ${[18.5, 37, 55.5, 74].map((r) => `<circle r="${r}" fill="none" stroke="#d4e1df"/>`).join("")}
      ${blades.join("")}<text y="-80">N</text><text x="87" y="4">E</text><text y="91">S</text><text x="-87" y="4">W</text></svg>
      <p>Wind from each sector<br>Outer ring ${pct(max, 1)}<br>Calm ${pct(calm.frequency, 1)}<br>Includes partial days</p></div>
      <details><summary>Wind sectors and samples</summary><table class="sectors"><thead><tr><th>From</th><th>Hours</th><th>Paired</th><th>Share</th><th>m/s</th></tr></thead><tbody>${sectors.map((w) => `<tr><td>${w.sector}</td><td>${fmt(w.samples)}</td><td>${fmt(w.observed_hours)}</td><td>${pct(w.frequency, 1)}</td><td>${w.mean_ms == null ? "—" : w.mean_ms.toFixed(2)}</td></tr>`).join("")}</tbody></table></details>`;
  }
  function overview() {
    const main = [
      "daily_precip_mm",
      "tmax_c",
      "tmin_c",
      "wet_frequency",
      "mx30_mm_h",
      "dew_c",
      "rhmax_pct",
      "rhmin_pct",
      "solar_mj_m2",
      "wind_ms",
    ];
    return `<p class="hintline">Choose any month to inspect its source data. Dots use complete observed samples, which can cover different dates. <a href="${link("quality")}">All 21 parameters →</a></p><div class="tiles">
      ${main
        .map(
          (
            k,
          ) => `<section class="card climate"><h2><a href="${link("quality", k)}">${labels[k]} <span>↗</span></a><small>${unit(series[k][0])}</small></h2>${chart(k)}
       <div class="chartnote">${k === "mx30_mm_h" ? "Estimated · " + s.mx30_method + " × " + s.mx30_factor.toFixed(3) : k === "daily_precip_mm" ? "Mean daily amount including dry days" : "Monthly climatology"}</div></section>`,
        )
        .join("")}
      <section class="card climate"><h2>Wind direction <select id="roseMonth" aria-label="Wind month">${months.map((m, i) => `<option value="${i + 1}">${m}</option>`).join("")}</select></h2><div id="rose">${rose(1)}</div></section>
      <section class="card climate"><h2>Climate statistics</h2><p>Choose a statistic to see all monthly values, sample sizes and source support.</p>
      ${fields
        .filter((k) => !main.includes(k))
        .map(
          (k) =>
            `<a class="statlink" href="${link("quality", k)}">${labels[k]}</a>`,
        )
        .join("")}</section></div>`;
  }
  function provenance() {
    const source = ids.find((i) => i.network === s.network);
    return `<article class="card provenance"><h2>Record and methods</h2><p>${sn ? "NRCS SNOTEL · AWDB" : "NOAA GHCN hourly"} · ${source.schema_id}</p>
    <p>Local interval starts from ${s.first_local} to ${s.last_local}, fixed UTC${s.offset_hours}. ${fmt(s.span_hours)} hours fall inside the 1996–2025 archive window.</p>
    ${rows([
      ["Air temperature", s.air_model],
      ["Humidity and dew point", s.moisture_model],
      ["Precipitation", s.rain_model],
      ["Peak multiplier", s.mx30_method + " × " + s.mx30_factor],
      ["Wind", s.wind_model],
      ["Solar", s.solar_model],
    ])}
    <p>${s.mx30_method === "I7" ? "I7 estimates a station factor from eligible wet months. Monthly diagnostics can be unavailable for an individual month." : "Fullhart supplies the climate-class factor."} This multiplier converts the mean fixed-hour monthly maximum to an estimated 30-minute rate.</p>
    ${s.station === "2170:NV:SNTL" ? `<h3>Porter Canyon reconciliation</h3><p>Use primary daily PRCP::1 for amounts and the direct hourly reports at their labeled interval starts for timing. The secondary daily series remains in the archive’s porter_daily table. The original 997 disagreements are reconciled. <a href="${link("quality", "daily_precip_mm", 7)}">Inspect July controls</a>.</p>` : ""}
    <h3>Archive identity</h3><p>SHA-256</p><code>${source.file_sha256}</code><p>Profile data · ${release}</p><code>${s.profile}</code>
    <p>Retrospective data. Validation results apply to the tested methods and cohorts. Local accuracy may differ.</p></article>`;
  }
  function rows(list) {
    return (
      "<dl>" +
      list
        .filter((x) => x[1] != null)
        .map(
          ([label, v]) =>
            `<div><dt>${label}</dt><dd>${typeof v === "number" ? fmt(v) : esc(v)}</dd></div>`,
        )
        .join("") +
      "</dl>"
    );
  }

  function validation(c) {
    const notices = {
      observed: "Observed support",
      linked: "Method evidence linked",
      partial: "Partial method evidence",
      unavailable: "No applicable validation",
    };
    return `<section id="validation"><h3>${notices[c.status]}</h3>
    <p>Validation describes tested methods across stations. It cannot establish the error of this monthly value. PRISM and ERA5 may reuse station observations.</p>
    ${c.limitations.map((l) => `<p>${esc(l)}</p>`).join("")}
    ${c.receipt_ids
      .map((code) => {
        const r = data.receipts.find((v) => v.id === code);
        return `<details><summary>${esc(r.method)} · ${esc(r.metric)} ${esc(r.value)} ${esc(r.unit)}</summary>
        <p>${esc(r.network)} · ${esc(r.variable)} · ${esc(r.gap)}</p><p>${esc(r.period)} · ${esc(r.sample)}</p>
        <p>${esc(r.limitation)}</p><code>${esc(r.id)} · ${esc(r.source)}</code></details>`;
      })
      .join("")}</section>`;
  }
  function inspector(c) {
    const n = c.eligible_hours;
    const gradeText = (a) =>
      a
        ? `${fmt(a[3])} verified · ${fmt(a[2])} corrected · ${fmt(a[1])} estimated`
        : null;
    const control = c.control_grades;
    const reason = {
      no_archive_baseline: "No archived baseline for this statistic",
      no_local_readings:
        "No raw readings of this variable in the station record",
      no_complete_observed_sample: "No complete observed sample",
      undefined_statistic: "Observed statistic undefined",
    };
    const counts = [
      ["Unfilled", c.unmarked_hours],
      ["Internal estimates", c.filled_hours],
      ["Outside sensor span", c.outside_hours],
    ];
    return `<div class="pick"><select id="parameter" aria-label="Parameter">${fields.map((k) => `<option value="${k}" ${sel(field, k)}>${labels[k]}</option>`).join("")}</select><select id="month" aria-label="Month">${months.map((name, i) => `<option value="${i + 1}" ${sel(month, i + 1)}>${name}</option>`).join("")}</select></div>
      <div class="reading"><strong id="estimate" aria-live="polite">${value(c)}</strong><button id="copyCell">Copy cell link</button></div>
      <p>${fmt(c.sample_n)} ${sampleType(c)} · ${c.contributing_years} contributing years</p>
      ${chart(field, month)}
      <p>${c.baseline === null ? reason[c.baseline_reason] || "No observed baseline" : `Observed baseline ${display(c, c.baseline)} ${unit(c)} · ${fmt(c.baseline_n)} ${sampleType(c)}. Samples can cover different dates.`}</p>
      ${control ? `<div class="control"><strong>${fmt(c.eligible_days - control[0])} of ${fmt(c.eligible_days)} daily ${c.bit_value === 8 ? "precipitation" : "temperature"} controls</strong><p>${gradeText(control)}. ${control[0]} missing or rejected.${c.rejected_days ? " " + c.rejected_days + " rejected pulse." : ""}</p>${c.bit_value === 8 ? "<p>Daily amounts constrain totals. Hourly timing may still be reconstructed.</p>" : ""}</div>` : ""}
      <h3>Hourly support · ${fmt(n)} hours</h3>
      <div class="share">${counts.map(([k, v]) => `<span style="width:${n ? (v / n) * 100 : 0}%"></span>`).join("")}</div>
      ${rows(counts.map(([k, v], i) => [`<b class="swatch s${i}"></b>${k}`, fmt(v) + " · " + pct(v, n)]))}
      ${c.reviewed_hours ? `<p class="warn">${fmt(c.reviewed_hours)} flagged hours · ${sn ? "warnings can overlap observations and estimates" : "replaced after screening"}.</p>` : ""}
      ${c.local_readings_in_span ? "" : "<p class='warn'>No raw readings of this variable in the station span.</p>"}
      ${rows([
        [c.family === "wind" ? "Raw speed hours" : "Raw hours", c.raw_hours],
        ["Complete raw days", c.raw_days],
        ["Longest internal run", fmt(c.longest_fill_hours) + " h"],
        ["Archive method", c.archive_method],
        ["Derived from companion", c.companion_hours],
        ["Wet days in sample", c.wet_days],
        ["Adjusted reports", c.adjusted_hours],
        ["Uniform residual days", c.uniform_residual_days],
        ["Wet peak months", c.wet_peak_months],
        ["Unfilled wet peaks", c.unmarked_wet_peaks],
        [
          "Peak adjustment",
          c.correction_method
            ? c.correction_method + " × " + c.correction_factor.toFixed(4)
            : null,
        ],
        ["I7 fit months", c.i7_months],
        [
          "I7 ensemble p05 / median / p95",
          c.i7_months
            ? [c.p05_mm_h, c.median_mm_h, c.p95_mm_h]
                .map((v) => v.toFixed(2))
                .join(" / ") + " mm/h"
            : null,
        ],
        ["Daylight hours", c.daylight_hours],
        ["Unfilled daylight hours", c.daylight_unmarked],
        ["Paired wind hours", c.vector_hours],
        ["Reported bearings", c.bearing_hours],
        ["Calm hours", c.calm_hours],
      ])}
      ${sn ? `<p>Raw ${c.family === "wind" ? "speed " : ""}reports · ${gradeText([0, c.agency_estimated_hours, c.agency_corrected_hours, c.agency_verified_hours])}</p>` : ""}
      ${c.bearing_grades ? `<p>Bearings · ${gradeText(c.bearing_grades)}</p>` : ""}
      ${
        c.solar_routes
          ? `<p>Solar hours · ${c.solar_routes
              .map((v, i) =>
                v
                  ? ["Observed", "S2", "F4", "F0", "L3", "L5"][i] + " " + fmt(v)
                  : "",
              )
              .filter(Boolean)
              .join(
                " · ",
              )}</p><p>Daylight uses ${sn ? "the station archive’s ERA5 envelope" : "an approximate flat-horizon midpoint test"}.</p>`
          : ""
      }
      ${c.family === "peak" ? "<p>Wet peaks use the first hour tied for the maximum. The 30-minute rate is an estimate.</p>" : ""}
      ${c.family === "wind" ? rose(month) : ""}
      ${validation(c)}
      <a class="backgrid" href="#matrix">Return to monthly matrix ↑</a>`;
  }
  function matrix() {
    return `<div class="matrix-layout"><section id="matrix" class="card">
      <div class="matrix-top"><h2>Monthly values</h2><select id="mode" aria-label="Values displayed"><option value="assembled">Assembled</option><option value="share">Unfilled %</option><option value="observed">Observed baseline</option></select></div>
      <div class="key"><span>Unfilled hours</span>0% <b></b> 100% <span>— unavailable</span></div>
      <p>Color shows hourly support for the assembled sample. Agency estimates can remain. Choose a value or use the arrow keys.</p>
      <div class="tablebox"><table aria-label="Monthly values and unfilled hour shares"><thead><tr><th>Measure</th>${months.map((m) => "<th scope='col'>" + m.slice(0, 3) + "</th>").join("")}</tr></thead><tbody id="bodyRows"></tbody></table></div>
      <p>RH · relative humidity &nbsp; SD · population standard deviation &nbsp; pp · percentage points</p></section><aside id="inspect" tabindex="-1" class="card"></aside></div>`;
  }
  function paint() {
    $("bodyRows").innerHTML = fields
      .map((k, i) => {
        const xs = series[k];
        return `<tr><th scope="row">${labels[k]} <small>${$("mode").value === "share" ? "%" : unit(xs[0])}</small></th>${xs
          .map((c) => {
            const w = c.eligible_hours
              ? c.unmarked_hours / c.eligible_hours
              : null;
            const text =
              $("mode").value === "share"
                ? w == null
                  ? "—"
                  : (w * 100).toFixed(1)
                : display(
                    c,
                    $("mode").value === "observed" ? c.baseline : c.estimate,
                  );
            const title = esc(
              $title(c) +
                " · Unfilled " +
                pct(c.unmarked_hours, c.eligible_hours),
            );
            return `<td><button data-key="${k}" data-m="${c.month}" title="${title}" aria-label="${title}" style="--fill:${w === null || text === "—" ? "#f3f5f5" : `hsl(170 46% ${97 - 74 * w}%)`};--fg:${w > 0.85 && text !== "—" ? "white" : "#011111"}">${text}</button></td>`;
          })
          .join("")}</tr>`;
      })
      .join("");
    selectCell(field, month);
  }
  function selectCell(k, m, focus = false) {
    field = k;
    month = m;
    const u = link("quality");
    history.replaceState(null, "", u);
    const current = series[field][month - 1];
    $("inspect").innerHTML = inspector(current);
    $("parameter").onchange = (e) => {
      selectCell(e.target.value, month);
      $("parameter").focus({ preventScroll: true });
    };
    $("month").onchange = (e) => {
      selectCell(field, +e.target.value);
      $("month").focus({ preventScroll: true });
    };
    $("copyCell").onclick = async (e) => {
      const a = new URLSearchParams({
        release,
        network: s.network,
        station: s.station,
        field,
        month,
      });
      const dest = new URL("index.html?" + a, location.href).href;
      try {
        await navigator.clipboard.writeText(dest);
        e.target.textContent = "Link copied";
      } catch {
        window.prompt("Copy cell link", dest);
      }
    };
    for (const b of $("bodyRows").querySelectorAll("button")) {
      const here = b.dataset.key === field && +b.dataset.m === month;
      b.tabIndex = here ? 0 : -1;
      b.setAttribute("aria-pressed", here);
      if (here) {
        if (focus) b.focus();
        const box = b.closest(".tablebox");
        const left =
          b.getBoundingClientRect().left - box.getBoundingClientRect().left;
        if (left < 155 || left + b.offsetWidth > box.clientWidth)
          box.scrollLeft += left - box.clientWidth * 0.63;
        const top =
          b.getBoundingClientRect().top - box.getBoundingClientRect().top;
        if (top < 24 || top + b.offsetHeight > box.clientHeight)
          box.scrollTop += top - box.clientHeight * 0.5;
      }
    }
  }
  $("profileBody").innerHTML =
    tab === "climate"
      ? overview()
      : tab === "sources"
        ? provenance()
        : matrix();
  if (tab === "climate") {
    $("roseMonth").onchange = (e) =>
      ($("rose").innerHTML = rose(+e.target.value));
    for (const a of document.querySelectorAll(".hotspots a")) {
      const note = a.closest(".climate").querySelector(".chartnote");
      const original = note.textContent;
      a.onmouseover = a.onfocus = () => (note.textContent = a.title);
      a.onmouseleave = a.onblur = () => (note.textContent = original);
    }
  }
  if (tab === "quality") {
    paint();
    const mobile = () => matchMedia("(max-width:1080px)").matches;
    function inspect() {
      if (mobile()) $("inspect").scrollIntoView({ block: "start" });
    }
    $("mode").onchange = paint;
    $("bodyRows").onclick = (e) => {
      const b = e.target.closest("button");
      if (!b) return;
      selectCell(b.dataset.key, +b.dataset.m);
      inspect();
    };
    $("bodyRows").onkeydown = (e) => {
      const dir = {
        ArrowLeft: [0, -1],
        ArrowRight: [0, 1],
        ArrowUp: [-1, 0],
        ArrowDown: [1, 0],
      }[e.key];
      if (!dir) return;
      e.preventDefault();
      selectCell(
        fields[
          (fields.indexOf(field) + dir[0] + fields.length) % fields.length
        ],
        ((month - 1 + dir[1] + 12) % 12) + 1,
        true,
      );
    };
    $("inspect").onclick = (e) => {
      const a = e.target.closest("[data-time]");
      if (a) {
        e.preventDefault();
        selectCell(field, +a.dataset.time);
      }
    };
    inspect();
  }
}
