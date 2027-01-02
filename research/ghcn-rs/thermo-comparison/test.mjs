import assert from 'node:assert/strict';
import {sign,release} from './gate.mjs';
const key='synthetic', sha='0'.repeat(64), metric={bias:0,mae:1,rmse:2};
const req={method:'MICE',sites:18,days:615,units:'C',timeout_ms:300000};
const valid={version:1,request_sha256:sha,status:'ok',method:'MICE',sites:18,days:615,tmin_c:metric,tmax_c:metric,td_c:metric,elapsed_ms:500};
const check=(s,sig=sign(key,s))=>release(s,req,sha,key,sig);
const text=JSON.stringify(valid);
assert.equal(check(text).days,615);
for(const bad of [{td_c:{bias:0,mae:0,rmse:1}},{days:614},{sites:17},{extra:1},{method:'PHIGI'},{request_sha256:'f'.repeat(64)},{td_c:null},{td_c:[0,1,2]},{td_c:{...metric,bias:-3}},{tmax_c:{...metric,mae:3}},{elapsed_ms:-1},{elapsed_ms:900000},{status:'run_failed'}]) {
  assert.throws(()=>check(JSON.stringify({...valid,...bad})));
}
for(const raw of [text+' ',text+'{}',text.replace('{','{"days":615,'),text.replace('"bias":0','"bias":1e900')]) assert.throws(()=>check(raw));
assert.throws(()=>check(text,'bad'));
const fail={version:1,request_sha256:sha,method:'MICE',status:'output_invalid'};
assert.equal(check(JSON.stringify(fail)).status,'output_invalid');
assert.throws(()=>check(JSON.stringify({...fail,log:'forbidden'})));
console.log('closed receipt checks passed');
