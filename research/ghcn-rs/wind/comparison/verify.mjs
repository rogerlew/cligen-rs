// Verify registered fixture, timing and released aggregates offline.
// The independent gate already verified the one-use signature in private.
import fs from 'node:fs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const a='docs/work-packages/20261228-wind-comparison/artifacts/';
const read=f=>fs.readFileSync(a+f,'utf8');
const panels={
 169:['fixture',7641,7598],11:['dense',546,542],37:['high',1814,1798],
 39:['middle',1966,1957],42:['low',1830,1825],40:['sparse',1485,1476],
};
const list=fs.readdirSync(a+'receipts').filter(n=>n.endsWith('.request')&&(!process.argv[2]||n===process.argv[2]+'.request'));
assert(list.length);
for(const name of list){
 const bytes=read('receipts/'+name),q=JSON.parse(bytes);
 assert(Number.isSafeInteger(q.sites)&&Object.hasOwn(panels,q.sites));
 const [group,days,directionDays]=panels[q.sites];
 const pins=new Map(read(group+'.sha256').trim().split('\n').map(x=>x.split('  ').reverse()));
 assert.equal(q.id+'.request',name);
 assert.equal(q.timeout_ms,300000);
 assert.equal(q.access,'system');
 assert.deepEqual(q.fields,['wind_ms','wind_deg']);
 assert.equal(q.version,'2.1.1');
 assert.equal(q.base,'2dd85eedcb266d0818e479079e95ec6222d3d998');
 assert.equal(q.revision,'a82362114d495c7d41c1ff1f18c5853e905b9970');
 assert(['MICE','PHIGI'].includes(q.method)&&q.days===days&&q.direction_days===directionDays&&q.workers===10&&q.units==='m_s_degrees');
 for(const [k,v] of Object.entries({masked:'masked.parquet',keys:'keys.csv',truth:'truth.parquet',frozen:'native.parquet'}))
  assert.equal(q[k],pins.get(v));
 const base='receipts/'+q.id;
 const raw=read(base+'.json'),r=JSON.parse(raw);
 assert.equal(JSON.stringify(r),raw);
 assert.equal(r.request_sha256,createHash('sha256').update(bytes).digest('hex'));
 assert.equal(r.method,q.method);
 assert.equal(r.version,1);
 const common=['version','request_sha256','method','status'];
 if(r.status==='ok'){
  assert.deepEqual(Object.keys(r).sort(),[...common,'sites','days','direction_days','wind_ms','wind_deg','elapsed_ms'].sort());
  assert(r.sites===q.sites&&r.days===q.days&&r.direction_days===q.direction_days);
  for(const [metric,n,limit] of [[r.wind_ms,q.days,100],[r.wind_deg,q.direction_days,180]]){
   assert.deepEqual(Object.keys(metric).sort(),['bias','mae','rmse']);
   const {bias,mae,rmse}=metric;
   assert([bias,mae,rmse].every(Number.isFinite)&&mae>=0&&rmse>=0);
   assert(Math.abs(bias)<=mae+1e-9&&mae<=rmse+1e-9&&rmse<=limit&&rmse<=Math.sqrt(n)*mae+1e-9&&rmse**2<=limit*mae+1e-8);
  }
 }else{
  assert.deepEqual(Object.keys(r).sort(),common.sort());
  assert(['identity_mismatch','isolation_unavailable','entrypoint_unavailable','input_invalid','run_failed','output_invalid','scoring_failed'].includes(r.status));
 }
 const t=JSON.parse(read(base+'.timing.json'));
 assert.deepEqual(Object.keys(t).sort(),['run','workers','stations','elapsed_ms','station_median_ms','station_p95_ms','score_attempt_ms'].sort());
 assert(Number.isSafeInteger(t.elapsed_ms)&&t.elapsed_ms>0&&t.elapsed_ms<=5130000);
 assert(Number.isFinite(t.station_median_ms)&&Number.isSafeInteger(t.station_p95_ms));
 assert(t.score_attempt_ms===null||(Number.isSafeInteger(t.score_attempt_ms)&&t.score_attempt_ms>0));
 assert(t.run===q.id&&t.workers===10&&t.stations===q.sites&&t.station_median_ms>0&&t.station_median_ms<=t.station_p95_ms&&t.station_p95_ms<=t.elapsed_ms);
 if(r.status==='ok')assert(t.score_attempt_ms>0&&t.elapsed_ms===r.elapsed_ms);
 console.log(q.method,q.id,r.status);
}
