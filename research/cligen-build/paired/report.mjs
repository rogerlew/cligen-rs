// Compare compact logical signatures, never station payloads or raw records.
// Usage: node research/cligen-build/paired/report.mjs SOLO_DIR [PAIR_DIR]
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual as same } from "node:util";
const read = path => readFileSync(path, "utf8");
const json = path => JSON.parse(read(path));
const sha = data => createHash("sha256").update(data).digest("hex");
const pk = n => "docs/work-packages/20261230-cligen-build-b" + n + "/artifacts/";
const base = pk(0) + "baseline.json";
const snapshot = json(pk(2) + "acceptance.json").receipt.snapshot_id;
const network = json(base).networks;
const phases = process.argv.slice(2);
assert.ok([1,2].includes(phases.length));
const result = { snapshot, baseline_sha256:sha(read(base)), distribution_approved:false };
function inspect(dir,name) {
  const gh = name==="ghcn";
  const previous = json(pk(gh ? 3 : 4) + "comparison.json");
  const build = json(dir + "/" + name + ".json");
  assert.equal(build.status,"ok");
  assert.equal(build.snapshot_id,snapshot);
  assert.equal(build.stages.length,gh ? 15 : 9);
  assert.ok(build.stages.every(s=>s.state==="built"));
  const folder = dir + "/" + name + "-audit/";
  const evidence = read(folder+"comparison.json");
  assert.equal(sha(evidence),read(folder+"checked.sha256").trim());
  const audit = JSON.parse(evidence);
  assert.equal(build.candidate.sha256,audit.candidate_sha256);
  assert.equal(audit.strict_b0,false);
  assert.deepEqual(audit.differingStations,[]);
  assert.deepEqual(audit.station_signatures,previous.station_signatures);
  assert.deepEqual(audit.comparison,previous.comparison);
  const file = folder+name+".json";
  const tables = json(file);
  const stations = sha(read(folder+name+".csv"));
  assert.equal(stations,audit.station_signatures.sha256);
  tables.find(t=>t.name==="hourly").partitions=audit.station_signatures;
  assert.equal(tables.length,27);
  const detail = {};
  if (gh) {
    const lineage=json(pk(3)+"lineage.json");
    detail.source_changes=audit.categories;
    detail.provenance_sha256=audit.provenance_report_sha256;
    for(const [file,expected] of Object.entries(lineage.rain_diagnostics_matching_reference))
      assert.equal(sha(read(folder+file)),expected);
    assert.equal(sha(read(folder+"provenance.csv")),detail.provenance_sha256);
    assert.match(read(folder+"vectors.log"),/^161220270$/m);
    assert.match(read(folder+"weather.log"),/^hourly\|213529709$/m);
    detail.verified_wind_pairs=161220270;
    detail.storm_diagnostics=lineage.rain_diagnostics_matching_reference;
  } else {
    const replay=json(folder+"reductions.json");
    assert.ok(replay.exact_reaggregation && audit.controls_match);
    assert.equal(replay.candidate_sha256,build.candidate.sha256);
    assert.equal(replay.comparison_sha256,sha(evidence));
    assert.equal(sha(read(file)),previous.tables_sha256);
    detail.controls=audit.controls;
    detail.serial_mismatches=replay.summaries.map(s=>[s.table,s.serial_mismatches]);
    assert.equal(detail.serial_mismatches.length,6);
    assert.ok(detail.serial_mismatches.every(([,n])=>n===0));
  }
  return { tables, detail:{...detail,stations,artifact_sha256:audit.candidate_sha256,
    comparison_sha256:sha(evidence),rayon_workers:build.resources.rayon_workers,
    stages:build.stages.length,elapsed_ms:build.elapsed_ms} };
}
// The baseline stores ordinary object keys in a different order in some
// manifests. Sort keys before hashing, keeping array and column order exact.
const signature = t => sha(JSON.stringify(t,(_,v)=>v && typeof v==="object" && !Array.isArray(v)
  ? Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])) : v));
for (const name of ["ghcn","snotel"]) {
  const runs=phases.map(dir=>inspect(dir,name));
  if (runs.length===2) assert.notEqual(runs[0].detail.rayon_workers,runs[1].detail.rayon_workers);
  const prior=network[name];
  const expected=json(pk(name==="ghcn"?3:4)+"comparison.json").comparison;
  const tables=prior.tables.map((ref,i)=>{
    const outputs=runs.map(r=>r.tables[i]);
    const hashes=outputs.map(signature);
    const exact=outputs.every(t=>same(t,ref));
    const physical=name==="ghcn" && ["identity","sources"].includes(ref.name);
    if (!physical) assert.ok(outputs.every(t=>same(t,outputs[0])),name+"."+ref.name);
    for (const t of outputs) {
      assert.equal(t.name,ref.name);
      assert.equal(t.n,ref.n);
      const previous=expected[i];
      assert.deepEqual({table:t.name,rows:t.n,exact:same(t,ref)},previous);
    }
    return {table:ref.name,rows:ref.n,strict_b0:exact,baseline:signature(ref),
      solo:hashes[0],pair:hashes[1],evidence:exact?"exact":physical?"typed lineage":"serial replay"};
  });
  const strict_matches=tables.filter(t=>t.strict_b0).length;
  assert.equal(strict_matches,name==="ghcn"?25:21);
  result[name]={strict_matches,reference_sha256:prior.artifact.sha256,
    solo:runs[0].detail,pair:runs[1]?.detail,tables};
}
console.log(JSON.stringify(result,null,2));
