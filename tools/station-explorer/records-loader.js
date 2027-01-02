"use strict";

// Keep local file access working without a server. The year payload contains
// seven assembled and seven source columns, then 13 bytes per hour.
window.stationRecords = (() => {
  const pending = new WeakMap();
  let active;
  async function verify(text, expected) {
    const bytes = await crypto.subtle.digest(
      "SHA-256",
      new TextEncoder().encode(text),
    );
    const hash = Array.from(new Uint8Array(bytes), (b) =>
      b.toString(16).padStart(2, "0"),
    ).join("");
    if (hash !== expected) throw Error("Record checksum mismatch.");
    return JSON.parse(text);
  }
  function read(src, expected) {
    return new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = src;
      script.onload = () => {
        script.remove();
        if (!pending.has(script)) reject(Error("Record payload missing."));
        else resolve(verify(pending.get(script), expected));
      };
      script.onerror = () => {
        script.remove();
        reject(Error("Record file unavailable."));
      };
      document.head.append(script);
    });
  }
  async function index(network, station) {
    if (active?.network === network && active.station === station)
      return active;
    const { stations, release } = JSON.parse(
      document.getElementById("data").textContent,
    );
    const site = stations.find(
      (s) => s.network === network && s.station === station,
    );
    if (!site?.records) throw Error("Record unavailable.");
    const base =
      "records/" + network + "-" + station.replaceAll(":", "-") + "/";
    const data = await read(base + "index.js", site.records);
    if (
      data.station !== station ||
      data.network !== network ||
      data.release !== release ||
      data.schema.id !== "station-record-v1"
    )
      throw Error("Unknown record version.");
    active = {
      ...data,
      base,
      manifest: base + "manifest.json",
      daily: base + "daily.parquet",
    };
    return active;
  }
  async function year(network, station, year) {
    const info = await index(network, station);
    const entry = info.years.find((y) => y.year === year);
    if (!entry) throw Error("Year outside record.");
    const {
      key,
      first,
      hours: n,
      controls,
      payload,
      year: y,
    } = await read(info.base + year + ".js", entry.data_sha256);
    const begin = Date.UTC(year, 0, 1);
    const length = (Date.UTC(year + 1, 0, 1) - begin) / 86400000;
    if (
      key !== info.key ||
      year !== y ||
      first < 0 ||
      n !== entry.hours ||
      first + n > length * 24
    )
      throw Error("Invalid local record interval.");
    const zipped = Uint8Array.from(atob(payload), (c) => c.charCodeAt(0));
    const stream = new Blob([zipped])
      .stream()
      .pipeThrough(new DecompressionStream("gzip"));
    const data = new DataView(await new Response(stream).arrayBuffer());
    if (data.byteLength !== n * 125) throw Error("Incomplete hourly payload.");
    const days = Array.from({ length }, (_, i) => ({
      date: new Date(begin + i * 86400000).toISOString().slice(0, 10),
      control: null,
      grade: 0,
      review: false,
      weakTiming: null,
      action: null,
      hours: Array(24).fill(null),
    }));
    for (const [
      d,
      control,
      grade,
      weakTiming,
      action,
      pulseRejected,
    ] of controls)
      Object.assign(days[d], {
        pulseRejected,
        control,
        grade,
        weakTiming,
        review: weakTiming !== null,
        action,
      });
    for (let i = 0; i < n; i++) {
      const values = [],
        raw = [],
        grades = [];
      const p = n * 112 + i * 13;
      for (let v = 0; v < 7; v++) {
        const value = data.getFloat64(8 * (n * v + i), true);
        const source = data.getFloat64(8 * (n * (7 + v) + i), true);
        values.push(Number.isNaN(value) ? null : value);
        raw.push(
          source === Infinity ? value : Number.isNaN(source) ? null : source,
        );
        grades.push(data.getUint8(p + 3 + v));
      }
      days[Math.floor((first + i) / 24)].hours[(first + i) % 24] = {
        values,
        raw,
        grades,
        fill: data.getUint8(p),
        outside: data.getUint8(p + 1),
        review: data.getUint8(p + 2),
        ingest: data.getUint8(p + 10),
        control: data.getUint8(p + 11),
        method: network === "SNOTEL" ? data.getUint8(p + 12) : null,
      };
    }
    return { days, parquet: info.base + year + ".parquet" };
  }
  return {
    index,
    year,
    receive(text) {
      pending.set(document.currentScript, text);
    },
  };
})();
