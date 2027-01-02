// Design allowances in GiB, based on observed logical lengths. No clone credits.
import fs from "node:fs";
import assert from "node:assert/strict";
const [out, freeKiB] = process.argv.slice(2);
const deps = JSON.parse(
  fs.readFileSync(out + "/dependencies.json"),
).dependencies;
const probe = fs.readFileSync(out + "/probe.txt", "utf8");
const bytes = (id) => deps.find((d) => d.id === id).bytes;
const GiB = 2 ** 30;
const ceil = (b) => Math.ceil(b / GiB);
const sum = (xs) => xs.reduce((a, b) => a + b, 0);
const report = {
  version: 1,
  unit: "GiB unless suffixed",
  volume: "repository data volume",
  free_bytes: Number(freeKiB) * 1024,
  inventory_bytes: sum(deps.map((d) => d.bytes)),
  input_bytes: sum(
    deps
      .filter((d) => ["input", "decision"].includes(d.role))
      .map((d) => d.bytes),
  ),
  existing_reference_bytes: bytes("ghcn.reference") + bytes("snotel.reference"),
  reserve: 10,
  networks: {},
};
assert(Number.isSafeInteger(report.free_bytes) && report.free_bytes > 0);
for (const [network, total] of [
  ["ghcn", 213529709],
  ["snotel", 111898266],
]) {
  const sample = probe
    .split("n_hours,stations\n")
    .find((part) => part.includes(network + ".parquet"));
  const n = Number(sample.split(",")[0]);
  const stage = Number(sample.match(/(\d+) \w+\.parquet/)[1]);
  const wal = Number(sample.match(/wal_bytes\n(\d+)/)[1]);
  const data = Number(sample.match(/(\d+) \w+\.duckdb/)[1]);
  const spill = Number(sample.match(/"peak_temp_dir_size": (\d+)/)[1]);
  const projected_bytes = Math.ceil((stage * total) / n);
  const historical =
    network === "ghcn"
      ? sum(
          ["screen", "stage", "weather", "v3", "provenance"].map((s) =>
            bytes("ghcn." + s),
          ),
        )
      : sum(["screen", "v1", "v2"].map((s) => bytes("snotel." + s)));
  const cache = ceil(1.25 * (historical + projected_bytes));
  const candidate = ceil(
    1.25 * Math.max(bytes(network + ".reference"), (data * total) / n),
  );
  const allowances = {
    cache,
    candidate,
    publication_copy: candidate,
    wal: 1,
    spill: 4,
  };
  assert(data + stage + wal + spill < GiB * sum(Object.values(allowances)));
  report.networks[network] = {
    n,
    stage_bytes: stage,
    wal_bytes: wal,
    db_bytes: data,
    spill_bytes: spill,
    projected_bytes,
    historical_bytes: historical,
    allowances,
    increment: sum(Object.values(allowances)),
  };
}
const { ghcn: g, snotel: s } = report.networks;
const concurrent = g.increment + s.increment;
const serial = Math.max(
  g.increment + s.allowances.cache + s.allowances.candidate,
  s.increment + g.allowances.cache + g.allowances.candidate,
);
const snapshot = ceil(1.1 * report.input_bytes);
report.required_free = {
  ghcn: g.increment + 10,
  snotel: s.increment + 10,
  serial: serial + 10,
  concurrent: concurrent + 10,
  concurrent_with_local_snapshot: concurrent + snapshot + 10,
  separate_snapshot_volume: snapshot + 10,
};
fs.writeFileSync(out + "/budget.json", JSON.stringify(report, null, 2) + "\n");
