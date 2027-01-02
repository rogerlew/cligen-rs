// Closed D1 aggregate boundary. Inputs are trusted registration and one-use
// scorer key, plus untrusted canonical receipt bytes and detached tag.
import assert from "node:assert/strict";
import { createHmac, timingSafeEqual } from "node:crypto";

const fields = {
  temperature: ["tmax_c", "tmin_c"],
  wind: ["wind_deg", "wind_ms"],
  solar: ["solar_mj"],
};
const bounds = {
  tmax_c: 200,
  tmin_c: 200,
  wind_ms: 150,
  wind_deg: 180,
  solar_mj: 129.6,
};
function exact(obj, keys) {
  assert.deepEqual(Object.keys(obj).sort(), keys.toSorted());
}
function positive(value) {
  assert(Number.isSafeInteger(value) && value > 0);
}
const failure = new Set([
  "isolation_unavailable",
  "identity_mismatch",
  "entrypoint_unavailable",
  "input_invalid",
  "run_failed",
  "output_invalid",
  "scoring_failed",
]);

export function release(request, key, bytes, tag) {
  assert(Buffer.isBuffer(bytes) && bytes.length <= 2048);
  assert(
    key.length === 32 &&
      timingSafeEqual(createHmac("sha256", key).update(bytes).digest(), tag),
  );
  const data = JSON.parse(
    new TextDecoder("utf8", { fatal: true }).decode(bytes),
  );
  // Canonical round trip rejects duplicate keys, extra data and infinities.
  assert(bytes.equals(Buffer.from(JSON.stringify(data))));
  const common = ["version", "method", "request_sha256", "status"];
  assert.equal(data.version, 1);
  assert(["MICE", "PHIGI"].includes(request.method));
  assert.equal(data.method, request.method);
  assert.match(data.request_sha256, /^[a-f0-9]{64}$/);
  assert.equal(data.request_sha256, request.digest);
  if (failure.has(data.status)) {
    exact(data, common);
    return data;
  }
  assert.equal(data.status, "ok");
  exact(data, [...common, "elapsed_ms", "metrics"]);
  positive(data.elapsed_ms);
  assert.equal(data.elapsed_ms, request.elapsed_ms);
  positive(request.sites);
  assert(data.elapsed_ms <= Math.ceil(request.sites / 10) * 300000 + 30000);
  const names = fields[request.panel];
  assert(Array.isArray(data.metrics) && data.metrics.length === names.length);
  for (const [i, row] of data.metrics.entries()) {
    exact(row, ["panel", "field", "sites", "days", "bias", "mae", "rmse"]);
    const { panel, field, sites, days, bias, mae, rmse } = row;
    assert.equal(panel, request.panel);
    assert.equal(field, names[i]);
    positive(sites);
    positive(days);
    assert(sites <= request.sites && sites <= days);
    assert.deepEqual([sites, days], request.counts[field]);
    assert([bias, mae, rmse].every(Number.isFinite));
    assert(
      mae >= 0 &&
        rmse >= 0 &&
        Math.abs(bias) <= mae + 1e-9 &&
        mae <= rmse + 1e-9,
    );
    assert(rmse <= Math.min(bounds[field], Math.sqrt(days) * mae) + 1e-9);
  }
  return data;
}
