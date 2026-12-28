// Exercise the private score handoff with synthetic constant predictions
// on missing dates and a shifted date rejection. Emit no metrics.
import fs from 'node:fs';
import {spawnSync} from 'node:child_process';
import {release,digest} from './gate.mjs';
import assert from 'node:assert/strict';
const id='test',key=Buffer.from('test');
const req={sites:18,days:615,units:'C',method:'MICE',timeout_ms:300000};
for (const f of ['truth','masked','keys'])req[f]=digest(fs.readFileSync('data/'+f+(f==='keys'?'.csv':'.parquet')));
fs.writeFileSync(id+'.request',JSON.stringify(req));
fs.mkdirSync('test.out');
let last;
for(const s of fs.readdirSync('data/bundle')){
 const lines=fs.readFileSync('data/bundle/'+s+'/daily.csv','utf8').trim().split('\n');
 const out=lines.map((line,i)=>{
  if(!i)return 'date,tmin_c,tmax_c,td_c,rh_pct';
  const [date,lo,hi,td]=line.split(',');
  return [date,lo||'5',hi||'15',td||'3',''].join(',');
 });
 fs.mkdirSync('test.out/'+s);
 last='test.out/'+s+'/predictions.csv';
 fs.writeFileSync(last,out.join('\n')+'\n');
}
const score=()=>spawnSync(process.execPath,['scorer.mjs',id,'100'],{input:key,stdio:['pipe','ignore','ignore']}).status;
assert.equal(score(),0);
const [text,sig]=JSON.parse(fs.readFileSync('test.sealed'));
assert.equal(release(text,req,digest(JSON.stringify(req)),key,sig).status,'ok');
const reset=()=>{fs.unlinkSync('test.sealed');fs.unlinkSync('test.out/stats.json');};
reset();
const valid=fs.readFileSync(last,'utf8');
for(const bad of [valid.replace('2019-01-01','2019-01-02'),valid.trimEnd().split('\n').slice(0,-1).join('\n'),valid.replace(/,([-0-9.]+),([-0-9.]+),([-0-9.]+),$/gm,',5,15,,')]){
  assert.notEqual(valid,bad);
  fs.writeFileSync(last,bad);
  assert.notEqual(score(),0);
}
fs.writeFileSync(last,valid);
assert.equal(score(),0);
reset();
fs.rmSync('test.out',{recursive:true});
fs.unlinkSync('test.request');
console.log('synthetic handoff, shifted and missing calendar, invalid values and valid replay passed');
