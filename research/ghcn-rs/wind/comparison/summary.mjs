// Pool only complete, disjoint diagnostic groups using the original invocation.
// Run from the project root. The full-panel request is a separate comparison.
import './verify.mjs';
import fs from 'node:fs';
import assert from 'node:assert/strict';

const root='docs/work-packages/20261228-wind-comparison/artifacts/';
const read=f=>JSON.parse(fs.readFileSync(root+f,'utf8'));
const groups=['dense','high','middle','low','sparse'].map(key=>read(key+'.json'));
const external=[];
const native=[];
const inv=read('receipts/51568501-9f61-428c-a090-bc8a211c289c.request').invocation;
const seen=new Set();
assert.equal(process.argv.length,2);
for(const name of fs.readdirSync(root+'receipts').sort()){
 if(!name.endsWith('.request'))continue;
 const request=read('receipts/'+name);
 if(request.sites===169)continue;
 const match=groups.find(g=>g.sites===request.sites);
 assert(match&&request.invocation===inv&&request.method==='MICE'&&!seen.has(match));
 assert(match.days===request.days&&match.direction_days===request.direction_days);
 seen.add(match);
 const receipt=read('receipts/'+request.id+'.json');
 if(receipt.status==='ok'){
  native.push(match);
  external.push(receipt);
 }
}
assert.equal(seen.size,groups.length);
assert(external.length>0);
function pool(rows){
 const sum=f=>rows.reduce((acc,r)=>acc+f(r),0);
 function metric(field,key){
  const mean=f=>sum(r=>r[key]*f(r[field]))/sum(r=>r[key]);
  return {bias:mean(x=>x.bias),mae:mean(x=>x.mae),rmse:Math.sqrt(mean(x=>x.rmse**2))};
 }
 return {sites:sum(r=>r.sites),days:sum(r=>r.days),direction_days:sum(r=>r.direction_days),
         wind_ms:metric('wind_ms','days'),wind_deg:metric('wind_deg','direction_days')};
}
console.log(JSON.stringify({W5G:pool(native),MICE:pool(external)}));
