"use strict";
// Decode the local TopoJSON once. Albers conic projection with separate island insets.
function drawAtlas(topology, select, { showNames = false, centerKey } = {}) {
  const svg = document.querySelector("#atlas"),
    tip = document.querySelector("#tip");
  const { scale, translate } = topology.transform;
  const arcs = topology.arcs.map((arc) => {
    let x = 0,
      y = 0;
    return arc.map(([u, v]) => [
      (x += u) * scale[0] + translate[0],
      (y += v) * scale[1] + translate[1],
    ]);
  });
  function albers(lon, lat) {
    const r = Math.PI / 180,
      n = 0.602837,
      a = n * (lon + 96) * r;
    const rho = Math.sqrt(1.34918 - 2 * n * Math.sin(lat * r)) / n;
    return [rho * Math.sin(a), rho * Math.cos(a)];
  }
  const places = topology.objects.states.geometries;
  function region(code) {
    return (
      { 2: "AK", 15: "HI", 72: "PR", 78: "PR" }[Number(code)] ||
      (Number(code) < 57 ? "US" : null)
    );
  }
  const polygons = [];
  for (const g of places) {
    const part = region(g.id);
    if (!part) continue;
    const parts = g.type === "Polygon" ? [g.arcs] : g.arcs;
    for (const polygon of parts) {
      const rings = polygon.map((seq) =>
        seq.flatMap((i) => (i < 0 ? [...arcs[~i]].reverse() : arcs[i])),
      );
      if (part === "HI" && rings[0][0][0] < -161) continue;
      polygons.push({ part, rings });
    }
  }
  const rectangles = {
    US: [22, 12, 956, 556],
    AK: [18, 438, 191, 149],
    HI: [225, 512, 115, 75],
    PR: [603, 530, 143, 57],
  };
  const projections = {};
  for (const [part, [x, y, w, h]] of Object.entries(rectangles)) {
    const transform = (lon, lat) =>
      part === "US"
        ? albers(lon, lat)
        : [(lon > 0 ? lon - 360 : lon) * (part === "AK" ? 0.52 : 1), -lat];
    const coords = polygons
      .filter((p) => p.part === part)
      .flatMap((p) => p.rings.flat())
      .map((p) => transform(...p));
    const xs = coords.map((p) => p[0]),
      ys = coords.map((p) => p[1]);
    const x0 = Math.min(...xs),
      y0 = Math.min(...ys),
      width = Math.max(...xs) - x0,
      height = Math.max(...ys) - y0;
    const s = Math.min(w / width, h / height);
    projections[part] = (lon, lat) => {
      const [a, b] = transform(lon, lat);
      return [
        x + (w - width * s) / 2 + (a - x0) * s,
        y + (h - height * s) / 2 + (b - y0) * s,
      ];
    };
  }
  const line = (points) =>
    points.map((p) => p.map((v) => v.toFixed(2)).join(",")).join("L");
  function shape(part) {
    return polygons
      .filter((p) => p.part === part)
      .map((p) => {
        const d = p.rings
          .map((r) => "M" + line(r.map((c) => projections[part](...c))) + "Z")
          .join("");
        return '<path d="' + d + '" fill-rule="evenodd"/>';
      })
      .join("");
  }
  const latitudes = [25, 30, 35, 40, 45, 50].map((lat) =>
    Array.from({ length: 77 }, (_, i) => albers(-134 + i, lat)),
  );
  const grid = [
    ...latitudes,
    ...Array.from({ length: 14 }, (_, i) => [
      albers(-130 + i * 5, 17),
      albers(-130 + i * 5, 55),
    ]),
  ];
  const projectGrid = ([x, y]) => {
    const a = albers(-96, 40),
      b = albers(-95, 40),
      c = projections.US(-96, 40),
      d = projections.US(-95, 40);
    const s = (d[0] - c[0]) / (b[0] - a[0]);
    return [c[0] + (x - a[0]) * s, c[1] + (y - a[1]) * s];
  };
  const insets = ["AK", "HI", "PR"]
    .map((part) => {
      const [x, y, w, h] = rectangles[part];
      return `<rect x="${x - 6}" y="${y - 6}" width="${w + 12}" height="${h + 12}" rx="8" fill="#e8f1f3" stroke="#bdcfd4"/>${shape(part)}<text x="${x + 3}" y="${y + h - 2}">${part === "PR" ? "PR / VI" : part}</text>`;
    })
    .join("");
  svg.innerHTML = `<g stroke="#d8e6e9" fill="none">${grid.map((g) => '<path d="M' + line(g.map(projectGrid)) + '"/>').join("")}</g><g class="land">${shape("US")}${insets}</g><g id="dots"></g>`;
  const group = svg.querySelector("#dots");
  let zoom = 1,
    x = 0,
    y = 0,
    initial = true,
    points = [],
    drag = null;
  const maxZoom = 8;
  const radius = () => 4.6 / Math.pow(zoom, 0.7);
  const labels = document.createElementNS(svg.namespaceURI, "g");
  labels.id = "station-labels";
  labels.setAttribute("aria-hidden", "true");
  if (showNames) svg.append(labels);

  // Lay out just the on-screen names in CSS pixels, independent of map size.
  function labelStations() {
    labels.replaceChildren();
    if (zoom !== maxZoom) return;
    const box = svg.getBoundingClientRect();
    const scale = (box.width * zoom) / 1000;
    const gap = radius() * scale + 3;
    labels.setAttribute(
      "transform",
      `translate(${x} ${y}) scale(${1 / scale})`,
    );
    const visible = [];
    const controls = svg.parentNode
      .querySelector(".mapcontrols")
      .getBoundingClientRect();
    const occupied = [
      [
        controls.left - box.left,
        controls.top - box.top,
        controls.right - box.left,
        controls.bottom - box.top,
      ],
    ];
    for (const point of points) {
      const cx = (point.x - x) * scale,
        cy = (point.y - y) * scale;
      if (cx < 0 || cx > box.width || cy < 0 || cy > box.height) continue;
      const text = document.createElementNS(svg.namespaceURI, "text");
      text.textContent = point.station.name;
      labels.append(text);
      const item = { text, cx, cy, priority: point.station.key === centerKey };
      if (item.priority) visible.unshift(item);
      else visible.push(item);
      occupied.push([cx - gap + 1, cy - gap + 1, cx + gap - 1, cy + gap - 1]);
    }
    // Measure together before positioning to avoid repeated layout on drag.
    const widths = visible.map(({ text }) => text.getComputedTextLength());
    visible.forEach(({ text, cx, cy, priority }, i) => {
      const w = widths[i];
      const positions = [
        [cx + gap, cy],
        [cx - gap - w, cy],
        [cx - w / 2, cy - gap - 7],
        [cx - w / 2, cy + gap + 7],
      ];
      // Keep the returning name near its marker even in a dense cluster.
      // All other names need a clear space.
      if (priority) {
        for (const left of [cx - 4, cx + 4 - w]) {
          positions.push([left, cy - gap - 7], [left, cy + gap + 7]);
        }
      }
      let place,
        best = priority ? Infinity : 1;
      for (const [left, mid] of positions) {
        if (
          left < 1 ||
          left + w > box.width - 1 ||
          mid < 7 ||
          mid > box.height - 7
        )
          continue;
        let hits = 0;
        for (const [a, b, c, d] of occupied) {
          if (left < c && left + w > a && mid - 6 < d && mid + 6 > b) hits++;
          if (hits >= best) break;
        }
        if (hits < best) {
          best = hits;
          place = [left, mid];
          if (!hits) break;
        }
      }
      if (!place) {
        text.remove();
        return;
      }
      const [left, mid] = place;
      text.setAttribute("x", left);
      text.setAttribute("y", mid);
      occupied.push([left - 3, mid - 8, left + w + 3, mid + 8]);
    });
  }
  if (showNames) {
    const resize = new ResizeObserver(() => {
      if (!svg.isConnected) resize.disconnect();
      else if (zoom === maxZoom) labelStations();
    });
    resize.observe(svg);
  }
  function pan() {
    // Allow a station on the edge of the atlas to sit in the center.
    const margin =
      zoom === 1 || (showNames && zoom === maxZoom) ? 0.5 / zoom : 0;
    x = Math.max(-1000 * margin, Math.min(1000 * (1 - 1 / zoom + margin), x));
    y = Math.max(-610 * margin, Math.min(610 * (1 - 1 / zoom + margin), y));
    svg.setAttribute("viewBox", `${x} ${y} ${1000 / zoom} ${610 / zoom}`);
    tip.hidden = true;
    if (showNames) labelStations();
  }
  function view() {
    pan();
    svg.style.touchAction = zoom > 1 ? "none" : "pinch-zoom";
    group
      .querySelectorAll("circle")
      .forEach((c) => c.setAttribute("r", radius()));
    document.querySelector("#plus").disabled = zoom >= maxZoom;
    document.querySelector("#minus").disabled = zoom <= 1;
  }
  function magnify(z) {
    const factor = Math.max(1, Math.min(z, maxZoom));
    x += 500 / zoom - 500 / factor;
    y += 305 / zoom - 305 / factor;
    if (factor === 1) x = y = 0;
    zoom = factor;
    view();
  }
  document.querySelector("#plus").onclick = () => magnify(zoom * 2);
  document.querySelector("#minus").onclick = () => magnify(zoom / 2);
  document.querySelector("#resetMap").onclick = () => magnify(1);
  svg.onkeydown = (e) => {
    const move = {
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
    }[e.key];
    if (move) {
      e.preventDefault();
      x += (move[0] * 150) / zoom;
      y += (move[1] * 150) / zoom;
      pan();
    }
    if (e.key === "Escape") tip.hidden = true;
  };
  function closest(e) {
    const pos = new DOMPoint(e.clientX, e.clientY).matrixTransform(
      svg.getScreenCTM().inverse(),
    );
    let best = 15 / zoom,
      near;
    for (const point of points) {
      const dist = Math.hypot(pos.x - point.x, pos.y - point.y);
      if (dist < best) {
        best = dist;
        near = point;
      }
    }
    return near;
  }
  svg.onpointerdown = (e) => {
    if (e.button !== 0 || !e.isPrimary) return;
    svg.setPointerCapture(e.pointerId);
    drag = { id: e.pointerId, a: e.clientX, b: e.clientY, x, y, moved: false };
  };
  svg.onpointermove = (e) => {
    if (drag) {
      if (e.pointerId !== drag.id) return;
      const dx = e.clientX - drag.a,
        dy = e.clientY - drag.b;
      if (!drag.moved && Math.hypot(dx, dy) < 6) return;
      drag.moved = true;
      const scale = 1000 / svg.clientWidth / zoom;
      x = drag.x - dx * scale;
      y = drag.y - dy * scale;
      pan();
      return;
    }
    const p = closest(e);
    tip.hidden = !p;
    if (p) {
      const box = svg.getBoundingClientRect();
      tip.textContent = p.label;
      tip.style.left =
        Math.max(
          4,
          Math.min(box.width - tip.offsetWidth - 4, e.clientX - box.left + 10),
        ) + "px";
      tip.style.top =
        Math.max(5, e.clientY - box.top - tip.offsetHeight - 10) + "px";
    }
  };
  svg.onpointerup = (e) => {
    if (drag?.id !== e.pointerId) return;
    if (!drag.moved && Math.hypot(e.clientX - drag.a, e.clientY - drag.b) < 6) {
      const p = closest(e);
      if (p) select(p.station);
    }
    drag = null;
  };
  svg.onpointerleave = () => {
    tip.hidden = true;
  };
  svg.onlostpointercapture = svg.onpointercancel = (e) => {
    if (drag?.id === e.pointerId) drag = null;
  };
  return function update(list, pass, preserveView = false) {
    tip.hidden = true;
    points = list
      .filter((s) => s.state !== "PI")
      .map((station) => {
        const key = station.state,
          part = key === "VI" ? "PR" : key in projections ? key : "US";
        const [x, y] = projections[part](station.lon, station.lat);
        const info = station[pass];
        return {
          station,
          x,
          y,
          grade: info.grade,
          color: info.color,
          label:
            info.label ||
            station.name +
              " · " +
              key +
              " · " +
              info.grade +
              " · " +
              denominator(info),
        };
      });
    group.innerHTML = points
      .map(
        (p) =>
          `<circle cx="${p.x}" cy="${p.y}" ${p.color ? `class="precip" style="--color:${p.color}"` : `class="g${p.grade}"`}/>`,
      )
      .join("");
    const center =
      initial && centerKey && points.find((p) => p.station.key === centerKey);
    initial = false;
    if (center) {
      zoom = maxZoom;
      x = center.x - 500 / zoom;
      y = center.y - 305 / zoom;
      view();
    } else if (preserveView) view();
    else magnify(1);
    return points.length;
  };
}
