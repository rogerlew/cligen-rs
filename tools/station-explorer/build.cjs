// Offline station builder. The published directory also opens directly from disk.
const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");
const { execFileSync } = require("node:child_process");
const assert = require("node:assert/strict");
const root = path.resolve(__dirname, "../..");
const pk = path.join(root, "docs/work-packages");
const raw = path.join(pk, "20261231-station-explorer-refresh/raw");
const bundle = path.join(pk, "20261231-station-explorer-refresh/raw/q0");
const pages = path.join(root, "tools/pages/static");
const read = (p) => fs.readFileSync(p, "utf8");
const hash = (data) => createHash("sha256").update(data).digest("hex");
const manifest = JSON.parse(read(path.join(bundle, "manifest.json")));
const pinned = JSON.parse(
  read(path.join(pk, "20261231-station-explorer-refresh/artifacts/q0.json")),
);
assert.equal(manifest.format, "station-explorer-q0-v1");
assert.equal(manifest.release, pinned.release);
assert.deepEqual(manifest.sources, pinned.sources);
assert.equal(manifest.calendar, "fixed-offset-start-v1");
for (const key of [
  "catalog.json",
  "support.parquet",
  "fields.json",
  "annual.parquet",
]) {
  const data = fs.readFileSync(path.join(bundle, key));
  assert.deepEqual(manifest.assets[key], pinned.assets[key]);
  assert.equal(hash(data), manifest.assets[key].sha256, key + " has changed");
}
const stations = JSON.parse(read(path.join(bundle, "catalog.json")));
const channels = JSON.parse(read(path.join(bundle, "fields.json"))).channels;
const counts = channels
  .map(
    ({ support: n }) =>
      "sum(" +
      n +
      "_fills" +
      (["rain", "t"].includes(n) ? "" : "+" + n + "_outside") +
      ")::BIGINT AS " +
      n,
  )
  .join(",");
const duckdb =
  process.env.DUCKDB ||
  path.join(pk, "20261226-ghcn/raw/hourly/national/bin/duckdb");
const support = JSON.parse(
  execFileSync(
    duckdb,
    [
      "-bail",
      "-init",
      "/dev/null",
      "-json",
      ":memory:",
      "SELECT network,station,count(*) as months,sum(span_hours)::BIGINT as hours," +
        counts +
        " FROM 'support.parquet' GROUP BY network,station",
    ],
    { cwd: bundle, encoding: "utf8" },
  ),
);
const rows = new Map(
  support.map((row) => [row.network + "/" + row.station, row]),
);
assert.equal(rows.size, 1729);
assert.equal(
  support.reduce((v, x) => v + x.months, 0),
  446127,
);
assert.equal(
  support.reduce((v, x) => v + x.hours, 0),
  325427975,
);
for (const s of stations) {
  const id = s.network + "/" + s.station;
  const t = rows.get(id);
  assert.equal(s.span_hours, t.hours);
  // Coverage means at least one unmarked forcing hour, not a raw observation count.
  s.coverage = channels
    .filter(({ support: key }) => {
      assert(Number.isInteger(t[key]) && t[key] >= 0 && t[key] <= t.hours);
      return t[key] < t.hours;
    })
    .map((c) => c.support);
  rows.delete(id);
}
assert.equal(rows.size, 0);
for (const [network, n] of [
  ["GHCN", 1077],
  ["SNOTEL", 652],
])
  assert.equal(stations.filter((s) => s.network === network).length, n);
const atlas = JSON.parse(read(path.join(pages, "states.json")));
fs.mkdirSync(raw, { recursive: true });
const stage = fs.mkdtempSync(path.join(raw, "stage-"));
const terrain = path.join(raw, "terrain");
fs.mkdirSync(terrain, { recursive: true });
const vrt = path.join(pk, "20261226-ghcn/raw/ned1/2024/ned1-2024.vrt");
const run = (cmd, args) =>
  execFileSync(cmd, ["-q", ...args], { cwd: terrain, stdio: "inherit" });
