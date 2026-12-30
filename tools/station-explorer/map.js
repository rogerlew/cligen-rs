"use strict";
// TopoJSON decoder and island inset approach adapted from tools/pages/static/map.js.
function drawMap(topology, stations, onPick, onChange) {
  const svg = document.getElementById("map"),
    tip = document.getElementById("tip");
  const arcs = topology.arcs.map((list) => {
    const { scale, translate } = topology.transform;
    let x = 0,
      y = 0;
    return list.map(([a, b]) => [
      (x += a) * scale[0] + translate[0],
      (y += b) * scale[1] + translate[1],
    ]);
  });
  const rad = Math.PI / 180,
    a = Math.sin(29.5 * rad),
    b = Math.sin(45.5 * rad),
    n = (a + b) / 2;
  const rho = (lat) =>
    (6370997 * Math.sqrt(1 + a * b - 2 * n * Math.sin(lat * rad))) / n;
  function project(state, lon, lat) {
    if (state === "AK")
      return [
        10 + ((lon > 0 ? lon - 360 : lon) + 190) * 3.5,
        457 + (72 - lat) * 6.9,
      ];
    if (state === "HI") return [245 + (lon + 161) * 16, 528 + (23 - lat) * 17];
    const angle = rad * n * (lon + 96);
    return [
      500 + (rho(lat) * Math.sin(angle)) / 5160,
      314 - (rho(38) - rho(lat) * Math.cos(angle)) / 5160,
    ];
  }
  const lower = [],
    insets = [];
  for (const place of topology.objects.states.geometries) {
    if (Number(place.id) > 56) continue;
    const state = { 2: "AK", 15: "HI" }[Number(place.id)];
    for (const polygon of place.type === "Polygon"
      ? [place.arcs]
      : place.arcs) {
      const rings = polygon.map((r) =>
        r.flatMap((i) => (i < 0 ? [...arcs[~i]].reverse() : arcs[i])),
      );
      if (state === "HI" && rings[0][0][0] < -161) continue;
      const d = rings
        .map(
          (r) =>
            "M" +
            r
              .map((p) =>
                project(state, ...p)
                  .map((v) => v.toFixed(2))
                  .join(","),
              )
              .join("L") +
            "Z",
        )
        .join("");
      (state ? insets : lower).push(
        '<path d="' + d + '" fill-rule="evenodd"/>',
      );
    }
  }
  const grid = [];
  for (let lat = 25; lat <= 50; lat += 5)
    grid.push(
      "M" +
        Array.from({ length: 75 }, (_, i) =>
          project(null, -135 + i, lat).join(","),
        ).join("L"),
    );
  for (let lon = -130; lon <= -65; lon += 5)
    grid.push(
      "M" +
        project(null, lon, 17).join(",") +
        "L" +
        project(null, lon, 55).join(","),
    );
  const terrain = document.body.dataset.relief === "true";
  svg.innerHTML = `<defs><g id="states">${lower.join("")}</g><clipPath id="coast">${lower.join("")}</clipPath></defs>
 <path d="${grid.join("")}" stroke="#d2e3e6" fill="none"/>
 <use href="#states" fill="#f9faf1"/>
 ${terrain ? '<image clip-path="url(#coast)" href="relief.png" width="1000" height="628" opacity=".32" preserveAspectRatio="none" style="mix-blend-mode:multiply"/>' : ""}
 <use href="#states" fill="none" stroke="#99acab" stroke-width=".85"/>
 <rect x="9" y="445" width="221" height="172" rx="8" fill="#e1ecee" stroke="#bed2d5"/>
 <rect x="237" y="523" width="118" height="94" rx="8" fill="#e1ecee" stroke="#bed2d5"/>
 <g stroke="#99acab" stroke-width=".7" fill="#eff3e8">${insets.join("")}</g>
 <g fill="#4c686d" font-weight="650" font-size="15"><text x="21" y="468">AK</text><text x="243" y="607">HI</text></g>
 <g id="points"></g>`;
  for (const s of stations)
    [s.x, s.y] = project(s.state, s.longitude, s.latitude);
  let view = [500, 314, 1],
    shown = [],
    selected,
    tap,
    drag;
  const pixels = () => (svg.getBoundingClientRect().width / 1000) * view[2];
  const points = svg.querySelector("#points");
  function render(panOnly) {
    let [x, y, z] = view;
    z = Math.max(1, Math.min(128, z));
    const w = 500 / z,
      h = 314 / z;
    x = Math.max(w, Math.min(1000 - w, x));
    y = Math.max(h, Math.min(628 - h, y));
    view = [x, y, z];
    svg.setAttribute("viewBox", [x - w, y - h, 2 * w, 2 * h].join(" "));
    if (panOnly === true) return;
    const r =
      (Math.min(1, svg.clientWidth / 700) ** 0.6 *
        (4.6 + Math.log2(z) * 0.36)) /
      pixels();
    const mark = (
      s,
    ) => `<g data-key="${s.id}" transform="translate(${s.x} ${s.y}) scale(${r})" stroke="white" stroke-width=".2">
      ${s === selected ? '<circle r="2.15" fill="#fff" stroke="#103839" stroke-width=".48"/>' : ""}
      ${s.network === "GHCN" ? '<circle r="1" fill="#21865B"/>' : '<path d="M0 -1.35 L1.23 1.08 H-1.23Z" fill="#8054C7"/>'}</g>`;
    points.innerHTML =
      shown
        .filter((s) => s !== selected)
        .map(mark)
        .join("") + (selected ? mark(selected) : "");
    document.getElementById("plus").disabled = z >= 128;
    document.getElementById("minus").disabled = z <= 1;
    tip.hidden = true;
  }
  function move(v) {
    view = v;
    render();
    onChange(view);
  }
  function fit(rows) {
    if (!rows.length || rows.length === stations.length) {
      move([500, 314, 1]);
      return;
    }
    const xs = rows.map((s) => s.x),
      ys = rows.map((s) => s.y);
    const l = Math.min(...xs),
      r = Math.max(...xs),
      t = Math.min(...ys),
      b = Math.max(...ys);
    move([
      (l + r) / 2,
      (t + b) / 2,
      Math.min(24, 800 / (r - l), 480 / (b - t)),
    ]);
  }
  const zoom = (k) => move([view[0], view[1], view[2] * k]);
  document.getElementById("plus").onclick = () => zoom(1.8);
  document.getElementById("minus").onclick = () => zoom(1 / 1.8);
  document.getElementById("home").onclick = () => zoom(0);
  document.getElementById("fit").onclick = () => fit(shown);
  svg.onkeydown = (e) => {
    const [x, y] = view;
    const delta = 70 / pixels();
    const action = {
      ArrowUp: () => move([x, y - delta, view[2]]),
      ArrowDown: () => move([x, y + delta, view[2]]),
      ArrowLeft: () => move([x - delta, y, view[2]]),
      ArrowRight: () => move([x + delta, y, view[2]]),
      "+": () => zoom(1.8),
      "=": () => zoom(1.8),
      "-": () => zoom(1 / 1.8),
      Home: () => zoom(0),
    }[e.key];
    if (action) {
      e.preventDefault();
      action();
    }
  };
  function nearest(e) {
    const pt = new DOMPoint(e.clientX, e.clientY).matrixTransform(
      svg.getScreenCTM().inverse(),
    );
    const distance = (s) => Math.hypot(s.x - pt.x, s.y - pt.y);
    const radius = (e.pointerType === "touch" ? 17 : 10) / pixels();
    return shown
      .filter((s) => distance(s) <= radius)
      .sort((a, b) => distance(a) - distance(b));
  }
  svg.onpointerdown = (e) => {
    if (!e.isPrimary || e.button !== 0) return;
    tap = null;
    svg.setPointerCapture(e.pointerId);
    drag = { id: e.pointerId, start: view, x: e.clientX, y: e.clientY };
  };
  svg.onpointermove = (e) => {
    if (drag && drag.id === e.pointerId) {
      const dx = e.clientX - drag.x,
        dy = e.clientY - drag.y;
      if (Math.hypot(dx, dy) > 4) drag.moved = true;
      if (drag.moved) {
        const [x, y, z] = drag.start;
        view = [x - dx / pixels(), y - dy / pixels(), z];
        render(true);
      }
    } else if (!drag && e.pointerType === "mouse") {
      const rows = nearest(e);
      svg.style.cursor = rows.length ? "pointer" : "grab";
      tip.hidden = !rows.length;
      if (rows.length) {
        const box = svg.getBoundingClientRect();
        tip.textContent =
          rows[0].name +
          ", " +
          rows[0].state +
          (rows.length > 1 ? " + " + (rows.length - 1) + " nearby" : "");
        tip.style.left =
          Math.min(box.width - tip.offsetWidth - 6, e.clientX - box.left + 10) +
          "px";
        tip.style.top =
          Math.max(2, e.clientY - box.top - tip.offsetHeight - 9) + "px";
      }
    }
  };
  svg.onpointerup = (e) => {
    if (drag?.id !== e.pointerId) return;
    if (!drag.moved) tap = nearest(e);
    else onChange(view);
    drag = null;
    tip.hidden = true;
  };
  // A touch produces a click after pointerup. Open the chooser on that
  // click so the same tap can never activate a newly inserted link.
  svg.onclick = () => {
    if (tap) onPick(tap);
    tap = null;
  };
  svg.onpointercancel = () => {
    tap = null;
    drag = null;
    tip.hidden = true;
  };
  svg.onpointerleave = () => (tip.hidden = true);
  new ResizeObserver(render).observe(svg);
  return {
    set(rows, chosen, position) {
      shown = rows;
      selected = chosen;
      if (position) view = position;
      render();
    },
    fit,
    focus(s) {
      move([s.x, s.y, Math.max(5, view[2])]);
    },
    get view() {
      return view;
    },
  };
}
