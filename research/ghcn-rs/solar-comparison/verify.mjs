// Public consistency check only. The one-use scorer keys are never exported.
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const artifacts='docs/work-packages/20261228-solar-comparison/artifacts/';
const receipt=artifacts+'receipts/';
const pins=new Map(fs.readFileSync(artifacts+'fixture.sha256','utf8').trim().split('\n').map(row=>{
  const [hash,path]=row.split('  ');
  return [path,hash];
}));
const interior=new Map(fs.readFileSync(artifacts+"interior.sha256","utf8").trim().split("\n").map(row=>{const [hash,path]=row.split("  ");return [path,hash];}));
const requests=fs.readdirSync(receipt).filter(x=>x.endsWith('.request'));
assert(requests.length>0);
for(const file of requests){
  const bytes=fs.readFileSync(receipt+file);
  const req=JSON.parse(bytes);
  const record=JSON.parse(fs.readFileSync(receipt+req.id+'.json'));
  assert.equal(file,req.id+'.request');
  assert.equal(record.request_sha256,createHash('sha256').update(bytes).digest('hex'));
  assert.equal(req.method,record.method);
  const group=({20:'continental',7:'other',27:'fixture'})[req.sites];
  assert(group && req.days===({20:769,7:239,27:1008})[req.sites] && req.workers===Math.min(10,req.sites) && req.units==='MJ_m2_day');
  const pinned=group==='fixture'?pins:new Map(fs.readFileSync(artifacts+group+'.sha256','utf8').trim().split('\n').map(row=>{const [hash,path]=row.split('  ');return [path,hash];}));
  for(const [field,name] of Object.entries({keys:'keys.csv',masked:'masked.parquet',truth:'truth.parquet',frozen:'native.parquet'})){
    assert.equal(req[field],(req.predictors[0].includes("only visible") ? interior : pinned).get(name));
  }
  const t=JSON.parse(fs.readFileSync(receipt+req.id+'.timing.json'));
  assert(t.run===req.id && t.stations===req.sites && t.workers===req.workers);
  assert(t.station_median_ms>0 && t.station_median_ms<=t.station_p95_ms && t.station_p95_ms<=t.elapsed_ms);
  if(record.status==='ok'){
    assert(t.score_attempt_ms>0 && t.elapsed_ms===record.elapsed_ms);
    assert(record.sites===req.sites && record.days===req.days);
    const {bias,mae,rmse}=record.solar_mj;
    assert(Math.abs(bias)<=mae+1e-9 && mae<=rmse+1e-9 && rmse<=60);
  } else {
    assert.deepEqual(Object.keys(record).sort(),['method','request_sha256','status','version']);
  }
  console.log(req.method,req.id,record.status);
}