try {
  const recordCatalog = require("./records.cjs")({ pk, stage, stations, hash });
  const payload = JSON.stringify({
    release: manifest.release,
    stations,
    atlas,
    profiles: require("./profiles.cjs")({
      pk,
      stage,
      stations,
      bundle,
      manifest,
      duckdb,
    }),
  }).replaceAll("<", "\\u003c");
  const digest = hash(payload);
  // Albers sphere and bounding box match map.js. Visual context only.
  if (fs.existsSync(vrt)) {
    run("gdal_translate", [
      "-projwin",
      "-126",
      "50",
      "-66",
      "24",
      "-outsize",
      "3600",
      "1560",
      "-r",
      "nearest",
      vrt,
      "dem.tif",
    ]);
    run("gdalwarp", [
      "-overwrite",
      "-t_srs",
      "+proj=aea +lat_1=29.5 +lat_2=45.5 +lat_0=38 +lon_0=-96 +R=6370997 +units=m +type=crs",
      "-te",
      "-2580000",
      "-1620000",
      "2580000",
      "1620000",
      "-ts",
      "2580",
      "1620",
      "-r",
      "bilinear",
      "dem.tif",
      "albers.tif",
    ]);
    execFileSync(
      "gdaldem",
      [
        "hillshade",
        "-q",
        "-compute_edges",
        "-z",
        "5",
        "albers.tif",
        "shade.tif",
      ],
      { cwd: terrain },
    );
    run("gdal_translate", [
      "-of",
      "PNG",
      "-co",
      "WORLDFILE=NO",
      "shade.tif",
      path.join(stage, "relief.png"),
    ]);
  }
  const marker = fs.existsSync(vrt);
  require("./reference.cjs")(pages, stage);
  const header = require("./reader.cjs")(pages, stage, marker);
  const html = read(path.join(__dirname, "index.html"))
    .replace("@HEADER@", () => header)
    .replace("@DATA@", () => payload)
    .replace("@DIGEST@", digest)
    .replace("@RELIEF@", String(marker));
  fs.writeFileSync(path.join(stage, "index.html"), html);
  for (const file of [
    "style.css",
    "map.js",
    "app.js",
    "profile.js",
    "profile.css",
    "records-loader.js",
    "record.js",
    "record.css",
  ])
    fs.copyFileSync(path.join(__dirname, file), path.join(stage, file));
  fs.copyFileSync(
    path.join(pages, "US-Atlas-LICENSE.txt"),
    path.join(stage, "US-Atlas-LICENSE.txt"),
  );
  for (const file of fs.readdirSync(stage))
    if (file.endsWith(".aux.xml")) fs.unlinkSync(path.join(stage, file));
  const out = path.join(raw, "site");
  const names = fs
    .readdirSync(stage)
    .filter((f) => f !== "profiles" && f !== "records")
    .sort();
  const release = {
    release: manifest.release,
    payload_sha256: digest,
    station_profiles: stations.length,
    record_catalog_sha256: recordCatalog,
    relief: marker,
    assets: Object.fromEntries(
      names.map((f) => [f, hash(fs.readFileSync(path.join(stage, f)))]),
    ),
  };
  fs.writeFileSync(
    path.join(stage, "site.json"),
    JSON.stringify(release, null, 2) + "\n",
  );
  const prior = stage + "-prior";
  if (fs.existsSync(out)) fs.renameSync(out, prior);
  try {
    fs.renameSync(stage, out);
  } catch (error) {
    if (fs.existsSync(prior)) fs.renameSync(prior, out);
    throw error;
  }
  fs.rmSync(prior, { recursive: true, force: true });
  console.log("Built", out, "for", stations.length, "stations");
} finally {
  fs.rmSync(stage, { recursive: true, force: true });
}
