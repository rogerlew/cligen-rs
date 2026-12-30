"use strict";
const $ = (id) => document.getElementById(id);
$("guide").onclick = () => $("details").showModal();
$("reliefCredit").textContent =
  document.body.dataset.relief === "true"
    ? "Contiguous US relief from the 2024 USGS National Elevation Dataset. "
    : "";
const filters = ["query", "state", "elev", "years", "coverage"];
const nets = ["SNOTEL", "GHCN"];
const fmt = (x) => Math.round(x).toLocaleString("en-US");
function fail(error) {
  $("explorer").hidden = true;
  $("pending").hidden = false;
  $("pending").textContent =
    "Could not open this station view. " + error.message + " ";
  const link = document.createElement("a");
  link.href = "index.html";
  link.textContent = "Open the station index";
  $("pending").append(link);
}
function distance(lat, lon, s) {
  const d = Math.PI / 180;
  const a =
    Math.sin(((s.latitude - lat) * d) / 2) ** 2 +
    Math.cos(s.latitude * d) *
      Math.cos(lat * d) *
      Math.sin(((s.longitude - lon) * d) / 2) ** 2;
  return 12742 * Math.asin(Math.sqrt(Math.min(1, a)));
}
async function initialize() {
  const payload = $("data").textContent.trim();
  const digest = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(payload),
  );
  if (
    Array.from(new Uint8Array(digest), (b) =>
      b.toString(16).padStart(2, "0"),
    ).join("") !== document.body.dataset.sha
  )
    throw Error("Catalog checksum mismatch.");
  const { release, atlas, stations, profiles } = JSON.parse(payload);
  const route = new URLSearchParams(location.search);
  if (["field", "month", "tab"].some((k) => route.has(k))) {
    return showProfile({ release, stations, profiles }, route);
  }
  const sorted = stations.sort(
    (a, b) =>
      a.name.localeCompare(b.name) || a.station.localeCompare(b.station),
  );
  const names =
    "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY".split(
      " ",
    );
  const states = Object.fromEntries(
    atlas.objects.states.geometries
      .filter((x) => +x.id <= 56)
      .sort((a, b) => +a.id - +b.id)
      .map((x, i) => [names[i], x.properties.name]),
  );
  const present = new Set();
  for (const s of sorted) {
    s.id = s.network + "/" + s.station;
    s.search = [s.name, s.station, s.state, states[s.state]]
      .join(" ")
      .toLowerCase();
    present.add(s.state);
  }
  for (const [code, name] of Object.entries(states))
    if (present.has(code)) $("state").add(new Option(name, code));
  $("pending").hidden = true;
  $("explorer").hidden = false;
  let selected = null,
    rows = [],
    coords = false,
    restoring = false;
  const list = $("list"),
    picker = $("picker");
  const map = drawMap(atlas, stations, pick, () => {
    picker.hidden = true;
    save();
  });
  function save(push = false) {
    if (restoring) return;
    const p = new URLSearchParams({ release });
    for (const key of filters) if ($(key).value) p.set(key, $(key).value);
    for (const key of nets) if (!$(key).checked) p.set(key, "off");
    if (selected) {
      p.set("network", selected.network);
      p.set("station", selected.station);
    }
    const view = map.view.join(",");
    if (view !== "500,314,1") p.set("view", view);
    if (list.scrollTop) p.set("scroll", Math.round(list.scrollTop));
    history[push ? "pushState" : "replaceState"](null, "", "?" + p);
  }
  function row(s) {
    const button = document.createElement("button");
    button.className = "row";
    button.dataset.id = s.id;
    button.setAttribute("aria-pressed", String(s === selected));
    button.setAttribute(
      "aria-label",
      s.name + ", " + s.state + ", " + s.network + ", " + s.station,
    );
    const marker = document.createElement("i");
    marker.className = s.network;
    const info = document.createElement("span");
    info.textContent = s.name + ", " + s.state;
    const sub = document.createElement("small");
    sub.textContent =
      (coords ? s.distance.toFixed(1) + " km · " : "") +
      fmt(s.elevation_m) +
      " m · " +
      s.whole_years_in_span +
      " yr · " +
      s.station;
    info.append(sub);
    const arrow = document.createElement("span");
    arrow.className = "arrow";
    arrow.textContent = "›";
    button.append(marker, info, arrow);
    button.onclick = () => choose(s);
    return button;
  }
  function focusHead(title) {
    const head = document.createElement("div");
    head.className = "focusHead";
    const text = document.createElement("strong");
    text.textContent = title;
    const close = document.createElement("button");
    close.textContent = "×";
    close.setAttribute("aria-label", "Close");
    head.append(text, close);
    return [head, close];
  }
  function pick(sites) {
    picker.hidden = true;
    if (sites.length === 1) return choose(sites[0]);
    if (!sites.length) return;
    const [head, close] = focusHead(sites.length + " nearby stations");
    close.onclick = closePicker;
    picker.replaceChildren(head, ...sites.map(row));
    picker.hidden = false;
    picker.scrollTop = 0;
    picker.querySelector(".row").focus({ preventScroll: true });
  }
  function closePicker() {
    picker.hidden = true;
    $("map").focus({ preventScroll: true });
  }
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !picker.hidden) closePicker();
  });
  function details() {
    const box = $("selection");
    box.hidden = !selected;
    box.replaceChildren();
    if (!selected) return;
    const s = selected;
    const [head, close] = focusHead(s.name + ", " + s.state);
    const marker = document.createElement("i");
    marker.className = s.network;
    head.prepend(marker);
    close.onclick = () => {
      choose(null);
      list.focus({ preventScroll: true });
    };
    const metadata = document.createElement("small");
    metadata.textContent =
      s.network + " · " + s.station + " · " + s.climate_class;
    const facts = document.createElement("div");
    facts.className = "facts";
    for (const field of [
      s.latitude + "°, " + s.longitude + "°",
      fmt(s.elevation_m) + " m",
      s.first_local.slice(0, 10) + " – " + s.last_local.slice(0, 10),
      s.whole_years_in_span + " whole years",
      "UTC" + s.offset_hours,
    ]) {
      const v = document.createElement("span");
      v.textContent = field;
      facts.append(v);
    }
    const link = document.createElement("button");
    link.id = "copy";
    link.textContent = "Copy station link";
    link.onclick = async () => {
      try {
        await navigator.clipboard.writeText(location.href);
        link.textContent = "Link copied";
      } catch {
        window.prompt("Copy station link", location.href);
      }
    };
    const profile = document.createElement("button");
    profile.id = "openProfile";
    profile.textContent = "View climate →";
    profile.onclick = () => {
      save();
      const u = new URL(location.href);
      u.searchParams.set("tab", "climate");
      location.assign(u);
    };
    const actions = document.createElement("div");
    actions.className = "selection-actions";
    actions.append(profile, link);
    box.append(head, metadata, facts, actions);
  }
  function choose(s) {
    save();
    restoring = true;
    selected = s;
    picker.hidden = true;
    map.set(rows, selected);
    if (s) map.focus(s);
    details();
    for (const b of list.children)
      b.setAttribute("aria-pressed", String(b.dataset.id === s?.id));
    const current = list.querySelector('[aria-pressed="true"]');
    if (current) {
      list.scrollTop +=
        current.getBoundingClientRect().top - list.getBoundingClientRect().top;
      current.focus({ preventScroll: true });
      if (matchMedia("(max-width:840px)").matches)
        $("selection").scrollIntoView({ block: "nearest" });
    }
    restoring = false;
    save(true);
  }
  function update(position) {
    picker.hidden = true;
    const text = $("query").value.trim().toLowerCase();
    const pair = text.match(
      /^([+-]?\d+(?:\.\d+)?)\s*[, ]\s*([+-]?\d+(?:\.\d+)?)$/,
    );
    coords = pair && Math.abs(+pair[1]) <= 90 && Math.abs(+pair[2]) <= 180;
    const level = $("elev").value,
      code = $("state").value,
      channel = $("coverage").value;
    rows = sorted.filter((s) => {
      const band =
        s.elevation_m < 500
          ? "low"
          : s.elevation_m < 1500
            ? "mid"
            : s.elevation_m < 2500
              ? "high"
              : "alpine";
      return (
        $(s.network).checked &&
        (!level || level === band) &&
        (!code || s.state === code) &&
        (!channel || s.coverage.includes(channel)) &&
        s.whole_years_in_span >= Number($("years").value) &&
        (coords ||
          text.split(/[,\s]+/).every((word) => s.search.includes(word)))
      );
    });
    if (coords) {
      for (const s of rows) s.distance = distance(+pair[1], +pair[2], s);
      rows.sort((a, b) => a.distance - b.distance);
    }
    const hint = coords
      ? "Nearest first · straight-line distances in km"
      : pair
        ? "Enter decimal latitude from −90 to 90 and longitude from −180 to 180."
        : channel
          ? "At least one unfilled hour for this variable. See Guide for the definition."
          : "";
    $("help").textContent = hint;
    $("help").hidden = !hint;
    $("snCount").textContent = rows.filter(
      (s) => s.network === "SNOTEL",
    ).length;
    $("ghCount").textContent = rows.filter((s) => s.network === "GHCN").length;
    $("count").textContent = rows.length + " of 854";
    list.replaceChildren(...rows.map(row));
    list.scrollTop = 0;
    if (!rows.length) {
      const empty = document.createElement("p");
      empty.className = "empty";
      empty.textContent =
        "No matching stations. Adjust the filters or reset the search.";
      list.append(empty);
    }
    details();
    map.set(rows, selected, position);
    if (!position) {
      if (selected) map.focus(selected);
      else map.fit(coords ? rows.slice(0, 5) : rows);
    }
  }
  function resetSelection() {
    selected = null;
    update();
  }
  for (const key of [...filters, ...nets])
    $(key).addEventListener("input", resetSelection);
  $("filters").onsubmit = (e) => {
    e.preventDefault();
    if (rows.length) choose(rows[0]);
  };
  $("filters").onreset = (e) => {
    e.preventDefault();
    for (const id of filters) $(id).value = "";
    for (const id of nets) $(id).checked = true;
    resetSelection();
  };
  let timer;
  list.onscroll = () => {
    clearTimeout(timer);
    timer = setTimeout(() => save(), 120);
  };
  list.onkeydown = (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const step = e.key === "ArrowDown" ? 1 : -1;
      const i = Array.from(list.children).indexOf(e.target);
      const dest = i < 0 ? 0 : i + step;
      list.children[dest]?.focus();
    }
  };
  function restore() {
    restoring = true;
    const params = new URLSearchParams(location.search);
    if (
      (params.has("station") || params.has("network")) &&
      !params.has("release")
    )
      throw Error("Missing release for station link.");
    if (params.has("release") && params.get("release") !== release)
      throw Error("Unknown release.");
    for (const key of filters) {
      $(key).value = params.get(key) || "";
      if (params.has(key) && $(key).value !== params.get(key))
        throw Error("Invalid filter.");
    }
    for (const key of nets) $(key).checked = params.get(key) !== "off";
    const view = params.get("view")?.split(",").map(Number);
    if (view && (view.length !== 3 || !view.every(Number.isFinite)))
      throw Error("Invalid extent.");
    selected = null;
    if (params.has("station") || params.has("network")) {
      selected = stations.find(
        (s) =>
          s.network === params.get("network") &&
          s.station === params.get("station"),
      );
      if (!selected) throw Error("Unknown network or station ID.");
    }
    update(view);
    if (selected && !rows.includes(selected))
      throw Error("Station excluded by the selected filters.");
    const current = list.querySelector('[aria-pressed="true"]');
    if (params.has("scroll")) list.scrollTop = Number(params.get("scroll"));
    else if (current)
      list.scrollTop +=
        current.getBoundingClientRect().top - list.getBoundingClientRect().top;
    restoring = false;
  }
  restore();
  window.onpopstate = () => {
    try {
      restore();
    } catch (error) {
      fail(error);
    }
  };
}
initialize().catch(fail);
