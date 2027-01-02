// Validate operation receipts without reading or parsing meteorological data.
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const text=f=>readFileSync(process.argv[2]+"/"+f,"utf8");
const read=name=>JSON.parse(text(name+".json"));
const sha=s=>createHash("sha256").update(s).digest("hex");
const preview=read("preview").cleanup;
const apply=read("apply").cleanup;
assert.ok(preview.preview_only && !apply.preview_only);
assert.equal(preview.plan_id,apply.plan_id);
assert.deepEqual(preview.files,apply.files);
assert.equal(preview.bytes,apply.removed_bytes);
assert.equal(preview.files.reduce((n,f)=>n+f.members.length,0),apply.removed_files);
assert.equal(preview.files.length,22);
assert.equal(text("before.stat"),text("after.stat"));
const first=read("before");
const out={
  snapshot_id:first.snapshot_id, mapping_and_receipts_sha256:sha(text("before.stat")),
  publication_unchanged:true, operations:{},
  cleanup:{plan_id:preview.plan_id,logical_bytes:preview.bytes,removed_bytes:apply.removed_bytes,
   removed_files:apply.removed_files,volume_free_delta:apply.volume_free_delta,
   store_kib_before:Number(text("before.size").split(/\s/)[0]),store_kib_after:Number(text("after.size").split(/\s/)[0])}
};
for(const name of ["before","loss","preview","apply","noop","restore","verify"]){
  const r=read(name);
  assert.ok(r.status==="ok" && r.pointer_changed===false && r.snapshot_id===first.snapshot_id);
  assert.deepEqual(r.releases,first.releases);
  const counts={};
  for(const s of r.stages){
    assert.ok(["reuse","retired"].includes(s.state));
    const orig=first.stages.find(item=>item.key===s.key);
    assert.deepEqual(s.output,orig.output);
    counts[s.state]=(counts[s.state]??0)+1;
  }
  const restored=r.restored??[];
  for (const s of restored){
    assert.deepEqual(s.output,first.stages.find(item=>item.key===s.key).output);
  }
  out.operations[name]={elapsed_ms:r.elapsed_ms,states_before_restore:counts,
    max_rss_bytes:Number(text(name+".log").match(/(\d+)\s+maximum resident set size/)[1]),
    hashed_bytes:r.resources.hashed_bytes??null,restored};
}
assert.deepEqual(out.operations.noop.states_before_restore,{reuse:2,retired:22});
assert.deepEqual(out.operations.verify.states_before_restore,{reuse:3,retired:21});
for(const [key,net,stage] of [["loss","snotel","solar"],["restore","ghcn","intake"]]){
  assert.deepEqual(out.operations[key].restored.map(x=>x.key),[first.releases[net].lineage[stage]]);
}
console.log(JSON.stringify(out,null,2));
