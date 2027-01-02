// Verify B5 receipts and assemble the compact record. Run from the repo root
// after the external checks in research/cligen-build/paired.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, statSync, writeFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
const here=fileURLToPath(new URL(".",import.meta.url));
const text=p=>readFileSync(here+"raw/"+p,"utf8");
const read=p=>JSON.parse(text(p));
const sum=s=>createHash("sha256").update(s).digest("hex");
const save=(name,x)=>writeFileSync(here+"artifacts/"+name+".json",JSON.stringify(x,null,2)+"\n");
const build=read("pair/build.json");
const plan=read("pair/plan.json");
const repeat=read("pair/repeat.json");
const verify=read("pair/verify.json");
const comparison=read("pair/checked.json");
const old=read("pair/early-plan.json");
const published=read("build/current.json");
const receipt={};
const files={};
const workers={};
const changed={};
const runs=readdirSync(here+"raw/build/runs");
assert.equal(runs.length,25);
const prior=runs.find(dir=>/^\d+-\d+$/.test(dir));
assert.deepEqual(read("build/runs/"+prior+"/previous.json"),{});
assert.deepEqual(build.releases,published);
assert.deepEqual(read("solo/reader.json"),read("pair/reader.json"));
assert.equal(old.resources.admissible,false);
assert.equal(plan.resources.empty,true);
assert.equal(plan.resources.admissible,true);
assert.equal(build.resources.empty,true);
for(const [phase,output] of Object.entries({plan,build,repeat,verify})){
  const state=phase==="plan"?"pending":phase==="build"?"built":"reuse";
  assert.equal(output.status,"ok");
  assert.equal(output.snapshot_id,comparison.snapshot);
  assert.equal(output.distribution_approved,false);
  assert.equal(output.stages.length,24);
  assert.ok(output.stages.every(s=>s.state===state));
  assert.deepEqual(output.stages.map(s=>[s.network,s.stage]),build.stages.map(s=>[s.network,s.stage]));
  if (phase!=="plan"){
    assert.deepEqual(output.releases,published);
    assert.deepEqual(output.files,build.files);
    assert.deepEqual(output.stages.map(({key,output})=>[key,output]),build.stages.map(({key,output})=>[key,output]));
    assert.equal(output.pointer_changed,phase==="build");
    assert.equal(text("pair/"+phase+".stat"),text("pair/build.stat"));
  }
  receipt[phase]={elapsed_ms:output.elapsed_ms,state,count:output.stages.length,
    required_bytes:output.resources.required_bytes,available_bytes:output.resources.available_bytes,
    pointer_changed:output.pointer_changed};
}
for(const net of ["ghcn","snotel"]){
  const run=build.results[net];
  const name=published[net].release_id;
  const folder="build/releases/"+name+"/";
  const info=read(folder+"receipt.json");
  assert.equal(info.network,net);
  assert.equal(info.snapshot,comparison.snapshot);
  assert.equal(info.sha256,comparison[net].pair.artifact_sha256);
  assert.equal(info.distribution_approved,false);
  assert.equal(run.candidate.sha256,info.sha256);
  assert.equal(build.files[net],"releases/"+name+"/climate.duckdb");
  const physical=statSync(here+"raw/"+folder+"climate.duckdb",{bigint:true});
  const source=statSync(here+"raw/build/"+run.candidate.path,{bigint:true});
  assert.equal(physical.ino,source.ino);
  assert.equal(physical.dev,source.dev);
  assert.equal(physical.mode & 0o222n,0n);
  files[net]={path:build.files[net],bytes:Number(physical.size),schema:info.schema,sha256:info.sha256,
    shared_inode:true,read_only:true,solo_kit:read("solo/"+net+".json").kit,pair_kit:run.kit};
}
for(const dir of runs.filter(s=>s!==prior)){
  const log=text("build/runs/"+dir+"/stage.log");
  const line=log.split("\n")[0];
  assert.equal(line,"stage="+dir.split("-")[0]+" rayon=6 polars=1");
  if (log.includes("screened 934 sites")) assert.ok(log.includes("screened 934 sites with 6 workers"));
  workers[line]=(workers[line]??0)+1;
}
for(const phase of ["solo","pair"]){
  const csv=text(phase+"/ghcn-audit/provenance.csv");
  assert.equal(sum(csv),comparison.ghcn[phase].provenance_sha256);
  for(const line of csv.trimEnd().split("\n").slice(1)){
    const [path,station,previous,digest,baseline]=line.split(",");
    assert.equal(station+previous,"");
    changed[path]??={baseline};
    assert.equal(changed[path].baseline,baseline);
    assert.equal(changed[path][phase],undefined);
    changed[path][phase]=digest;
  }
}
save("sources",changed);
save("comparison",comparison);
save("reader",read("pair/reader.json"));
save("replay",{snapshot_id:build.snapshot_id,distribution_approved:false,receipt,files,workers,
    stage_timings:build.stages.map(({network,stage,elapsed_ms})=>({network,stage,elapsed_ms})),
    pointer_sha256:sum(text("build/current.json")),stat_proof_sha256:sum(text("pair/build.stat")),
    same_release_and_receipt_metadata:true,previous_mapping:{},
    solo_free_bytes_before_retirement:Number(text("solo/before.txt").trim().split(/\s+/)[3])*1024,
    solo_free_bytes_after_retirement:Number(text("solo/after.txt").trim().split(/\s+/)[3])*1024});
